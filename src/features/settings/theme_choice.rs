//! Theme choice logic with no UI: how the catalogue is grouped into tabs, and
//! the `Appearance` each tap on the Themes screen saves. Nothing here touches
//! disk.

use crate::ui::theme::palette::{DEFAULT_DARK, DEFAULT_LIGHT};
use crate::ui::theme::{palette, Appearance, Category, Effect, Scheme, ThemeEntry, ThemeMode};

/// A tab of the Themes screen. `Special` holds themes of both schemes, the
/// other two the plain ones. `Category::Legacy` is in none: Sage and Blue stay
/// out of the gallery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeTab {
    Special,
    Dark,
    Light,
}

impl ThemeTab {
    pub const ALL: [Self; 3] = [Self::Special, Self::Dark, Self::Light];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Special => "Special",
            Self::Dark => "Dark",
            Self::Light => "Light",
        }
    }

    /// The tab a theme sits in (a legacy theme: the one for its scheme).
    pub fn of(id: &str) -> Self {
        match palette::find(id) {
            Some(e) if e.category == Category::Special => Self::Special,
            Some(e) if e.scheme == Scheme::Light => Self::Light,
            _ => Self::Dark,
        }
    }

    /// Its themes, in catalogue order.
    pub fn themes(self) -> Vec<&'static ThemeEntry> {
        palette::CATALOG
            .iter()
            .filter(|e| Self::of(e.id) == self)
            .collect()
    }
}

/// The themes the first-run pop-up offers next to the default: a few looks far
/// apart from each other.
pub const FIRST_PICKS: [&str; 5] = [
    "ronin-dark",
    "stormforge-dark",
    "hidden-leaf-dark",
    "cursed-void-dark",
    "sakura-light",
];

const fn mode_of(scheme: Scheme) -> ThemeMode {
    match scheme {
        Scheme::Light => ThemeMode::Light,
        Scheme::Dark => ThemeMode::Dark,
    }
}

/// `saved` with a gallery theme in force. It takes its scheme's slot. The phone
/// stays in charge only if it was and would show this theme now; otherwise the
/// app stays on it. Unknown and legacy ids are refused.
pub fn with_theme(saved: &Appearance, id: &str, system_dark: bool) -> Option<Appearance> {
    let next = with_fixed_theme(saved, id)?;
    let follows = Appearance {
        mode: ThemeMode::Auto,
        ..next
    };
    let keeps = saved.mode == ThemeMode::Auto && follows.resolved_id(system_dark) == id;
    Some(if keeps { follows } else { next })
}

/// `saved` with a gallery theme in force whatever the phone does.
pub fn with_fixed_theme(saved: &Appearance, id: &str) -> Option<Appearance> {
    let entry = palette::find(id).filter(|e| e.category != Category::Legacy)?;
    let mut next = Appearance {
        mode: mode_of(entry.scheme),
        ..*saved
    };
    match entry.scheme {
        Scheme::Light => next.light = entry.id,
        Scheme::Dark => next.dark = entry.id,
    }
    Some(next)
}

/// `saved` with the look of a fresh install: the default theme, light or dark
/// as the phone is.
pub fn with_default(saved: &Appearance) -> Appearance {
    Appearance {
        mode: ThemeMode::Auto,
        light: DEFAULT_LIGHT,
        dark: DEFAULT_DARK,
        ..*saved
    }
}

/// `saved` following the phone, or staying on the theme it shows now.
pub fn with_follow(saved: &Appearance, on: bool, system_dark: bool) -> Appearance {
    let mode = if on {
        ThemeMode::Auto
    } else {
        mode_of(saved.resolved(system_dark).scheme)
    };
    Appearance { mode, ..*saved }
}

/// "Swiss in light, Midas in dark": what following the phone would show.
pub fn follow_line(light: &str, dark: &str) -> String {
    format!(
        "{} in light, {} in dark",
        palette::resolve(light, Scheme::Light).name,
        palette::resolve(dark, Scheme::Dark).name
    )
}

/// Theme swatches the Appearance section shows for `appearance`: the theme in
/// force for a fixed mode, both slots (light then dark) in Auto, as the
/// system decides which applies.
pub fn shown_themes(appearance: &Appearance) -> Vec<&'static ThemeEntry> {
    let light = palette::resolve(appearance.light, Scheme::Light);
    let dark = palette::resolve(appearance.dark, Scheme::Dark);
    match appearance.mode {
        ThemeMode::Light => vec![light],
        ThemeMode::Dark => vec![dark],
        ThemeMode::Auto => vec![light, dark],
    }
}

/// "Midas", or in Auto with two different names "Rosé Dawn (light) · Midas (dark)".
pub fn theme_summary(appearance: &Appearance) -> String {
    match shown_themes(appearance).as_slice() {
        [light, dark] if light.name != dark.name => {
            format!("{} (light) · {} (dark)", light.name, dark.name)
        }
        [first, ..] => first.name.to_owned(),
        [] => String::new(),
    }
}

/// Whether a theme in force has motion and sound to switch off.
pub fn has_effects(appearance: &Appearance) -> bool {
    shown_themes(appearance)
        .iter()
        .any(|e| e.effect != Effect::None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saved() -> Appearance {
        Appearance {
            mode: ThemeMode::Auto,
            light: "swiss-light",
            dark: "midas-dark",
            ..Appearance::default()
        }
    }

    /// Whatever is tapped is what the app shows.
    #[test]
    fn a_tapped_theme_is_always_in_force() {
        for mode in ThemeMode::ALL {
            for system_dark in [false, true] {
                for entry in palette::CATALOG {
                    let saved = Appearance { mode, ..saved() };
                    let next = with_theme(&saved, entry.id, system_dark).unwrap();
                    assert_eq!(next.resolved_id(system_dark), entry.id);
                    let fixed = with_fixed_theme(&saved, entry.id).unwrap();
                    for later in [false, true] {
                        assert_eq!(fixed.resolved_id(later), entry.id);
                    }
                }
            }
        }
    }

    #[test]
    fn a_tap_changes_only_the_slot_of_its_scheme() {
        let saved = Appearance {
            motion: false,
            sound: true,
            ..saved()
        };
        let next = with_theme(&saved, "voltage-dark", true).unwrap();
        assert_eq!(
            next,
            Appearance {
                dark: "voltage-dark",
                ..saved
            }
        );
    }

    #[test]
    fn following_the_phone_ends_when_it_would_show_another_theme() {
        let dark = with_theme(&saved(), "voltage-dark", true).unwrap();
        assert_eq!(dark.mode, ThemeMode::Auto);
        let light = with_theme(&dark, "delft-light", true).unwrap();
        assert_eq!(light.mode, ThemeMode::Light);
        assert_eq!(light.dark, "voltage-dark", "the other slot is kept");
        // It does not come back by itself.
        let back = with_theme(&light, "voltage-dark", true).unwrap();
        assert_eq!(back.mode, ThemeMode::Dark);
    }

    #[test]
    fn the_switch_turns_following_on_and_off() {
        let off = with_follow(&saved(), false, true);
        assert_eq!(off.mode, ThemeMode::Dark);
        assert_eq!(with_follow(&saved(), false, false).mode, ThemeMode::Light);
        assert_eq!(with_follow(&off, true, true), saved());
    }

    #[test]
    fn legacy_slots_survive_when_not_touched() {
        let sage = Appearance {
            light: "sage-light",
            dark: "sage-dark",
            ..saved()
        };
        assert_eq!(ThemeTab::of(sage.dark), ThemeTab::Dark);
        let next = with_theme(&sage, "midas-dark", true).unwrap();
        assert_eq!((next.light, next.dark), ("sage-light", "midas-dark"));
    }

    #[test]
    fn unknown_and_legacy_ids_are_refused() {
        for id in ["nope", "", "sage-dark", "blue-light"] {
            assert_eq!(with_theme(&saved(), id, true), None, "{id}");
        }
    }

    #[test]
    fn every_theme_sits_in_exactly_one_tab() {
        let tabs = ThemeTab::ALL.map(ThemeTab::themes);
        assert_eq!(
            tabs.iter().map(Vec::len).sum::<usize>(),
            palette::CATALOG.len()
        );
        let [special, dark, light] = tabs;
        assert!(special.iter().all(|e| e.effect != Effect::None));
        assert!(dark.iter().all(|e| e.scheme == Scheme::Dark));
        assert!(light.iter().all(|e| e.scheme == Scheme::Light));
        assert!(![special, dark, light].iter().any(Vec::is_empty));
    }

    #[test]
    fn first_picks_are_special_themes() {
        for id in FIRST_PICKS {
            assert_eq!(ThemeTab::of(id), ThemeTab::Special, "{id}");
        }
    }

    #[test]
    fn the_default_undoes_a_pick() {
        let fresh = Appearance::default();
        let picked = with_fixed_theme(&fresh, "sakura-light").unwrap();
        assert_eq!(with_default(&picked), fresh);
    }

    #[test]
    fn summary_names_the_theme_in_force() {
        let mut a = saved();
        assert_eq!(theme_summary(&a), "Swiss (light) · Midas (dark)");
        assert_eq!(shown_themes(&a).len(), 2);
        a.mode = ThemeMode::Dark;
        assert_eq!(theme_summary(&a), "Midas");
        a.mode = ThemeMode::Light;
        assert_eq!(theme_summary(&a), "Swiss");
        let coral = Appearance::default();
        assert_eq!(theme_summary(&coral), "Carbon Coral");
        let sage = Appearance {
            light: "sage-light",
            dark: "sage-dark",
            ..coral
        };
        assert_eq!(theme_summary(&sage), "Sage");
    }

    #[test]
    fn follow_line_names_both_themes() {
        assert_eq!(
            follow_line("swiss-light", "midas-dark"),
            "Swiss in light, Midas in dark"
        );
    }

    #[test]
    fn every_gallery_theme_has_a_short_mood() {
        for e in palette::CATALOG {
            let words = e.mood.split_whitespace().count();
            assert!((3..=6).contains(&words), "{}: {:?}", e.id, e.mood);
        }
    }

    #[test]
    fn effect_switches_show_only_for_a_special_theme_in_force() {
        let mut a = Appearance::default();
        assert!(!has_effects(&a));
        a.mode = ThemeMode::Auto;
        a.dark = "webline-dark";
        assert!(has_effects(&a), "Auto can show it");
        a.mode = ThemeMode::Light;
        assert!(!has_effects(&a), "the light slot is plain");
    }
}
