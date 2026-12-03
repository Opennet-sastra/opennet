# Account (Google sign-in)

The app's own identity is a **Google account**, signed in through Supabase Auth.
Friends, the shared campus zone and anything synced later belong to it. The
student-portal login (`features::auth`, register number + password) is separate
and stays on the device.

Code: `src/features/account/` (model / logic / service / state / ui),
`src/core/supabase.rs` (compiled-in project + shared HTTP client).

## Flow

1. **Welcome** (`/welcome`) is the first screen until a Google account is signed
   in. "Skip for now" skips it for this run only (development).
2. **Continue with Google** opens the system browser at
   `<project>/auth/v1/authorize?provider=google&redirect_to=http://127.0.0.1:<port>/auth-callback&code_challenge=…`
   (PKCE, S256).
3. The app listens on `127.0.0.1:<random port>` (RFC 8252 loopback redirect,
   5 min timeout). Supabase sends the browser back there with `?code=…`; the
   page says "You're signed in, go back to the app".
4. `POST /auth/v1/token?grant_type=pkce` with the code + verifier gives the
   session. It is sealed by the OS vault (keyring / Android Keystore, separate
   key `opennet/google`) into `<data dir>/google-session.json`.
5. Then the portal Login, then Home. Settings → **Google account** shows the
   user, a **Supabase profile** check (reads the user's own `profiles` row
   through RLS: proves the sign-up trigger and policies work) and Sign out.

Tokens refresh when they have < 2 min left (`AccountState::fresh_session`). A
rejected refresh token signs out; offline keeps the session.

## Setup (done 2026-12-03)

- Google Cloud project `opennet-sastra` (created via Firebase): web OAuth client,
  redirect URI `https://bxvjxstnsjuizsieqeuu.supabase.co/auth/v1/callback`,
  audience published (basic scopes only, no verification needed).
- Supabase: Google provider enabled; redirect URLs `opennet://auth-callback`,
  `http://127.0.0.1:*/auth-callback`.
- `SUPABASE_URL` and `SUPABASE_ANON_KEY` are compiled in. `.cargo/config.toml`
  sets them for every local build (both are public; real environment variables
  override, e.g. in CI, see docs/releasing.md). Without them Welcome shows "This
  build has no Supabase project".

## Later

- Several portal accounts under one Google account, switched from the top bar.
- Android: the loopback flow works through the browser; a native Credential
  Manager sheet can replace it later.
