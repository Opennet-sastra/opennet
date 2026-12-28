//! Background pictures of themes.
//!
//! `build.rs` embeds every `assets/themes/<theme id>.webp`. A theme with a
//! picture shows it behind the whole app, and the shell's cards turn into
//! tinted glass so it shows through; a theme without one looks as before.
//! See `assets/themes/README.md`.

use base64::{engine::general_purpose::STANDARD, Engine as _};

use super::css::tint_of;
use super::palette::ThemeEntry;

// `PICTURES`, `FACES` and `THUMBS`: `&[(&str, &[u8])]`, theme id and WebP bytes.
include!(concat!(env!("OUT_DIR"), "/theme_pictures.rs"));

/// How much of the page colour lies over the picture.
const SHADE: f32 = 0.35;
/// How solid cards are over it.
const GLASS: f32 = 0.84;

pub(crate) fn has_picture(id: &str) -> bool {
    PICTURES.iter().any(|(name, _)| *name == id)
}

fn image_source(pictures: &[(&str, &[u8])], id: &str) -> Option<String> {
    let (_, bytes) = pictures.iter().find(|(name, _)| *name == id)?;
    Some(format!("data:image/webp;base64,{}", STANDARD.encode(bytes)))
}

/// The theme's small square picture as an `img` source, for its tile.
pub fn theme_face(id: &str) -> Option<String> {
    image_source(FACES, id)
}

/// The theme's background picture at tile size, as an `img` source.
pub fn theme_thumb(id: &str) -> Option<String> {
    image_source(THUMBS, id)
}

/// Declarations for a theme rule. Every scope sets all of them, so a preview
/// never inherits the glass of the app's own theme.
pub(crate) fn vars(entry: &ThemeEntry, picture: bool) -> String {
    let p = entry.palette();
    let glass = |hex, alpha| tint_of(hex, alpha).unwrap_or_else(|| hex.to_string());
    if !picture {
        return "--fx-picture:none;--fx-shade:none;--fx-page:var(--c-bg);\
--fx-surface:var(--c-surface);--fx-surface-alt:var(--c-surface-alt);\
--fx-muted:var(--c-text-muted);--fx-solid:var(--c-surface);--fx-solid-alt:var(--c-surface-alt);"
            .to_string();
    }
    let shade = glass(p.bg, SHADE);
    // Quiet text gets one step brighter: it may sit straight on the picture.
    format!(
        "--fx-picture:var(--pic-{});--fx-shade:linear-gradient({shade},{shade});--fx-page:transparent;\
--fx-surface:{};--fx-surface-alt:{};--fx-muted:var(--c-text-secondary);\
--fx-solid:var(--c-surface);--fx-solid-alt:var(--c-surface-alt);",
        entry.id,
        glass(p.surface, GLASS),
        glass(p.surface_alt, GLASS),
    )
}

/// The rule holding a theme's picture; theme rules refer to it by name. The
/// provider adds it for the theme in force: all of them in the stylesheet would
/// slow down every start.
pub(crate) fn picture_css(id: &str) -> Option<String> {
    let (_, bytes) = PICTURES.iter().find(|(name, _)| *name == id)?;
    Some(format!(
        ":root{{--pic-{id}:url(data:image/webp;base64,{})}}",
        STANDARD.encode(bytes)
    ))
}

/// Whatever floats over other content (sheets, toasts, the campus map's panels,
/// cells that stick while others scroll under them) stays solid.
pub(crate) const CSS: &str = "\
.ui-theme::before{content:'';position:absolute;inset:0;z-index:-1;pointer-events:none;background:var(--fx-shade),var(--fx-picture) center/cover no-repeat}\
.ui-shell{--c-surface:var(--fx-surface);--c-surface-alt:var(--fx-surface-alt);--c-text-muted:var(--fx-muted)}\
.ui-screen{background-color:var(--fx-page)}\
.ui-sheet,.ui-toast,.ui-pull__indicator,.cm-card,.ui-dhead--sticky,.ui-tbl--sticky-first .ui-tbl__cell:first-child,.ui-tbl--sticky-first .ui-tbl__h:first-child,.ui-tbl__hrow--sticky .ui-tbl__h\
{--c-surface:var(--fx-solid);--c-surface-alt:var(--fx-solid-alt)}";

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::super::css::{theme_css, TINT_DARK, TINT_LIGHT};
    use super::super::palette::{self, Category, Scheme};
    use super::*;

    type Rgb = [f32; 3];

    fn rgb(hex: &str) -> Rgb {
        [1, 3, 5].map(|i| f32::from(u8::from_str_radix(&hex[i..i + 2], 16).unwrap()))
    }

    fn over(top: Rgb, below: Rgb, alpha: f32) -> Rgb {
        std::array::from_fn(|i| top[i] * alpha + below[i] * (1.0 - alpha))
    }

    fn luminance(colour: Rgb) -> f32 {
        let [r, g, b] = colour.map(|c| {
            let v = c / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    /// Lowest contrast of any text colour where the picture has this colour: on
    /// the page, on cards, on raised parts inside them and on a tone's own tint,
    /// each with and without the theme's light.
    fn worst_contrast(entry: &ThemeEntry, picture: Rgb) -> f32 {
        let p = entry.palette();
        let tint = match entry.scheme {
            Scheme::Dark => TINT_DARK,
            Scheme::Light => TINT_LIGHT,
        };
        let lit = |c| match entry.scheme {
            Scheme::Dark => over(rgb(p.primary), c, tint),
            Scheme::Light => c,
        };
        let page = over(rgb(p.bg), picture, SHADE);
        let washed = lit(page);
        let card = over(rgb(p.surface), washed, GLASS);
        let raised = |below| over(rgb(p.surface_alt), below, GLASS);
        let mut pairs = Vec::new();
        for behind in [
            page,
            washed,
            card,
            lit(card),
            raised(washed),
            raised(lit(card)),
        ] {
            for text in [
                p.text,
                p.text_secondary,
                p.emphasis,
                p.success,
                p.warning,
                p.danger,
                p.info,
            ] {
                pairs.push((text, behind));
            }
        }
        for below in [card, lit(card)] {
            pairs.push((p.emphasis, over(rgb(p.primary), below, tint)));
            for tone in [p.success, p.warning, p.danger, p.info] {
                pairs.push((tone, over(rgb(tone), below, tint)));
            }
        }
        pairs
            .into_iter()
            .map(|(text, behind)| {
                let (a, b) = (luminance(rgb(text)), luminance(behind));
                (a.max(b) + 0.05) / (a.min(b) + 0.05)
            })
            .fold(f32::MAX, f32::min)
    }

    #[test]
    fn every_special_theme_has_room_for_a_picture() {
        for entry in palette::all().filter(|e| e.category == Category::Special) {
            let grey = match entry.scheme {
                Scheme::Dark => 80.0,
                Scheme::Light => 200.0,
            };
            let ratio = worst_contrast(entry, [grey; 3]);
            assert!(ratio >= 4.5, "{}: {ratio:.2}:1", entry.id);
        }
    }

    #[test]
    fn a_picture_that_is_too_bright_is_noticed() {
        let entry = palette::find("vanguard-dark").unwrap();
        assert!(worst_contrast(entry, [255.0; 3]) < 4.5);
        assert!(worst_contrast(entry, rgb(entry.palette().bg)) >= 4.5);
    }

    /// Judged on 4 x 4 pixel blocks, about the width of a letter's stroke.
    #[test]
    fn text_is_readable_everywhere_on_every_picture() {
        for (id, bytes) in PICTURES {
            let entry = palette::find(id).unwrap();
            let mut decoder = image_webp::WebPDecoder::new(Cursor::new(*bytes)).unwrap();
            let (width, height) = decoder.dimensions();
            let (width, height) = (width as usize, height as usize);
            let step = if decoder.has_alpha() { 4 } else { 3 };
            let mut pixels = vec![0; decoder.output_buffer_size().unwrap()];
            decoder.read_image(&mut pixels).unwrap();
            for top in (0..height - 3).step_by(4) {
                for left in (0..width - 3).step_by(4) {
                    let mut mean = [0.0; 3];
                    for n in 0..16 {
                        let at = ((top + n / 4) * width + left + n % 4) * step;
                        for (sum, value) in mean.iter_mut().zip(&pixels[at..at + 3]) {
                            *sum += f32::from(*value) / 16.0;
                        }
                    }
                    let ratio = worst_contrast(entry, mean);
                    assert!(
                        ratio >= 4.5,
                        "{id}: text drops to {ratio:.2}:1 at {left},{top}; tone the picture down there"
                    );
                }
            }
        }
    }

    #[test]
    fn every_picture_belongs_to_a_theme() {
        for (id, bytes) in PICTURES.iter().chain(FACES).chain(THUMBS) {
            assert!(palette::find(id).is_some(), "{id} is not a theme");
            assert_eq!(&bytes[8..12], b"WEBP", "{id} is not a WebP file");
        }
    }

    #[test]
    fn every_special_theme_has_its_pictures() {
        for entry in palette::all().filter(|e| e.category == Category::Special) {
            assert!(has_picture(entry.id), "{} has no picture", entry.id);
            assert!(theme_face(entry.id).is_some(), "{} has no face", entry.id);
            assert!(theme_thumb(entry.id).is_some(), "{} has no thumb", entry.id);
        }
        assert!(theme_face("midas-dark").is_none());
    }

    #[test]
    fn a_picture_is_loaded_on_its_own() {
        let css = picture_css("webline-dark").unwrap();
        assert!(css.starts_with(":root{--pic-webline-dark:url(data:image/webp;base64,"));
        assert!(picture_css("midas-dark").is_none());
        assert!(!crate::ui::stylesheet::full_stylesheet().contains("data:image/webp"));
    }

    #[test]
    fn a_theme_without_a_picture_stays_solid() {
        let entry = palette::find("webline-dark").unwrap();
        let plain = vars(entry, false);
        assert!(plain.contains("--fx-picture:none;"));
        assert!(plain.contains("--fx-surface:var(--c-surface);"));
        assert!(!plain.contains("rgba"));
    }

    #[test]
    fn a_picture_turns_the_cards_to_glass() {
        let entry = palette::find("webline-dark").unwrap();
        let glass = vars(entry, true);
        assert!(glass.contains("--fx-picture:var(--pic-webline-dark);"));
        assert!(glass.contains("--fx-page:transparent;"));
        assert!(glass.contains("--fx-surface:rgba("));
    }

    #[test]
    fn every_scope_decides_about_a_picture() {
        let css = theme_css();
        assert_eq!(
            css.matches("--fx-picture:").count(),
            css.matches("--fx:").count()
        );
    }
}
