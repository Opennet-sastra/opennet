-- Friends on the campus map (docs/features/map-friends.md).
--
-- Identity: Supabase Auth with Google sign-in (auth.users). A profile row is
-- created for every new user by a trigger.
-- Friends: mutual only, made by redeeming a short single-use invite code (also
-- shown as a QR). There is no search: nobody can find you without your code.
-- Presence: the phone works out its campus zone on-device and sends only the
-- zone id (a campus.geojson feature id), never coordinates. One row per user.
-- A zone older than PRESENCE_TTL (30 min, in friends_presence) reads as unknown,
-- and a cron job deletes rows older than a day.
--
-- The app talks to these through RPC functions (POST /rest/v1/rpc/<name>), all
-- SECURITY DEFINER with an empty search_path and an explicit auth.uid() check.
-- Tables are readable through RLS where that is safe (for Realtime later) but
-- never writable directly by clients.

-- ── Tables ──────────────────────────────────────────────────────────────────

create table public.profiles (
  id           uuid primary key references auth.users(id) on delete cascade,
  display_name text not null check (char_length(btrim(display_name)) between 1 and 40),
  avatar_url   text check (avatar_url is null or avatar_url ~ '^https://'),
  sharing      boolean not null default true,   -- false = ghost mode: zone never stored
  created_at   timestamptz not null default now(),
  updated_at   timestamptz not null default now()
);

-- Stored in both directions (a->b and b->a) so "my friends" is one index scan.
create table public.friendships (
  user_id    uuid not null references public.profiles(id) on delete cascade,
  friend_id  uuid not null references public.profiles(id) on delete cascade,
  created_at timestamptz not null default now(),
  primary key (user_id, friend_id),
  check (user_id <> friend_id)
);
create index friendships_friend_idx on public.friendships (friend_id);

create table public.friend_invites (
  code        text primary key check (code ~ '^[23456789ABCDEFGHJKLMNPQRSTUVWXYZ]{8}$'),
  created_by  uuid not null references public.profiles(id) on delete cascade,
  created_at  timestamptz not null default now(),
  expires_at  timestamptz not null default now() + interval '24 hours',
  redeemed_by uuid references public.profiles(id) on delete set null,
  redeemed_at timestamptz
);
create index friend_invites_created_by_idx on public.friend_invites (created_by, created_at);

-- Failed redeem attempts, for a simple per-user rate limit against code guessing.
create table public.friend_invite_failures (
  user_id uuid not null references public.profiles(id) on delete cascade,
  at      timestamptz not null default now()
);
create index friend_invite_failures_idx on public.friend_invite_failures (user_id, at);

create table public.presence (
  user_id    uuid primary key references public.profiles(id) on delete cascade,
  zone_id    text not null check (zone_id ~ '^[A-Za-z0-9:._-]{1,64}$'),
  updated_at timestamptz not null default now()
);
create index presence_updated_idx on public.presence (updated_at);

-- ── Helpers ─────────────────────────────────────────────────────────────────

-- Current user or an error: every RPC requires a signed-in user.
create function public.require_uid() returns uuid
language plpgsql stable set search_path = '' as $$
declare uid uuid := auth.uid();
begin
  if uid is null then
    raise exception 'not signed in' using errcode = '28000';
  end if;
  return uid;
end $$;

-- Is b my friend? Always relative to the caller, so it can't probe other people's friendships.
create function public.is_my_friend(b uuid) returns boolean
language sql stable security definer set search_path = '' as $$
  select exists (select 1 from public.friendships f where f.user_id = auth.uid() and f.friend_id = b)
$$;

-- New auth user -> profile, named from the Google account (full_name / name),
-- falling back to the email's local part.
create function public.handle_new_user() returns trigger
language plpgsql security definer set search_path = '' as $$
declare
  meta jsonb := coalesce(new.raw_user_meta_data, '{}'::jsonb);
  name text := left(btrim(coalesce(nullif(meta->>'full_name', ''), nullif(meta->>'name', ''),
                                    nullif(split_part(coalesce(new.email, ''), '@', 1), ''), 'Student')), 40);
  pic  text := nullif(meta->>'avatar_url', '');
begin
  insert into public.profiles (id, display_name, avatar_url)
  values (new.id, name, case when pic ~ '^https://' then pic end)
  on conflict (id) do nothing;
  return new;
end $$;

create trigger on_auth_user_created
  after insert on auth.users
  for each row execute function public.handle_new_user();

create function public.profiles_touch() returns trigger
language plpgsql set search_path = '' as $$
begin
  new.updated_at := now();
  return new;
end $$;

create trigger profiles_touch before update on public.profiles
  for each row execute function public.profiles_touch();

-- Ghost mode: turning sharing off forgets your zone immediately.
create function public.profiles_sharing_off() returns trigger
language plpgsql security definer set search_path = '' as $$
begin
  if not new.sharing and old.sharing then
    delete from public.presence where user_id = new.id;
  end if;
  return new;
end $$;

create trigger profiles_sharing_off after update of sharing on public.profiles
  for each row execute function public.profiles_sharing_off();

-- ── RPCs ────────────────────────────────────────────────────────────────────

-- The phone's confirmed zone. Call on every zone change and as a heartbeat
-- (same zone refreshes updated_at). NULL = off campus / unknown: forgets it.
-- In ghost mode nothing is stored.
create function public.set_my_zone(p_zone text) returns void
language plpgsql security definer set search_path = '' as $$
declare uid uuid := public.require_uid();
begin
  if p_zone is null or not (select sharing from public.profiles where id = uid) then
    delete from public.presence where user_id = uid;
    return;
  end if;
  insert into public.presence (user_id, zone_id, updated_at)
  values (uid, p_zone, now())
  on conflict (user_id) do update set zone_id = excluded.zone_id, updated_at = excluded.updated_at;
end $$;

-- All my friends with their zone. zone_id is NULL when unknown: no row, older
-- than 30 minutes, or the friend is in ghost mode.
create function public.friends_presence()
returns table (friend_id uuid, display_name text, avatar_url text, zone_id text, updated_at timestamptz)
language sql stable security definer set search_path = '' as $$
  select p.id, p.display_name, p.avatar_url,
         case when p.sharing and pr.updated_at > now() - interval '30 minutes' then pr.zone_id end,
         case when p.sharing and pr.updated_at > now() - interval '30 minutes' then pr.updated_at end
    from public.friendships f
    join public.profiles p on p.id = f.friend_id
    left join public.presence pr on pr.user_id = f.friend_id
   where f.user_id = public.require_uid()
   order by p.display_name
$$;

-- A new 8-character invite code (no 0/O/1/I), valid 24 h, single use.
-- At most 5 open codes per user.
create function public.create_invite() returns table (code text, expires_at timestamptz)
language plpgsql security definer set search_path = '' as $$
declare
  uid  uuid := public.require_uid();
  abc  constant text := '23456789ABCDEFGHJKLMNPQRSTUVWXYZ';  -- 32 symbols = 5 bits each
  raw  bytea;
  c    text;
begin
  if (select count(*) from public.friend_invites i
       where i.created_by = uid and i.redeemed_by is null and i.expires_at > now()) >= 5 then
    raise exception 'too many open invites' using errcode = 'P0001', hint = 'invite_limit';
  end if;
  loop
    raw := uuid_send(gen_random_uuid());   -- 122 random bits from pg_strong_random
    c := '';
    for i in 0..7 loop
      c := c || substr(abc, (get_byte(raw, i) % 32) + 1, 1);
    end loop;
    begin
      insert into public.friend_invites (code, created_by) values (c, uid);
      exit;
    exception when unique_violation then
      -- astronomically rare; draw again
    end;
  end loop;
  return query select i.code, i.expires_at from public.friend_invites i where i.code = c;
end $$;

-- Redeem a friend's code: makes the friendship in both directions.
-- Errors carry a stable hint the app can map to a message:
-- invite_rate_limited, invite_own, already_friends. A wrong, used or expired
-- code returns no rows.
create function public.redeem_invite(p_code text)
returns table (friend_id uuid, display_name text, avatar_url text)
language plpgsql security definer set search_path = '' as $$
declare
  uid uuid := public.require_uid();
  inv public.friend_invites%rowtype;
begin
  if (select count(*) from public.friend_invite_failures x
       where x.user_id = uid and x.at > now() - interval '1 hour') >= 10 then
    raise exception 'too many wrong codes, try again later' using errcode = 'P0001', hint = 'invite_rate_limited';
  end if;

  select * into inv from public.friend_invites i
   where i.code = upper(btrim(coalesce(p_code, '')))
   for update;

  if not found or inv.redeemed_by is not null or inv.expires_at <= now() then
    insert into public.friend_invite_failures (user_id) values (uid);
    -- Return normally (no rows) so the failure row is kept: raising would roll
    -- it back. The app treats an empty result as "wrong or expired code".
    return;
  end if;
  if inv.created_by = uid then
    raise exception 'that is your own code' using errcode = 'P0001', hint = 'invite_own';
  end if;
  if public.is_my_friend(inv.created_by) then
    raise exception 'already friends' using errcode = 'P0001', hint = 'already_friends';
  end if;

  update public.friend_invites set redeemed_by = uid, redeemed_at = now() where code = inv.code;
  insert into public.friendships (user_id, friend_id) values (uid, inv.created_by), (inv.created_by, uid);

  return query select p.id, p.display_name, p.avatar_url from public.profiles p where p.id = inv.created_by;
end $$;

-- Unfriend, both directions. Silently does nothing if you weren't friends.
create function public.remove_friend(p_friend uuid) returns void
language plpgsql security definer set search_path = '' as $$
declare uid uuid := public.require_uid();
begin
  delete from public.friendships
   where (user_id = uid and friend_id = p_friend) or (user_id = p_friend and friend_id = uid);
end $$;

-- ── Row level security ──────────────────────────────────────────────────────

alter table public.profiles               enable row level security;
alter table public.friendships            enable row level security;
alter table public.friend_invites         enable row level security;
alter table public.friend_invite_failures enable row level security;
alter table public.presence               enable row level security;

-- You see your own profile and your friends' profiles.
create policy "self or friend" on public.profiles for select to authenticated
  using (id = (select auth.uid()) or public.is_my_friend(id));
-- You edit only your own name and ghost mode (column grants below).
create policy "self update" on public.profiles for update to authenticated
  using (id = (select auth.uid())) with check (id = (select auth.uid()));

create policy "own rows" on public.friendships for select to authenticated
  using (user_id = (select auth.uid()));

create policy "own invites" on public.friend_invites for select to authenticated
  using (created_by = (select auth.uid()));

-- Your own zone, and friends' zones while they share (freshness is the app's
-- or friends_presence's job). Lets Realtime work later without new policies.
create policy "self or sharing friend" on public.presence for select to authenticated
  using (user_id = (select auth.uid())
         or (public.is_my_friend(user_id)
             and exists (select 1 from public.profiles p where p.id = user_id and p.sharing)));

-- friend_invite_failures: no policies, so no client access at all.

revoke all on public.profiles, public.friendships, public.friend_invites,
              public.friend_invite_failures, public.presence from anon, authenticated;
grant select on public.profiles, public.friendships, public.friend_invites, public.presence to authenticated;
grant update (display_name, sharing) on public.profiles to authenticated;

revoke execute on function public.require_uid(), public.is_my_friend(uuid),
  public.handle_new_user(), public.profiles_touch(), public.profiles_sharing_off(),
  public.set_my_zone(text), public.friends_presence(), public.create_invite(),
  public.redeem_invite(text), public.remove_friend(uuid)
  from public, anon;
grant execute on function public.set_my_zone(text), public.friends_presence(), public.create_invite(),
  public.redeem_invite(text), public.remove_friend(uuid)
  to authenticated;
-- RLS policies call is_my_friend as the querying user.
grant execute on function public.is_my_friend(uuid) to authenticated;

-- ── Cleanup ─────────────────────────────────────────────────────────────────
-- Hourly: forget zones older than a day, expired invites and old failures.
-- Uses pg_cron when the project has it (Supabase does); skipped elsewhere.
do $$
begin
  if exists (select 1 from pg_available_extensions where name = 'pg_cron') then
    create extension if not exists pg_cron;
    perform cron.schedule('map-friends-cleanup', '17 * * * *', $job$
      delete from public.presence where updated_at < now() - interval '1 day';
      delete from public.friend_invites where expires_at < now() - interval '7 days';
      delete from public.friend_invite_failures where at < now() - interval '1 day';
    $job$);
  end if;
end $$;
