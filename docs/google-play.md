# Google Play

Everything the repository needs to publish on Google Play is built. What is
missing is a Play Console account. This page connects one, in order, then
covers releases, problems and what will need attention later.

The APK on GitHub Releases stays as it is.

## How it works

```text
version bump → public master → GitHub Release → Google Play workflow
                                                  1. checks the setup
                                                  2. builds, signs and checks the bundle (.aab)
                                                  3. starts it on an Android 16 emulator
                                                  4. uploads it to closed testing (alpha)
you, when it looks good → "promote" to production at 10% → "rollout" to 50%, then 100%
```

**Who may do what.** The workflow refuses everything else:

| Repository | Builds | Can change on Play |
|---|---|---|
| `Opennet-sastra/opennet` | The app itself | Closed testing, open testing, production |
| `Indrajitvp/opennet-dev` | Dev builds, with developer tools | Internal testing only |

A dev build has a version code just below the release of the same version, so
testers get the release when it comes and the two never clash. Google holds
the dev repository to testing tracks too: it has its own service account.

| File | Does |
|---|---|
| `.github/workflows/play.yml` | The workflow |
| `tools/android-release.sh --play` | Makes the bundle: target SDK, 16 KB pages, arm64 only |
| `tools/play-bundle.sh` | Signs it and checks what Play would refuse |
| `tools/play-smoke.sh` | Starts the app on the emulator and opens the demo |
| `tools/play-publish.py` | Uploads, promotes, rolls out, halts |
| `packaging/play/whatsnew/en-GB.txt` | "What's new" in the listing, at most 500 characters |

The Play build differs from the APK (`core::channel::PLAY`): "Check for
updates" opens the Play page, Share links to it, and Support opennet says in
words that support is on the website. Never add a price, button or link there:
Google's [payment rules](https://support.google.com/googleplay/android-developer/answer/10281818)
don't let an app lead people to another way to pay, and supporters get
something digital for it.

Until it is connected, nothing changes: releases skip the Google Play job.

---

## Connect it

### 1. Open the account

1. Register at <https://play.google.com/console/signup>: a one-time fee and an
   identity check. The person whose account it is becomes the public developer.
2. **Personal or organisation?** A new personal account must first run a
   [closed test with at least 12 testers for 14 days in a row](https://support.google.com/googleplay/android-developer/answer/14151465)
   before it can publish to everyone. Plan about three weeks.

### 2. Create the app

Play Console → **Create app**: name `opennet`, language **English (United
Kingdom) – en-GB**, App, Free. (With another language, rename
`packaging/play/whatsnew/en-GB.txt` to match.)

### 3. Choose the signing key — before the first release

Do this one carefully: it can't be changed once the app is out in open testing
or production.

Google signs what phones install. Give it **our existing release key**
(`opennet-release.jks`), not a new one of Google's. Then:

- people who have the GitHub APK can update from Play, and the other way round,
  without losing their data;
- Google sign-in keeps working, because it is tied to that key.

In the app: **Test and release → App integrity → Play app signing → Change
signing key → Provide a copy of your app signing key**, and follow the steps
there (they use Google's PEPK tool on `opennet-release.jks`).

If you let Google make its own key instead, add another Android OAuth client in
Google Cloud (project `opennet-sastra`) with the SHA-1 that page shows, or
Google sign-in fails in the Play version.

### 4. Make an upload key

A second key that only proves uploads come from us. If it leaks, Google can
replace it; the release key can't be replaced.

```bash
keytool -genkeypair -v -keystore opennet-upload.jks -storetype PKCS12 \
  -alias upload -keyalg RSA -keysize 4096 -validity 10000

R=Opennet-sastra/opennet
base64 -w0 opennet-upload.jks | gh secret set PLAY_UPLOAD_KEYSTORE_BASE64 -R $R
gh secret set PLAY_UPLOAD_KEYSTORE_PASSWORD -R $R    # asks for it
gh secret set PLAY_UPLOAD_KEY_ALIAS -R $R --body upload
```

Back up `opennet-upload.jks` and its password. Never commit it. (Without these
secrets the workflow signs uploads with the release key.)

### 5. Upload the first bundle by hand

Google's API can't start an app; the first bundle goes in through the website.

1. Public repo → **Actions → Google Play → Run workflow** → action `build`.
2. Download `google-play` from the run and unzip it.
3. Play Console → **Testing → Closed testing → Create new release** → upload
   `opennet.aab`, add yourself as a tester, roll out.

### 6. Let GitHub publish

No password or key file: GitHub proves who it is and Google gives it a login
that lasts an hour. Paste this in [Cloud Shell](https://shell.cloud.google.com)
as an owner of the project:

```bash
PROJECT=opennet-sastra
PUBLIC=Opennet-sastra/opennet
DEV=Indrajitvp/opennet-dev
gcloud config set project $PROJECT
gcloud services enable androidpublisher.googleapis.com iamcredentials.googleapis.com sts.googleapis.com
gcloud iam service-accounts create play-publisher --display-name "GitHub: Google Play"
gcloud iam service-accounts create play-testing --display-name "GitHub dev: internal testing"

# Only the public repository's google-play environment and the dev repository's main.
gcloud iam workload-identity-pools create github --location global
gcloud iam workload-identity-pools providers create-oidc github --location global \
  --workload-identity-pool github --issuer-uri https://token.actions.githubusercontent.com \
  --attribute-mapping "google.subject=assertion.sub,attribute.repository=assertion.repository" \
  --attribute-condition "(assertion.repository == '$PUBLIC' && assertion.environment == 'google-play') || (assertion.repository == '$DEV' && assertion.ref == 'refs/heads/main')"

POOL=projects/$(gcloud projects describe $PROJECT --format 'value(projectNumber)')/locations/global/workloadIdentityPools/github
allow() { # <service account> <repository>
  gcloud iam service-accounts add-iam-policy-binding $1@$PROJECT.iam.gserviceaccount.com \
    --role roles/iam.workloadIdentityUser --member "principalSet://iam.googleapis.com/$POOL/attribute.repository/$2"
}
allow play-publisher $PUBLIC
allow play-testing $DEV

echo "PLAY_WORKLOAD_IDENTITY_PROVIDER = $POOL/providers/github"
echo "PLAY_SERVICE_ACCOUNT (public)   = play-publisher@$PROJECT.iam.gserviceaccount.com"
echo "PLAY_SERVICE_ACCOUNT (dev)      = play-testing@$PROJECT.iam.gserviceaccount.com"
```

Then:

1. **Play Console → Users and permissions → Invite new users**: the
   `play-publisher@…` address. Under App permissions add opennet with **View
   app information**, **Release to production…** and **Release apps to testing
   tracks**. Nothing else. Then invite `play-testing@…` the same way, with only
   **View app information** and **Release apps to testing tracks**.
2. **GitHub → Settings → Environments → New environment** `google-play`.
   Under Deployment branches and tags allow `master` and `v*`. Add yourself as
   a required reviewer if every change to Play should wait for a click.
3. **GitHub → Settings → Secrets and variables → Actions → Variables**: add the
   two values the script printed for the public repository. The dev repository
   gets its own two.

### 7. Test the connection

Actions → Google Play → Run workflow → `check`. It lists the tracks and
changes nothing. An error says what to fix.

### 8. Turn it on

```bash
gh variable set PLAY_PUBLISH -R Opennet-sastra/opennet --body true
```

From now on every GitHub Release also goes to closed testing.

**Internal testing from the dev repository.** Set its two values and
`PLAY_PUBLISH` = `true` there. Then each new `version` in `Cargo.toml` on `main`
is built as a dev build, tested on the emulator and uploaded to internal
testing. For another build of the same version: Run workflow → `publish`.

| Variable | Default | Meaning |
|---|---|---|
| `PLAY_PUBLISH` | off | `true`: publish after each GitHub Release |
| `PLAY_TRACK` | `alpha` | Track it goes to (public repository only): `alpha` (closed testing), `beta` (open testing), `production` |
| `PLAY_STATUS` | `completed` | `draft`: upload only, you start it in the Console. Google asks for this while the app has never been published |

---

## Before Google reviews it

The Console's Dashboard lists the forms. These are the ones that need thought.

**Still to build or change** (Google rejects the app without them):

- [x] **Delete account.** More → Account → *Delete opennet account*, and
  <https://opennet.punith.tech/delete-account/> for people without the app
  (paste that link in the Data safety form). A request from the page arrives
  by email. Reply to the address to confirm it is theirs, then delete the
  person in both places: MongoDB `users`, `links`, `presence` (what
  `deleteAccount` in `services/presence-worker/src/store.ts` does), then
  Supabase → Authentication → Users → Delete.
- [x] **Privacy policy** (<https://opennet.punith.tech/privacy/>): must match
  the Data safety form. Change both together.
- [ ] **Video of background location**: about 30 seconds showing the
  explanation in the app, Android's prompt, and a friend seeing the building.
- [x] **Pictures and texts**: `packaging/play/listing/`.

**What to answer:**

| Form | Answer |
|---|---|
| App access | Restricted. Paste the demo instructions below |
| Ads | No |
| Target audience | 18 and over |
| Category | Education |
| Background location | Core feature: shares your campus building with friends you added, also while the app is closed. Off until you turn it on |
| Foreground service (location) | Live sharing on campus, with a notification while it runs |
| Data safety: collected | Name, email, user IDs, photo; location (friends' map); the reports people send. Check each against the privacy policy |
| Data safety: not collected | Portal password, marks, attendance: they stay on the phone |
| Data safety: security | Encrypted in transit: yes. Deletion can be requested: yes, <https://opennet.punith.tech/delete-account/> |

**Demo instructions for the reviewer:**

Username and password: the repository's `REVIEW_USER` variable and
`REVIEW_PASSWORD` secret. The Play build opens the demo when they are typed on
the portal sign-in screen (`src/features/demo/review.rs`). They must be set
before the bundle is built, and match what the form says. They open nothing
but made-up data. Instructions for the form:

> This login opens a demo with made-up data, because opennet needs a SASTRA
> University student account, which we can't share. Start the app, pick any
> theme if asked, press **Skip for now** on the Google screen, then enter the
> username and password and press **Sign in**. **Try the demo** on the same
> screens opens the same demo without a password. Every feature works, with no
> network needed, including two made-up friends on the campus map. **Exit
> demo** at the top returns to the sign-in screen.

**Description:** say clearly that opennet is unofficial and not run by SASTRA.
Don't use the university's logo in the pictures. Google removes apps that look
like an organisation's own.

---

## Releasing

A normal release (docs/releasing.md) reaches closed testing by itself. Edit
`packaging/play/whatsnew/en-GB.txt` in the same change if you want better
release notes. The rest is Actions → Google Play → Run workflow, on `master`:

| To do | Action | Fields |
|---|---|---|
| Give testers' version to 10% of everyone | `promote` | from `alpha`, track `production`, fraction `0.1` |
| Give it to more people | `rollout` | track `production`, fraction `0.5`, then `1` |
| Stop a bad version | `halt` | track `production` |
| See what is where | `check` | |
| Upload again after a failure | `publish` | the track |
| Get a bundle without uploading | `build` | |

- **The very first production release** can't be staged: fraction `1`.
- **Halt** only stops new installs. Phones that have the version keep it: fix
  it and release a higher version number. Play never goes back to a lower one.
- **Reviews**: if Google is still reviewing a change, the workflow stops rather
  than cancel that review. Wait, or tick `replace_review`.

## When something fails

| Message | Fix |
|---|---|
| Google Play is not connected yet | Steps 6 and 8: the two variables are missing |
| Package not found | Step 5: no bundle was ever uploaded by hand |
| draft app | Status `draft`, then start the release in the Console |
| does not have permission | Step 6: the invitation in Users and permissions. A new one can take a while |
| unauthorized_client, or the attribute condition | The job is not in this repository's `google-play` environment, or a name differs from step 6 |
| signed with the wrong key | The upload key secrets differ from Console → App integrity → Upload key certificate |
| Version code already used | Bump `version` in `Cargo.toml` |
| may or may not have gone through | Run `check` first, then decide |
| Could not set '…' (did dx's template change?) | A Dioxus update changed its Android project: adjust the `--play` part of `tools/android-release.sh` |

## Later

**With dates**

| When | What |
|---|---|
| Every year by 31 August | Google raises the lowest [target SDK](https://developer.android.com/google/play/requirements/target-sdk) (now 36, Android 16). Raise `PLAY_SDK` in `tools/android-release.sh`, read Android's list of behaviour changes, run `build` |
| 2027 | [Developer verification](https://developer.android.com/developer-verification/guides) goes worldwide: Android will want apps from outside Play, our GitHub APK included, registered to a verified developer. The Play Console account covers it; check that the package name and release key are registered there |

**Worth adding**

- A Play badge on the website and in the README, once the app is public.
- Target SDK 36 for the GitHub APK too, once the Play build has proven itself.
- Crash reports: Play Console → Android vitals shows Kotlin crashes readably.
  Rust ones need the library's debug symbols, which release builds strip.
- 32-bit phones (`armv7`): Play hides the app from them, as the Rust library is
  arm64 only.
- Play's in-app update prompt, instead of waiting for automatic updates.
- Donations: only through Google Play Billing or not at all in this build.

**Keep safe:** `opennet-release.jks`, `opennet-upload.jks`, both passwords, and
the login (with its second factor) of the Play Console owner. Give one more
person admin access, so that one lost phone doesn't lock the app.
