# In-app reports (More → Report a problem)

Students report bugs and ideas from the app without a GitHub account.

```
app ── submit_feedback() ──▶ Supabase public.feedback ──▶ feedback.yml (every 3 h) ──▶ GitHub issue
```

- **App** (`src/features/feedback/`): kind (problem / idea / other), title,
  details, optional contact. It also sends the app version and platform
  (`android aarch64`), and a random install id kept in the app folder
  (`install-id`), used only for the rate limit. No register number, portal
  data or Google email is attached. Works signed out; signed in with Google,
  the report is also tied to the account (for the per-account limit).
- **Server** (`supabase/migrations/20261221120000_feedback.sql`): clients can
  only call `submit_feedback()`; nobody can read the table except the service
  role. Limits: 5 reports per install and per account a day, 300 a day in
  all. Sent reports are deleted after 30 days (pg_cron).
- **Issues** (`.github/workflows/feedback.yml`, public repo): every 3 hours (or run by
  hand) it files each new report as an issue labelled `feedback` + `bug` /
  `enhancement`, then stores the issue URL. A report is claimed before the
  issue is made, so two runs can't file it twice; a failed issue is retried.
  The text is put in a code block, so @mentions and links aren't rendered.

## Switching it on (in the repository that should receive the issues)

1. Secret `SUPABASE_SERVICE_ROLE_KEY`: Supabase dashboard → Project settings
   → API keys → **Secret keys** → `sb_secret_…` (the legacy `service_role`
   key works too). It bypasses row level security: keep it only in this
   secret.
2. Variable `FEEDBACK_ISSUES` = `true`.
3. Variable `SUPABASE_URL` (already set for the release workflow).

It runs in the **public** repository (`Opennet-sastra/opennet`), so students
can see and follow their reports. The app says the title and details are
public. The optional contact is never put in an issue: the issue only says one
was left, and the team reads it in Supabase (table `feedback`, by report
number). Turn it on in one repository only (not the dev repo too), or the
reports are split between them. Actions minutes are free on public repos.
