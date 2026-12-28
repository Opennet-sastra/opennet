# Theme background pictures

Put a picture here to show it behind the whole app while that theme is on. The
cards, header and tab bar turn into tinted glass over it by themselves.

- Name: the theme's id, as WebP. `webline-dark.webp`, `stormforge-dark.webp`,
  `arc-core-dark.webp`, `sanctum-dark.webp`, `gamma-dark.webp`,
  `vanguard-dark.webp`, `night-claw-dark.webp`. Any other theme id works too.
- Size: portrait, about 900 x 1800, at most 400 KB. It ships inside the app.
- Keep the main subject in the upper middle: text sits on top of it.
- Every text colour must keep 4.5:1 everywhere on it. `cargo test` checks this
  and names the spot that is too bright (or, for a light theme, too dark).

A theme's tile on the Themes screen uses two more files:

- `thumbs/<theme id>.webp`: the background at 240 x 320, at most 24 KB.
- `faces/<theme id>.webp`: a square close-up of the face, 160 x 160, at most
  16 KB, without the dimming of the background.

Without them the tile shows the theme's colours.

Only add pictures this project may publish.
