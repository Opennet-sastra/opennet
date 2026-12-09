-- Follow-up to map_friends, from the Supabase advisors after applying it.
--
-- Supabase grants EXECUTE on new public functions to `authenticated` by default
-- privileges, so the revoke from public/anon in map_friends left these internal
-- functions callable over /rest/v1/rpc. Trigger functions fail when called
-- directly, but they should not be exposed at all.
revoke execute on function public.handle_new_user(), public.profiles_sharing_off(),
  public.profiles_touch(), public.require_uid() from authenticated;

-- Covering index for the redeemed_by foreign key (profile deletes set it null).
create index friend_invites_redeemed_by_idx on public.friend_invites (redeemed_by);

-- A primary key for the failure log.
alter table public.friend_invite_failures add column id bigint generated always as identity primary key;
