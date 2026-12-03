# Student details (hosteller, gender, date of birth)

> Status: **built.** Not yet tested on a phone against the live portal.

Three things the portal doesn't give us. sastrakit deliberately does not parse
DOB or gender from the profile page, and residence only arrives after the
first sync. Later features need them:

| Answer | Used for |
|---|---|
| Hosteller / day scholar | Mess menu (day scholars have no mess), hostel tab, home cards |
| Gender (Male · Female · Prefer not to say) | Picking the boys' or girls' mess when the hostel name doesn't say |
| Date of birth | The parent portal's password: sastrakit can use it as a fallback data source, and later for friends' timetables |

## Flow

1. Right after sign-in, a bottom sheet **"A few details about you"** opens
   over Home. It has three fields, **Skip for now** and **Save**.
2. Saving or skipping marks the account as prompted, so the sheet never
   opens by itself again for that account.
3. **Settings → Your details** shows a summary
   (`Hosteller · Female · DOB saved`) and reopens the same sheet to change
   anything.
4. Signing out wipes the answers along with all other local data.

The residence choice is pre-filled from the portal profile once a sync has
stored it.

## Storage

All of it is per student, inside sastrakit, so sign-out wipes it:

| Key (`Store::set_setting`) | Value |
|---|---|
| `details.residence` | `hosteler` / `day_scholar` (sastrakit's `Residence`) |
| `details.gender` | `male` / `female` / `unspecified` |
| `details.dob_saved` | `1` once a DOB is saved |
| `details.prompted` | `1` once the sheet was answered or skipped |

The **DOB is write-only**. It goes through `Sastrakit::set_parent_dob`,
which encrypts it in the vault, and the app never reads it back. To change
it, enter a new one; leaving the field empty keeps the saved one.

## Reading it from another feature

```rust
let details = crate::features::student_details::use_details();
if let Some(d) = details.get() {
    // d.residence: Option<Residence>, d.gender: Option<Gender>, d.dob_saved
}
```

`get()` is `None` while signed out or before the first load.

## Validation

The DOB must be a real date, at least 14 and at most 80 years before today.
Residence and gender are required to save. On the first save the DOB is
required too; after that it is optional.
