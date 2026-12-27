# Special themes with motion and sound

Twenty-three themes that change more than colour: a short entrance when the theme is picked, an effect
where you tap, a sweep when you change tab, a quiet moving detail at the top, and optional sounds. Every other theme looks
and behaves exactly as before.

Branch `feat/special-themes`, on top of `feat/mobile-ui-rest`.

## Decisions
- Heroes: Webline, Stormforge, Arc Core, Sanctum, Gamma, Vanguard, Night Claw,
  Trickster, Merc, Feral, Chaos, and Red Vault from a heist series. Colours follow
  the films, not the comics: deep reds, navy, brushed steel, olive skin, silver on black.
- Anime: Manga Ink (light), Sakura (light and night), Aura, Ronin, Tidebreaker, Hidden Leaf,
  Cursed Void, Shadow Rank, Grand Voyage (light), Outer Wall.
- No picture files in the effects, except renders of 3D props (phases 11 and 12; background pictures: phase 8). Drawn parts (hammer, spider, mask, sword, blossom) are SVG path data in
  `ART`, painted by the script in the theme's colours.
- No official names, copied artwork, images or film audio: this repository is public. Exception, by the
  owner's choice: renders of openly licensed 3D models, credited in `LICENSE` and About (phases 11 and 12). Every sound is
  synthesised in the script.
- No component knows a theme by name. A palette entry names an `Effect`; `effects.rs` turns it into
  CSS variables, and `effects.js` reads them. Plain themes get `none` and run nothing.
- Sounds are off until switched on. Motion is on, and follows the system's reduced motion setting.
- Bundled typefaces only. Navigation, layout and text sizes are separate work.

## Adding another
1. A palette entry in `palette.rs` with `Category::Special` and its `effect`.
2. For a new effect: a variant in `effects.rs`, then one entry each in `THEMES` and `SOUNDS` in
   `effects.js`. Tests fail when either is missing. `swap` (tab change) and `calm` are optional.

## Phase 1 - Palettes, effect variables, gallery entries
Status: committed
## Phase 2 - Effects and sounds
Status: committed
## Phase 3 - Motion and sound switches on the Themes screen
Status: committed

## Phase 4 - Richer hero and anime effects, drawn parts, four new themes
Status: committed

## Phase 5 - Film look for the heroes, new panther helmet, layered sounds
Status: committed
- Night Claw: a broad helmet with a heavy brow, silver lines, fang necklace and shoulders.
- Vanguard: red, steel, red, blue shield with a folded silver star, turned metal and scuffs.
- Stormforge gains a red cape; Gamma has olive skin and a rounded forearm.
- Each sound has three lengths: `enter` follows the opening scene, `tap`, and `swap` for tabs. All
  pass through one limiter and a small synthesised room.

## Phase 6 - Five anime themes
Status: committed
- Hidden Leaf (nine-tailed fox, ball of wind), Cursed Void (blue and red merge into a blast),
  Shadow Rank (soldiers rise, a message window), Grand Voyage (ship, stretching punch, wave),
  Outer Wall (giant over the wall, steel cables, crossed blades).

## Phase 7 - Livelier colours for every special theme
Status: committed
- The highlight card (`surface_alt`) carries a second character colour instead of a duller first one.
- Dark themes have light across plain cards (`--fx-card`) and a glow at the top (`--fx-wash`).
  Text keeps 4.5:1 with both on.

## Phase 8 - Background pictures and stricter contrast
Status: committed
- `assets/themes/<theme id>.webp` becomes that theme's background; cards, header and tab bar turn
  into tinted glass over it. Themes without one keep their layout.
- `cargo test` measures every picture: all text keeps 4.5:1 on the page, cards, raised parts and
  tinted labels.
- `--c-accent` (icons, rings, bars, thin lines) and `--c-outline` (edges of controls) reach 3:1 where
  a special theme's primary or border colour does not. Plain themes keep their colours.
- Alert and info colours of nine special themes are slightly lighter, for labels on a tint.

## Phase 9 - Four more heroes and a heist
Status: committed
- Trickster (horned helmet, doubles, daggers, a door of amber light), Merc (mask that winks and
  talks, crossed swords, bullet holes), Red Vault (vault door, masked robber, banknotes), Feral
  (cowl, blades that snap out, crossed slashes), Chaos (crown, red threads, hexagons).
- Their figures share `both`, `torso`, `veil` and `sheen`; a new figure should start from those.

## Phase 10 - Four figures redrawn from references
Status: committed
- Trickster (lyre-shaped horns, crested helmet, a face), Red Vault (painted mask with staring eyes
  and a tall moustache, deep hood), Feral (yellow dome, winged mask, beard), Chaos (woven crown with
  slim spikes, long parted hair).
- `half` draws one side of a part and mirrors it; `face` shades a face.

## Phase 11 - Vanguard's shield from a 3D model
Status: committed
- Two WebP renders in `assets/effects`: the disc from the front under even light, which spins, and 12
  angles of it turning for the opening scene. The light over the disc is drawn, so it stays put.
- The drawn shield remains until the pictures have loaded, or if they cannot.
- The model is CC BY 4.0. That covers the modeller's work, not the rights in the character's design.

## Phase 12 - 3D props for seven more themes
Status: committed
- Stormforge, Night Claw, Trickster, Feral, Red Vault, Merc and Chaos show renders of
  real models: a still, and for the main props a sheet of angles that turns it to the front.
- The app sends a theme's pictures only when that theme needs them (`art_script`), at most 320 KB each.
  The opening scene waits up to 800 ms for them.
- Without pictures the main figures are drawn as before; the extra props (axe, scepter, gold, book,
  cube) are left out. The Red Vault mask is our own model.
- Arc Core, Webline and Sanctum were tried with props too and went back to the drawn scenes: the owner
  prefers them.

## Phase 13 - Backgrounds, faces and the new Themes page
Status: committed
- All 23 themes have a background: original scenes, 900 x 1800, one per theme.
- Merged the Themes page with one row of categories. `Special` is its first tab and holds both light
  and dark themes. The motion and sound switches are on that page.
- The preview phone shows the theme's background, with cards as glass, before Apply.
- Special swatches show a face from `assets/themes/faces`, loaded only on that tab.
- A background is loaded only for the theme in force (both of them when matching the phone) and the
  one being previewed. All of them in the stylesheet made every start slower.
- Open: the hero and heist faces are close-ups of film stills and character art. The owner decides
  before this branch is published.
- Colours are to be settled by the owner after this phase.

## Phase 14 - Tiles, main card and the latest main
Status: committed
- Merged main: the Themes page as shipped, and the support screen.
- Link tiles, stat tiles and exam rows get the edge and light that cards have; on the darkest themes they
  could hardly be told from the page. Today's exam keeps its own outline, stats in sheets stay bare.
- On light special themes the main card's tint lies on the card colour, not on the page: red over
  Grand Voyage's cyan had turned grey. No palette value changed.
- The supporter's heart uses `--c-accent`, like other icons.

## Not checked yet
- On a real phone: frame rate, battery use, and how the sounds come across.
