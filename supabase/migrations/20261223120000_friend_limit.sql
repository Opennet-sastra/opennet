-- Friend limit: at most 5 friends per person (docs/friends.md).
--
-- Running the servers for everyone costs real money, so each account can have
-- 5 friends until it helps keep opennet going. The app counts timetable-only
-- friends (kept on the phone, never on the server) against the same 5; the
-- server can only count the friendships it knows about.
--
-- Adding a friend is refused when EITHER side already has the limit: the
-- person redeeming the code and the person who made it. The error carries the
-- stable hint `friend_limit`, which the app turns into its "You're at 5
-- friends" card. Nobody loses a friend: people who already have more than 5
-- keep them all, and only new friendships are blocked.
--
-- Every function that inserts into public.friendships is redefined below with
-- `create or replace`, body, signature and security settings unchanged apart
-- from the check (EXECUTE grants stay as they were; they live on the function):
--   - redeem_invite(text)           from 20261203062736_map_friends
--   - redeem_invite_v2(text, text)  from 20261220120000_friends_v2
-- The limit lives in one place, friend_limit(); change the 5 there (and in
-- the app's FRIEND_LIMIT and the dev worker's MAX_FRIENDS).

-- ── Helpers ─────────────────────────────────────────────────────────────────

-- The limit.
create function public.friend_limit() returns int
language sql immutable set search_path = '' as $$ select 5 $$;

-- How many friends `u` has. Internal: only the functions below call it.
create function public.friend_count(u uuid) returns int
language sql stable security definer set search_path = '' as $$
  select count(*)::int from public.friendships f where f.user_id = u
$$;

revoke execute on function public.friend_limit(), public.friend_count(uuid)
  from public, anon, authenticated;

-- ── redeem_invite (map_friends) ─────────────────────────────────────────────

-- Redeem a friend's code: makes the friendship in both directions.
-- Errors carry a stable hint the app can map to a message:
-- invite_rate_limited, invite_own, already_friends, friend_limit. A wrong,
-- used or expired code returns no rows.
create or replace function public.redeem_invite(p_code text)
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
  -- Either side at the limit: no new friendship.
  if public.friend_count(uid) >= public.friend_limit()
     or public.friend_count(inv.created_by) >= public.friend_limit() then
    raise exception 'friend limit reached' using errcode = 'P0001', hint = 'friend_limit';
  end if;

  update public.friend_invites set redeemed_by = uid, redeemed_at = now() where code = inv.code;
  insert into public.friendships (user_id, friend_id) values (uid, inv.created_by), (inv.created_by, uid);

  return query select p.id, p.display_name, p.avatar_url from public.profiles p where p.id = inv.created_by;
end $$;

-- ── redeem_invite_v2 (friends_v2) ───────────────────────────────────────────

-- redeem_invite plus the sealed reply for the code's creator. Same errors and
-- rate limit as redeem_invite; also returns the creator's reg no.
create or replace function public.redeem_invite_v2(p_code text, p_reply text default null)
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
  -- Either side at the limit: no new friendship. (Already friends is not a
  -- new friendship, so it is never refused here.)
  if not public.is_my_friend(inv.created_by)
     and (public.friend_count(uid) >= public.friend_limit()
          or public.friend_count(inv.created_by) >= public.friend_limit()) then
    raise exception 'friend limit reached' using errcode = 'P0001', hint = 'friend_limit';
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
