-- In-app problem reports (More → Report a problem).
--
-- The app sends a report with submit_feedback(), signed in with Google or not.
-- Clients can't read the table. A GitHub Actions job (.github/workflows/
-- feedback.yml, with the service role key) turns new reports into GitHub
-- issues and marks them sent; sent reports are deleted after 30 days.
--
-- Abuse limits: per install (a random id the app keeps), per Google account,
-- and for everyone together per day.

create table public.feedback (
  id bigint generated always as identity primary key,
  created_at timestamptz not null default now(),
  kind text not null check (kind in ('bug', 'idea', 'other')),
  title text not null check (char_length(title) between 3 and 120),
  body text not null check (char_length(body) between 10 and 4000),
  contact text check (char_length(contact) <= 200),
  app_version text not null check (char_length(app_version) between 1 and 40),
  platform text not null check (char_length(platform) between 1 and 80),
  install_id text not null check (install_id ~ '^[0-9a-f]{32}$'),
  user_id uuid references auth.users (id) on delete set null,
  sent_at timestamptz,
  issue_url text
);

create index feedback_unsent on public.feedback (id) where sent_at is null;
create index feedback_recent on public.feedback (created_at);

alter table public.feedback enable row level security;
revoke all on public.feedback from anon, authenticated;

-- Returns the report's id. Errors (hint): feedback_rate_limited, feedback_busy.
create function public.submit_feedback(
  p_kind text,
  p_title text,
  p_body text,
  p_contact text,
  p_app_version text,
  p_platform text,
  p_install_id text
) returns bigint
language plpgsql security definer set search_path = '' as $$
declare
  uid uuid := auth.uid();
  new_id bigint;
begin
  if (select count(*) from public.feedback f
       where f.install_id = p_install_id and f.created_at > now() - interval '1 day') >= 5
     or (uid is not null and (select count(*) from public.feedback f
       where f.user_id = uid and f.created_at > now() - interval '1 day') >= 5) then
    raise exception 'too many reports today' using errcode = 'P0001', hint = 'feedback_rate_limited';
  end if;
  if (select count(*) from public.feedback f where f.created_at > now() - interval '1 day') >= 300 then
    raise exception 'too many reports today' using errcode = 'P0001', hint = 'feedback_busy';
  end if;

  insert into public.feedback (kind, title, body, contact, app_version, platform, install_id, user_id)
  values (p_kind, btrim(p_title), btrim(p_body), nullif(btrim(coalesce(p_contact, '')), ''),
          p_app_version, p_platform, lower(p_install_id), uid)
  returning id into new_id;
  return new_id;
end $$;

revoke execute on function public.submit_feedback(text, text, text, text, text, text, text) from public;
grant execute on function public.submit_feedback(text, text, text, text, text, text, text)
  to anon, authenticated;

-- Sent reports are kept 30 days (the issue has the text), then dropped.
do $$
begin
  if exists (select 1 from pg_extension where extname = 'pg_cron') then
    perform cron.schedule('feedback-cleanup', '41 3 * * *', $job$
      delete from public.feedback where sent_at < now() - interval '30 days';
    $job$);
  end if;
end $$;
