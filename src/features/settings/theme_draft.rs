//! Appearance gallery logic with no UI: the draft a person edits while
//! browsing themes, how it turns into one saved `Appearance`, and how the
//! catalogue is grouped for the gallery. Nothing here touches disk.

use crate::ui::theme::{
    palette, Appearance, Category, Effect, Font, Scheme, ThemeEntry, ThemeMode,
};

/// Tab order on the Themes screen. `Special` holds themes of both schemes, the
/// next four dark ones and the last the light ones. Picking a theme settles
/// light or dark.
/// `Category::Legacy` is deliberately absent: Sage and Blue stay out of the
/// gallery.
const ORDER: [Category; 6] = [
    Category::Special,
    Category::Signature,
    Category::Bold,
    Category::Calm,
    Category::Neutral,
    Category::Light,
];

/// The tabs: every gallery theme once, under its category, in catalogue order.
/// Empty categories are left out.
pub fn tabs() -> Vec<(Category, Vec<&'static ThemeEntry>)> {
    ORDER
        .into_iter()
        .map(|category| (category, in_category(category)))
        .filter(|(_, entries)| !entries.is_empty())
        .collect()
}

fn in_category(category: Category) -> Vec<&'static ThemeEntry> {
    palette::CATALOG
        .iter()
        .filter(|e| e.category == category)
        .collect()
}

/// The tab a theme sits in; `Signature` for a legacy theme, which has none.
pub fn tab_of(id: &str) -> Category {
    palette::find(id)
        .map(|e| e.category)
        .filter(|c| ORDER.contains(c))
        .unwrap_or(Category::Signature)
}

/// What the Themes screen is editing: the theme being browsed, one theme for
/// each slot, whether to follow the phone, and the typeface. It starts as the
/// saved choice, so a slot that is never touched stays exactly as saved (a
/// legacy Sage slot included).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Draft {
    scheme: Scheme,
    light: &'static str,
    dark: &'static str,
    font: Font,
    /// Wants the phone to decide light or dark.
    follow: bool,
    /// What the phone shows now.
    system: Scheme,
}

const fn system_scheme(dark: bool) -> Scheme {
    if dark {
        Scheme::Dark
    } else {
        Scheme::Light
    }
}

impl Draft {
    /// The saved choice, browsing the theme in force.
    pub fn new(saved: &Appearance, system_dark: bool) -> Self {
        Self {
            scheme: saved.resolved(system_dark).scheme,
            light: saved.light,
            dark: saved.dark,
            font: saved.font,
            follow: saved.mode == ThemeMode::Auto,
            system: system_scheme(system_dark),
        }
    }

    /// The phone's setting, once it is known. Following it shows its theme.
    pub fn set_system(&mut self, dark: bool) {
        self.system = system_scheme(dark);
        if self.follow {
            self.scheme = self.system;
        }
    }

    /// Theme id being browsed.
    pub const fn browsed_id(&self) -> &'static str {
        match self.scheme {
            Scheme::Light => self.light,
            Scheme::Dark => self.dark,
        }
    }

    pub const fn light(&self) -> &'static str {
        self.light
    }

    pub const fn dark(&self) -> &'static str {
        self.dark
    }

    pub const fn font(&self) -> Font {
        self.font
    }

    pub fn set_font(&mut self, font: Font) {
        self.font = font;
    }

    /// Applying must show the theme being browsed. The phone can only stay in
    /// charge while it would show that one; otherwise the theme's own scheme
    /// is fixed. Browsing back restores following.
    pub fn mode(&self) -> ThemeMode {
        match self.scheme {
            scheme if self.follow && scheme == self.system => ThemeMode::Auto,
            Scheme::Light => ThemeMode::Light,
            Scheme::Dark => ThemeMode::Dark,
        }
    }

    /// Follow the phone (and browse what it shows), or stay on this theme.
    pub fn set_follow(&mut self, on: bool) {
        self.follow = on;
        if on {
            self.scheme = self.system;
        }
    }

    /// Chooses a gallery theme for its own scheme's slot and browses it.
    /// Unknown ids and legacy entries are refused (`false`) and change nothing.
    pub fn pick(&mut self, id: &str) -> bool {
        let Some(entry) = palette::find(id).filter(|e| e.category != Category::Legacy) else {
            return false;
        };
        match entry.scheme {
            Scheme::Light => self.light = entry.id,
            Scheme::Dark => self.dark = entry.id,
        }
        self.scheme = entry.scheme;
        true
    }

    /// Opens a tab on the theme already chosen there (in the draft, then as
    /// saved), else on its first. In a tab with both schemes, the one in force
    /// comes first, so looking around does not stop following the phone.
    pub fn open(&mut self, category: Category, saved: &Appearance) {
        let entries = in_category(category);
        let scheme = if self.follow {
            self.system
        } else {
            self.scheme
        };
        let light = [self.light, saved.light];
        let dark = [self.dark, saved.dark];
        let chosen = match scheme {
            Scheme::Light => [light, dark],
            Scheme::Dark => [dark, light],
        };
        let find = |id: &str| entries.iter().find(|e| e.id == id);
        let entry = chosen[0]
            .iter()
            .find_map(|id| find(id))
            .or_else(|| entries.iter().find(|e| e.scheme == scheme))
            .or_else(|| chosen[1].iter().find_map(|id| find(id)))
            .or_else(|| entries.first());
        if let Some(entry) = entry {
            self.pick(entry.id);
        }
    }

    /// The one `Appearance` Apply saves: motion and sound stay as saved, the
    /// rest comes from the draft.
    pub fn build(&self, saved: &Appearance) -> Appearance {
        Appearance {
            mode: self.mode(),
            light: self.light,
            dark: self.dark,
            font: self.font,
            ..*saved
        }
    }

    /// After Apply: a theme that stopped following the phone stays that way.
    pub fn applied(&mut self) {
        self.follow = self.mode() == ThemeMode::Auto;
    }

    /// False when Apply would save what is already saved.
    pub fn is_changed(&self, saved: &Appearance) -> bool {
        self.build(saved) != *saved
    }
}

/// The theme `delta` places from `id` in its own tab, stopping at either end.
/// `None` when `id` is in no tab or the move would not change it.
pub fn step(id: &str, delta: isize) -> Option<&'static str> {
    let row = in_category(tab_of(id));
    let at = row.iter().position(|e| e.id == id)?;
    let to = at.saturating_add_signed(delta).min(row.len() - 1);
    (to != at).then(|| row[to].id)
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
            font: Font::Auto,
            ..Appearance::default()
        }
    }

    #[test]
    fn untouched_draft_is_a_no_op() {
        for mode in ThemeMode::ALL {
            let saved = Appearance { mode, ..saved() };
            for system_dark in [false, true] {
                let mut draft = Draft::new(&saved, true);
                draft.set_system(system_dark);
                assert_eq!(draft.build(&saved), saved);
                assert_eq!(draft.browsed_id(), saved.resolved_id(system_dark));
            }
        }
    }

    #[test]
    fn a_pick_changes_only_the_slot_of_its_scheme() {
        let saved = saved();
        let mut draft = Draft::new(&saved, true);
        assert!(draft.pick("voltage-dark"));
        let built = draft.build(&saved);
        assert_eq!((built.light, built.dark), (saved.light, "voltage-dark"));
        assert_eq!(built.font, saved.font);
        assert!(draft.is_changed(&saved));
    }

    /// Whatever is browsed is what the app shows once applied.
    #[test]
    fn applying_always_shows_the_browsed_theme() {
        for mode in ThemeMode::ALL {
            for system_dark in [false, true] {
                for (_, entries) in tabs() {
                    for entry in entries {
                        let saved = Appearance { mode, ..saved() };
                        let mut draft = Draft::new(&saved, system_dark);
                        assert!(draft.pick(entry.id));
                        assert_eq!(draft.build(&saved).resolved_id(system_dark), entry.id);
                    }
                }
            }
        }
    }

    #[test]
    fn following_the_phone_survives_until_the_other_scheme_is_picked() {
        let saved = saved();
        let mut draft = Draft::new(&saved, true);
        draft.pick("voltage-dark");
        assert_eq!(draft.mode(), ThemeMode::Auto);
        draft.pick("delft-light");
        assert_eq!(draft.mode(), ThemeMode::Light);
        // Back on a theme the phone would show: following again.
        draft.pick("midas-dark");
        assert_eq!(draft.mode(), ThemeMode::Auto);
        assert_eq!(draft.build(&saved).light, "delft-light");
    }

    #[test]
    fn the_switch_turns_following_on_and_off() {
        let saved = saved();
        let mut draft = Draft::new(&saved, true);
        draft.set_follow(false);
        assert_eq!(draft.mode(), ThemeMode::Dark);
        draft.pick("delft-light");
        draft.set_follow(true);
        assert_eq!(draft.mode(), ThemeMode::Auto);
        assert_eq!(
            draft.browsed_id(),
            "midas-dark",
            "shows what the phone does"
        );
        assert_eq!(draft.build(&saved).light, "delft-light");
    }

    #[test]
    fn a_tab_opens_on_the_chosen_theme_or_its_first() {
        let saved = saved();
        let mut draft = Draft::new(&saved, true);
        draft.open(Category::Bold, &saved);
        assert_eq!(draft.browsed_id(), "voltage-dark");
        draft.open(Category::Light, &saved);
        assert_eq!(draft.browsed_id(), "swiss-light");
        // Looking around and coming back changes nothing.
        draft.open(Category::Signature, &saved);
        assert_eq!(draft.browsed_id(), "midas-dark");
        assert!(!draft.is_changed(&saved));
    }

    #[test]
    fn the_special_tab_opens_on_the_scheme_in_force() {
        let both = Appearance {
            light: "sakura-light",
            dark: "webline-dark",
            ..saved()
        };
        for (system_dark, id) in [(true, "webline-dark"), (false, "sakura-light")] {
            let mut draft = Draft::new(&both, system_dark);
            draft.open(Category::Bold, &both);
            draft.open(Category::Special, &both);
            assert_eq!(draft.browsed_id(), id);
            assert_eq!(draft.mode(), ThemeMode::Auto);
        }
        // Nothing chosen there yet: a light phone starts on a light one.
        let mut draft = Draft::new(&saved(), false);
        draft.open(Category::Special, &saved());
        assert_eq!(draft.mode(), ThemeMode::Auto);
        assert_eq!(draft.browsed_id(), "grand-voyage-light");
    }

    #[test]
    fn following_does_not_return_by_itself_after_apply() {
        let saved = saved();
        let mut draft = Draft::new(&saved, true);
        draft.pick("delft-light");
        draft.applied();
        draft.pick("voltage-dark");
        assert_eq!(draft.mode(), ThemeMode::Dark);
    }

    #[test]
    fn font_changes_only_when_chosen() {
        let saved = saved();
        let mut draft = Draft::new(&saved, true);
        draft.pick("voltage-dark");
        assert_eq!(draft.build(&saved).font, Font::Auto);
        draft.set_font(Font::Geist);
        assert_eq!(draft.build(&saved).font, Font::Geist);
    }

    #[test]
    fn legacy_slots_survive_when_not_touched() {
        let sage = Appearance {
            light: "sage-light",
            dark: "sage-dark",
            ..saved()
        };
        let mut draft = Draft::new(&sage, true);
        assert!(!draft.is_changed(&sage));
        assert_eq!(tab_of(draft.browsed_id()), Category::Signature);
        assert_eq!(step(draft.browsed_id(), 1), None);
        draft.pick("midas-dark");
        let built = draft.build(&sage);
        assert_eq!((built.light, built.dark), ("sage-light", "midas-dark"));
    }

    #[test]
    fn unknown_and_legacy_ids_are_refused() {
        let saved = saved();
        let mut draft = Draft::new(&saved, true);
        for id in ["nope", "", "sage-dark", "blue-light"] {
            assert!(!draft.pick(id), "{id}");
        }
        assert!(!draft.is_changed(&saved));
    }

    #[test]
    fn every_gallery_theme_sits_in_exactly_one_tab() {
        let tabs = tabs();
        let names: Vec<_> = tabs.iter().map(|(c, _)| c.label()).collect();
        assert_eq!(
            names,
            ["Special", "Signature", "Bold", "Calm", "Neutral", "Light"]
        );
        let mut listed: Vec<&str> = tabs
            .iter()
            .flat_map(|(_, entries)| entries.iter().map(|e| e.id))
            .collect();
        let mut expected: Vec<&str> = palette::CATALOG.iter().map(|e| e.id).collect();
        listed.sort_unstable();
        expected.sort_unstable();
        assert_eq!(listed, expected);
        for (category, entries) in tabs {
            assert!(entries.iter().all(|e| tab_of(e.id) == category));
            if category == Category::Special {
                continue; // both schemes
            }
            let light = category == Category::Light;
            assert!(entries.iter().all(|e| (e.scheme == Scheme::Light) == light));
        }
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
    fn step_moves_within_a_tab_and_stops_at_the_ends() {
        assert_eq!(step("carbon-coral-dark", 1), Some("midas-dark"));
        assert_eq!(step("midas-dark", -1), Some("carbon-coral-dark"));
        assert_eq!(step("carbon-coral-dark", -1), None);
        assert_eq!(step("afterparty-dark", 1), None);
        assert_eq!(step("cortado-light", 1), None);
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

    #[test]
    fn a_new_theme_keeps_the_motion_and_sound_choice() {
        let saved = Appearance {
            motion: false,
            sound: true,
            ..Appearance::default()
        };
        let mut draft = Draft::new(&saved, true);
        assert!(draft.pick("aura-dark"));
        let built = draft.build(&saved);
        assert_eq!((built.motion, built.sound), (false, true));
    }
}
