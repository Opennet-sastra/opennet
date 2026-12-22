-- Friends v2 (docs/friends.md): one QR adds a friend for the map and the
-- timetable, both ways.
--
-- The QR carries the invite code plus the shower's reg no, DOB and a one-time
-- public key. The scanner redeems the code here as before, and hands back its
-- own reg no + DOB *sealed to that key* (`reply`). The server stores those
-- bytes but cannot read them; the shower's phone collects them with
-- claim_invite_replies(), which clears them. Timetables themselves never come
-- here: each phone reads its friends' timetables from SASTRA's parent portal.
--
-- Also: the student's reg no on the profile (visible only to friends), and a
-- per-friend "share my spot" switch. Old apps keep working: no function they
-- call changes its arguments, and new columns default to today's behaviour.

-- ── Columns ─────────────────────────────────────────────────────────────────

-- The opennet account's own portal identity, set by the app after portal login.
alter table public.profiles
  add column reg_no text check (reg_no is null or reg_no ~ '^[A-Z0-9]{5,16}$');

-- Row (me -> them): do I show them my spot on the map?
alter table public.friendships
  add column share_zone boolean not null default true;

-- The scanner's sealed card for the invite's creator (base64url, ~100 chars).
alter table public.friend_invites
  add column reply text check (reply is null or (char_length(reply) <= 600 and reply ~ '^[A-Za-z0-9_-]+$'));

-- ── Ghost column, if map_friends_ghost was never applied ────────────────────
-- friends_presence() is redefined below with the ghost column and the
-- per-friend switch; this replaces map_friends_ghost's version too.

drop function if exists public.friends_presence();

create function public.friends_presence()
returns table (
  friend_id    uuid,
  display_name text,
  avatar_url   text,
  zone_id      text,
  updated_at   timestamptz,
  ghost        boolean
)
language sql stable security definer set search_path = '' as $$
  select p.id, p.display_name, p.avatar_url,
         case when p.sharing and theirs.share_zone and pr.updated_at > now() - interval '30 minutes' then pr.zone_id end,
         case when p.sharing and theirs.share_zone and pr.updated_at > now() - interval '30 minutes' then pr.updated_at end,
         not (p.sharing and theirs.share_zone)
    from public.friendships f
    join public.friendships theirs on theirs.user_id = f.friend_id and theirs.friend_id = f.user_id
    join public.profiles p on p.id = f.friend_id
    left join public.presence pr on pr.user_id = f.friend_id
   where f.user_id = public.require_uid()
   order by p.display_name
$$;

-- ── RPCs ────────────────────────────────────────────────────────────────────

-- Everything the Friends screen needs in one call: friends with name, reg no,
-- spot (respecting ghost mode and their per-friend switch) and whether *I*
-- share my spot with each of them.
create function public.friends_overview()
returns table (
  friend_id    uuid,
  display_name text,
  avatar_url   text,
  reg_no       text,
  zone_id      text,
  updated_at   timestamptz,
  ghost        boolean,
  i_share_zone boolean,
  since        timestamptz
)
language sql stable security definer set search_path = '' as $$
  select p.id, p.display_name, p.avatar_url, p.reg_no,
         case when p.sharing and theirs.share_zone and pr.updated_at > now() - interval '30 minutes' then pr.zone_id end,
         case when p.sharing and theirs.share_zone and pr.updated_at > now() - interval '30 minutes' then pr.updated_at end,
         not (p.sharing and theirs.share_zone),
         f.share_zone,
         f.created_at
    from public.friendships f
    join public.friendships theirs on theirs.user_id = f.friend_id and theirs.friend_id = f.user_id
    join public.profiles p on p.id = f.friend_id
    left join public.presence pr on pr.user_id = f.friend_id
   where f.user_id = public.require_uid()
   order by p.display_name
$$;

-- My reg no (NULL clears it). Upper-cased, letters and digits only.
create function public.set_my_reg_no(p_reg_no text) returns void
language plpgsql security definer set search_path = '' as $$
declare
  uid uuid := public.require_uid();
  reg text := nullif(upper(regexp_replace(coalesce(p_reg_no, ''), '[^A-Za-z0-9]', '', 'g')), '');
begin
  update public.profiles set reg_no = reg where id = uid;
end $$;

-- Show or hide my spot from one friend. Nothing happens if we aren't friends.
create function public.set_friend_share_zone(p_friend uuid, p_share boolean) returns void
language plpgsql security definer set search_path = '' as $$
declare uid uuid := public.require_uid();
begin
  update public.friendships set share_zone = coalesce(p_share, true)
   where user_id = uid and friend_id = p_friend;
end $$;

-- redeem_invite plus the sealed reply for the code's creator. Same errors and
-- rate limit as redeem_invite; also returns the creator's reg no.
create function public.redeem_invite_v2(p_code text, p_reply text default null)
returns table (friend_id uuid, display_name text, avatar_url text, reg_no text)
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
    return;  -- no rows = wrong, used or expired (see redeem_invite)
  end if;
  if inv.created_by = uid then
    raise exception 'that is your own code' using errcode = 'P0001', hint = 'invite_own';
  end if;

  -- Already friends (e.g. added by typed code before): still deliver the
  -- reply, so the timetable half can complete.
  update public.friend_invites
     set redeemed_by = uid, redeemed_at = now(),
         reply = case when char_length(p_reply) <= 600 and p_reply ~ '^[A-Za-z0-9_-]+$' then p_reply end
   where code = inv.code;
  if not public.is_my_friend(inv.created_by) then
    insert into public.friendships (user_id, friend_id) values (uid, inv.created_by), (inv.created_by, uid);
  end if;

  return query select p.id, p.display_name, p.avatar_url, p.reg_no
                 from public.profiles p where p.id = inv.created_by;
end $$;

-- Replies waiting for me (one per redeemed invite of mine), then forgotten.
-- Both statements of the CTE see the same snapshot, so `picked` holds the
-- replies as they were before `cleared` nulls them.
create function public.claim_invite_replies()
returns table (code text, friend_id uuid, display_name text, reply text)
language plpgsql security definer set search_path = '' as $$
#variable_conflict use_column
declare uid uuid := public.require_uid();
begin
  return query
    with picked as (
      select i.code as c, i.redeemed_by as who, i.reply as r
        from public.friend_invites i
       where i.created_by = uid and i.reply is not null
       for update
    ), cleared as (
      update public.friend_invites u set reply = null
        from picked where u.code = picked.c
      returning u.code as c
    )
    select picked.c, picked.who, p.display_name, picked.r
      from picked
      join cleared on cleared.c = picked.c
      join public.profiles p on p.id = picked.who;
end $$;

-- ── Row level security ──────────────────────────────────────────────────────

-- Does `owner` show me their spot? Their friendship row is hidden from me
-- by RLS, so this looks as the definer (like is_my_friend).
create function public.shares_zone_with_me(owner uuid) returns boolean
language sql stable security definer set search_path = '' as $$
  select exists (select 1 from public.friendships t
                  where t.user_id = owner and t.friend_id = auth.uid() and t.share_zone)
$$;

-- Friends see your spot only while you share it with them.
drop policy "self or sharing friend" on public.presence;
create policy "self or sharing friend" on public.presence for select to authenticated
  using (user_id = (select auth.uid())
         or (public.is_my_friend(user_id)
             and exists (select 1 from public.profiles p where p.id = user_id and p.sharing)
             and public.shares_zone_with_me(user_id)));

-- The reply column is readable only through claim_invite_replies().
revoke select on public.friend_invites from authenticated;
grant select (code, created_by, created_at, expires_at, redeemed_by, redeemed_at)
  on public.friend_invites to authenticated;

-- ── Grants ──────────────────────────────────────────────────────────────────

-- RLS policies call shares_zone_with_me as the querying user.
revoke execute on function public.shares_zone_with_me(uuid) from public, anon;
grant execute on function public.shares_zone_with_me(uuid) to authenticated;

revoke execute on function public.friends_presence(), public.friends_overview(),
  public.set_my_reg_no(text), public.set_friend_share_zone(uuid, boolean),
  public.redeem_invite_v2(text, text), public.claim_invite_replies()
  from public, anon;
grant execute on function public.friends_presence(), public.friends_overview(),
  public.set_my_reg_no(text), public.set_friend_share_zone(uuid, boolean),
  public.redeem_invite_v2(text, text), public.claim_invite_replies()
  to authenticated;

-- ── Cleanup ─────────────────────────────────────────────────────────────────
-- Replies nobody collected within a day are dropped.
do $$
begin
  if exists (select 1 from pg_extension where extname = 'pg_cron') then
    perform cron.schedule('friends-reply-cleanup', '23 * * * *', $job$
      update public.friend_invites set reply = null
       where reply is not null and redeemed_at < now() - interval '1 day';
    $job$);
  end if;
end $$;
