-- Delete account (Settings → Account → Delete opennet account).
--
-- Deletes the caller's own auth user. The foreign keys take the rest with it:
-- profile, friendships, invites and presence, and Supabase's own sessions and
-- identities. Problem reports only lose their user_id by foreign key, so the
-- ones sent while signed in are deleted here first.
--
-- Safe to call twice: the second call finds nothing. Friends on the Cloudflare
-- service are deleted by the app before this (DELETE /v1/me/account), because
-- that call needs an account that still exists.
create function public.delete_my_account() returns void
language plpgsql security definer set search_path = '' as $$
declare uid uuid := public.require_uid();
begin
  delete from public.feedback where user_id = uid;
  delete from auth.users where id = uid;
end $$;

revoke execute on function public.delete_my_account() from public, anon;
grant execute on function public.delete_my_account() to authenticated;
