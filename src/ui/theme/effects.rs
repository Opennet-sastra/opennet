//! Motion and sound of the special themes.
//!
//! A theme names its [`Effect`]; `css::theme_css` turns that into the CSS
//! variables below and `effects.js` reads `--fx` from the app root. No
//! component asks which theme is on, and for every other theme the variables
//! are `none`, so nothing is drawn, played or restyled.

use base64::{engine::general_purpose::STANDARD, Engine as _};

use super::palette::{Scheme, FX_INKS};

/// What a theme does besides its colours. The value of `--fx`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Effect {
    #[default]
    None,
    /// A strand shoots to the tap and opens into a web.
    Web,
    /// Lightning strikes the tap.
    Storm,
    /// A glowing dial pulses out.
    Reactor,
    /// A turning circle of light throws sparks.
    Spell,
    /// The ground cracks and throws up rubble.
    Smash,
    /// A thrown shield rings off the tap.
    Shield,
    /// Three claw marks and a wave of hexagons.
    Claw,
    /// A ribbon of water curls round.
    Tide,
    /// Speed lines and an impact burst.
    Ink,
    /// Petals scatter and fall.
    Petals,
    /// Energy flares upwards.
    Aura,
    /// A blade cuts across.
    Blade,
    /// A ball of spinning wind bursts into leaves.
    Leaf,
    /// Black lightning cracks out of the tap.
    Curse,
    /// A soldier of shadow rises from the floor.
    Shadow,
    /// A stretching punch lands and coins fly.
    Voyage,
    /// Two steel cables bite, then twin blades cross.
    Wall,
    /// Daggers snap in from a ring and a double breaks up.
    Trick,
    /// Three holes are shot through the glass.
    Merc,
    /// A dial clicks and banknotes fly.
    Heist,
    /// Three blades cross twice.
    Feral,
    /// Red threads and hexagons spread out.
    Chaos,
}

impl Effect {
    pub const fn attr(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Web => "web",
            Self::Storm => "storm",
            Self::Reactor => "reactor",
            Self::Spell => "spell",
            Self::Smash => "smash",
            Self::Shield => "shield",
            Self::Claw => "claw",
            Self::Tide => "tide",
            Self::Ink => "ink",
            Self::Petals => "petals",
            Self::Aura => "aura",
            Self::Blade => "blade",
            Self::Leaf => "leaf",
            Self::Curse => "curse",
            Self::Shadow => "shadow",
            Self::Voyage => "voyage",
            Self::Wall => "wall",
            Self::Trick => "trick",
            Self::Merc => "merc",
            Self::Heist => "heist",
            Self::Feral => "feral",
            Self::Chaos => "chaos",
        }
    }

    /// Declarations for a theme rule. Every scope sets all of them, so a
    /// preview never inherits the glow of the app's own theme.
    ///
    /// `--c-accent` draws icons, rings and thin lines, `--c-outline` the edge of
    /// controls. A special theme's primary may be too deep for either (3:1), so
    /// it uses its emphasis and quiet text colours there.
    ///
    /// Light schemes get no light across cards or page: it reads as a stain.
    pub fn vars(self, scheme: Scheme) -> String {
        let (glow, edge, line, sweep, card, wash) = match self {
            Self::None => ("none", "none", "none", "none", "none", "none"),
            _ => (
                "0 0 18px var(--c-primary-tint),0 0 6px var(--c-primary-tint)",
                "inset 0 0 0 1px var(--c-primary-tint)",
                "linear-gradient(90deg,transparent,var(--c-primary) 45%,var(--c-emphasis) 55%,transparent)",
                "ui-fx-sweep 1400ms var(--ease-out) backwards",
                "linear-gradient(150deg,var(--c-primary-tint),transparent 58%)",
                "radial-gradient(120% 340px at 85% 0,var(--c-primary-tint),transparent)",
            ),
        };
        let (card, wash) = match scheme {
            Scheme::Light => ("none", "none"),
            Scheme::Dark => (card, wash),
        };
        // The main card is a tint of the primary. Over a light page of another
        // hue that turns grey, so there it lies on the card colour instead.
        let main = match (self, scheme) {
            (Self::None, _) | (_, Scheme::Dark) => "var(--c-primary-tint)",
            _ => "linear-gradient(var(--c-primary-tint),var(--c-primary-tint)),var(--fx-surface)",
        };
        let (accent, outline) = match self {
            Self::None => ("primary", "border"),
            _ => ("emphasis", "text-muted"),
        };
        format!(
            "--c-accent:var(--c-{accent});--c-outline:var(--c-{outline});--fx:{};--fx-glow:{glow};--fx-edge:{edge};--fx-line:{line};--fx-sweep:{sweep};--fx-card:{card};--fx-wash:{wash};--fx-main:{main};",
            self.attr()
        )
    }
}

const FX_JS: &str = include_str!("effects.js");

/// A picture by the name `effects.js` uses, from `assets/effects/`.
macro_rules! art {
    ($name:literal, $file:literal) => {
        (
            $name,
            include_bytes!(concat!("../../../assets/effects/", $file, ".webp")),
        )
    };
}

type Art = &'static [(&'static str, &'static [u8])];

/// Pictures of 3D models that a theme's effect draws; the makers are named in
/// LICENSE. A name ending in `Turn` is a sheet of angles, in rows of 4.
const ART_FILES: &[(Effect, Art)] = &[
    (
        Effect::Shield,
        &[
            art!("shield", "vanguard-shield"),
            art!("shieldTurn", "vanguard-turn"),
        ],
    ),
    (
        Effect::Storm,
        &[
            art!("hammer", "storm-hammer"),
            art!("hammerTurn", "storm-hammer-turn"),
            art!("axe", "storm-axe"),
        ],
    ),
    (
        Effect::Claw,
        &[
            art!("panther", "claw-helmet"),
            art!("pantherTurn", "claw-helmet-turn"),
            art!("fangs", "claw-necklace"),
        ],
    ),
    (
        Effect::Trick,
        &[
            art!("helm", "trick-helmet"),
            art!("helmTurn", "trick-helmet-turn"),
            art!("scepter", "trick-scepter"),
            art!("dagger", "trick-dagger"),
            art!("cube", "trick-cube"),
        ],
    ),
    (
        Effect::Feral,
        &[
            art!("cowl", "feral-cowl"),
            art!("cowlTurn", "feral-cowl-turn"),
        ],
    ),
    (
        Effect::Heist,
        &[
            art!("door", "heist-door"),
            art!("gold", "heist-gold"),
            art!("robber", "heist-mask"),
            art!("robberTurn", "heist-mask-turn"),
        ],
    ),
    (Effect::Merc, &[art!("katana", "merc-katana")]),
    (
        Effect::Chaos,
        &[
            art!("book", "chaos-book"),
            art!("bookTurn", "chaos-book-turn"),
        ],
    ),
];

/// Draws the effects and makes the sounds. Runs once per webview, and stays
/// open: it sends the name of an effect when it needs that effect's pictures
/// (see [`art_script`]).
pub(crate) fn script() -> String {
    let inks: String = FX_INKS
        .iter()
        .map(|(name, hex)| format!("{name}:'{hex}',"))
        .collect();
    let with_art: String = ART_FILES
        .iter()
        .map(|(effect, _)| format!("'{}',", effect.attr()))
        .collect();
    format!("window.__uiFxInk={{{inks}}};window.__uiFxArtOf=[{with_art}];window.__uiFxAsk=function(n){{dioxus.send(n);}};\n{FX_JS}\nawait new Promise(function(){{}});")
}

/// Hands `effects.js` the pictures of one effect. They are over a megabyte in
/// all, so they are not part of [`script`]. `None` if the effect has none.
pub(crate) fn art_script(effect: &str) -> Option<String> {
    let (_, files) = ART_FILES.iter().find(|(e, _)| e.attr() == effect)?;
    let art: String = files
        .iter()
        .map(|(name, bytes)| {
            format!(
                "{name}:'data:image/webp;base64,{}',",
                STANDARD.encode(bytes)
            )
        })
        .collect();
    Some(format!("window.__uiFxArt('{effect}',{{{art}}});"))
}

pub(crate) const CSS: &str = "\
.ui-fx{position:fixed;inset:0;width:100%;height:100%;z-index:200;pointer-events:none}\
.ui-card:not(.ui-card--elevated):not(.ui-card--outlined),.ui-link,.ui-stat,.ex-hero,.ex-day .ex-item{box-shadow:var(--fx-edge)}\
.ui-sheet__body .ui-stat{box-shadow:none}\
.ui-card--main{background:var(--fx-main)}\
.ui-screen.ui-screen{background-image:var(--fx-wash)}\
.ui-screen .ui-screen__header,.ui-screen__header .ui-topbar{background:transparent}\
.ui-card.ui-card--plain,.ui-link,.ui-stat,.ex-day .ex-item{background-image:var(--fx-card)}\
.ui-screen__header::after{content:'';position:absolute;left:0;right:0;bottom:0;height:1px;pointer-events:none;background:var(--fx-line);animation:var(--fx-sweep)}\
@keyframes ui-fx-sweep{from{transform:scaleX(0);opacity:0}}";

#[cfg(test)]
mod tests {
    use super::super::css::theme_css;
    use super::super::palette::{self, Category};
    use super::*;

    #[test]
    fn exactly_the_special_themes_have_an_effect() {
        for entry in palette::all() {
            assert_eq!(
                entry.effect != Effect::None,
                entry.category == Category::Special,
                "{}",
                entry.id
            );
        }
    }

    #[test]
    fn the_script_knows_every_effect_and_has_a_sound_for_it() {
        for entry in palette::all().filter(|e| e.effect != Effect::None) {
            let key = format!("    {}: ", entry.effect.attr());
            let found = FX_JS.matches(&key).count();
            assert_eq!(found, 2, "{} needs a THEMES and a SOUNDS entry", entry.id);
        }
    }

    #[test]
    fn plain_themes_switch_every_effect_off() {
        assert_eq!(
            Effect::None.vars(Scheme::Dark),
            "--c-accent:var(--c-primary);--c-outline:var(--c-border);--fx:none;--fx-glow:none;--fx-edge:none;--fx-line:none;--fx-sweep:none;--fx-card:none;--fx-wash:none;--fx-main:var(--c-primary-tint);"
        );
        let css = theme_css();
        let scopes = palette::all().count();
        assert!(
            css.matches("--fx:").count() > scopes * 2,
            "each scope sets it"
        );
    }

    #[test]
    fn colours_come_from_the_theme() {
        assert!(!CSS.contains('#') && !CSS.contains("rgb"));
        let hex = |s: &str| s.chars().take(3).all(|c| c.is_ascii_hexdigit());
        assert!(!FX_JS.split("'#").skip(1).any(hex), "use FX_INKS");
    }

    #[test]
    fn pictures_are_small_webp_files_the_script_draws() {
        for (effect, files) in ART_FILES {
            let total: usize = files.iter().map(|(_, bytes)| bytes.len()).sum();
            assert!(total <= 320 * 1024, "{effect:?} is over 320 KB");
            for (name, bytes) in *files {
                assert_eq!(&bytes[8..12], b"WEBP", "{name}");
                let used = format!("('{}'", name.trim_end_matches("Turn"));
                assert!(FX_JS.contains(&used), "{name}");
            }
        }
    }

    #[test]
    fn pictures_are_sent_only_when_asked_for() {
        assert!(!script().contains("base64,"));
        for (effect, files) in ART_FILES {
            let js = art_script(effect.attr()).unwrap();
            assert_eq!(js.matches("base64,").count(), files.len());
        }
        assert_eq!(art_script("tide"), None);
    }

    #[test]
    fn the_script_uses_exactly_the_listed_inks() {
        let mut used: Vec<&str> = FX_JS
            .split("INK.")
            .skip(1)
            .filter_map(|s| s.split(|c: char| !c.is_ascii_alphanumeric()).next())
            .collect();
        used.sort_unstable();
        used.dedup();
        let mut listed: Vec<&str> = FX_INKS.iter().map(|(name, _)| *name).collect();
        listed.sort_unstable();
        assert_eq!(used, listed);
    }
}
