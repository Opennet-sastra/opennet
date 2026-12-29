# Checking pull requests

Every pull request from someone else gets one comment with a checklist, updated
on each push. It reads the diff and never runs the code, so it is safe on a
stranger's pull request.

| Sign | Meaning | Do |
|---|---|---|
| ⛔ | Looks harmful or wrong. The check turns red | Get a fix or a good explanation before merging |
| 🔒 | Touches a sensitive part | Read every changed line there |
| 🟡 | Unusual, untidy or incomplete | Look |
| ✅ | Nothing found | Still read the diff |

## Running it

- **By itself** on every pull request, except yours. To skip more people, set
  the repository variable `PR_CHECK_SKIP`, for example `megabyte44,someone`
  (without it: `megabyte44`).
- **On your own, or any other:** Actions → **Pull request check** → Run
  workflow → the number. The result is on the run's page; tick *comment* to
  also post it.
- **On your computer:** `just pr-check 123`, or for the public repository
  `just pr-check 123 Opennet-sastra/opennet`.

## What it checks

**⛔ Dangerous**

| Check | Finds |
|---|---|
| Keys and private files | API keys, private keys, database passwords, Supabase server keys, keystores, `.env`, the private map |
| Hidden characters | Invisible or right-to-left characters that make code read differently |
| Programs, archives, links | `.exe`, `.so`, `.jar`, `.zip`, symlinks, submodules |
| Fixed values | UPI ID, package ID, download link, Supabase and Worker addresses |
| New servers | The app talking to an address the project doesn't use yet |
| Passwords in logs or URLs | Password, date of birth, token or cookie printed or put in an address |
| Unsafe code, started programs | `unsafe`, `Command::new`, loading code at run time, `curl … \| sh` |
| Android | New permissions, components open to other apps, weakened HTTPS |
| Libraries from elsewhere | Git address, local folder, other registry, `[patch]` |
| Database rules | Row level security off, grants, `security definer`, drops; edited old migrations |
| CI limits | Secrets, more rights, `pull_request_target`, our own machine |

**🔒 Sensitive:** sign-in and passwords · location and friends · database and
server · build, CI and tools · Android native code · payments and updates · new
libraries · npm packages · a version change (merging it to public `master` makes
a release).

**🟡 Worth a look:** long encoded text · JavaScript or raw HTML put in the page ·
tests removed, warnings silenced · possible student data · colours outside the
palette · new links · files over 300 KB · several features at once · shared
files · very big changes · empty description · screen change without a
picture · merge conflicts · GitHub account younger than 30 days.

## What only you can check

- **Read before you run.** Building a pull request runs its code on your
  computer (`build.rs`, tests, libraries). Look at ⛔ and 🔒 first.
- **"Approve and run"** on a first-time contributor's CI does the same on
  GitHub's machine, or in the dev repository on **ours**. Read first there too.
- Does it do what the title says, and nothing more?
- Try it on a phone: signed in, demo, offline, light and dark.

It finds the usual tricks and mistakes, not a clever attacker. If a ⛔ is fine
after you looked, merge anyway: the check doesn't block you.

## Changing it

The rules are lists at the top of `tools/pr-check.py`; the tests are
`python3 -m unittest discover -s tools -p 'test_pr_check.py'`. A new feature
that handles passwords, places or money belongs in `AREAS`.

A pull request can't switch the check off: it always runs the target branch's
version. Keep `.github/workflows/pr-check.yml` from ever building or running
the pull request's files, and give it no secrets.
