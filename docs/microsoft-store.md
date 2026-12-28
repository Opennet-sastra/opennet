# Microsoft Store

The Store gets an **MSIX** package, built by the Microsoft Store workflow
(`.github/workflows/store.yml`). Microsoft signs it and updates installed
copies, so no code-signing certificate is needed (an EXE listing needs one).
The installer on GitHub Releases stays as it is.

## What differs in the Store build

`OPENNET_STORE_BUILD=1` (`core::channel::STORE`):

- No "Check for updates" and no update banner: the Store updates the app.
- No Support opennet: supporters get a higher friend limit, and the Store has
  its own rules for payments that unlock something.

## Once: the account and the name

1. Register at <https://storedeveloper.microsoft.com> as an individual.
2. In Partner Center: Apps and games → New product → MSIX or PWA app, and
   reserve the name.
3. Open the product's **Product identity** page and copy into
   `packaging/windows/store-identity.json` (none of these is secret; every
   installed package shows them):

   | Partner Center | JSON |
   |---|---|
   | Package/Identity/Name | `name` |
   | Package/Identity/Publisher (`CN=…`) | `publisher` |
   | Package/Properties/PublisherDisplayName | `publisherDisplayName` |

   `DisplayName` (twice) in `packaging/windows/AppxManifest.xml` must be the
   reserved name.

This is done: the product is `opennet-sastra`, Store ID `9MV67H69PP6L`.

## Each version

1. Release as usual, so `Cargo.toml` has a new version.
2. In the **public** repo: Actions → Microsoft Store → Run workflow. (In a dev
   repo the package is a dev build with developer tools: never submit it.)
3. Download `opennet-store.msix` from the run and upload it under Packages.

## The submission form

- **Privacy policy:** <https://opennet.punith.tech/privacy/>
- **Category:** Education. **Price:** free.
- **runFullTrust:** "A desktop (Win32) app written in Rust, packaged as MSIX."
- **Location:** shows which campus building you are in, on the campus map.
- **Description:** say that opennet is unofficial and not run by SASTRA. The
  Store refuses apps that seem to speak for an organisation without its
  permission.
- **Notes for certification:** the app needs a university login, and the
  [Store policies](https://learn.microsoft.com/windows/apps/publish/store-policies)
  ask for a way to test without one. That is demo mode (below). Never give a
  real student's password. Paste:

  > opennet needs a SASTRA University student login, which we can't share. To
  > test every feature without one: start the app, pick any theme if asked,
  > and press **Try the demo** on the first screen. No account and no network
  > are needed. All data shown is made up, including two friends on the campus
  > map (More → Friends, and the Map tab). **Exit demo** at the top deletes it
  > and returns to the sign-in screen. The
  > demo never reads the device's location: it shows a made-up one.

## Demo mode

"Try the demo" on both sign-in screens (every build has it). `features::demo`
fills a separate folder, `<app data>/demo/`, with a made-up student and points
the app there (`core::demo`); no request leaves the device while it runs, and
leaving deletes the folder. A new feature that talks to a server must answer
from the demo's data when `demo::active()`.

## Checking the package

Pull requests that touch the packaging install it on a Windows runner with a
test identity and check that the app starts. On your own Windows PC, after
`dx build --platform desktop --release` with `OPENNET_STORE_BUILD=1` and
`RUSTFLAGS=-C target-feature=+crt-static`:

```powershell
tools/windows-msix.ps1 -Out dist/opennet-test.msix -Test
# as administrator, once per package:
Import-Certificate dist/opennet-test.msix.cer -CertStoreLocation Cert:\LocalMachine\TrustedPeople
Add-AppxPackage dist/opennet-test.msix
```
