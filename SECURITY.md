# Security policy

opennet handles student portal credentials and, for the optional friends
feature, a Google account and campus location (as a 30 m grid spot, not coordinates). Please report
security problems privately.

## Reporting a vulnerability

Use GitHub's **private vulnerability reporting**:
[Security → Report a vulnerability](https://github.com/Opennet-sastra/opennet/security/advisories/new).
Do not open a public issue for security bugs.

Include what you found, how to reproduce it, and what an attacker could do.
We aim to reply within a week.

Issues in login, captcha solving, scraping or credential storage usually
belong to [sastrakit](https://github.com/Opennet-sastra/sastrakit/security);
report there if you are sure, here if you are not.

## Scope

- The app in this repository (Android, Windows, Linux, macOS builds).
- The Supabase schema, RLS policies and RPCs in `supabase/`.
- The friends and presence Worker in `services/presence-worker/`.

The Supabase anon key and Google OAuth web client id in `.cargo/config.toml`
are public by design; access is enforced by row level security.
