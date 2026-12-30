//! Offline typefaces. Auto follows the active palette, including OS mode changes.

use std::fmt::Write as _;

use base64::{engine::general_purpose::STANDARD, Engine as _};

use super::css::type_vars;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Font {
    #[default]
    Auto,
    InterPlex,
    BarlowDm,
    DmSans,
    Urbanist,
    Manrope,
    Geist,
    SpaceGrotesk,
    Serif,
    Inter,
}

impl Font {
    pub const ALL: [Self; 10] = [
        Self::Auto,
        Self::InterPlex,
        Self::BarlowDm,
        Self::DmSans,
        Self::Urbanist,
        Self::Manrope,
        Self::Geist,
        Self::SpaceGrotesk,
        Self::Serif,
        Self::Inter,
    ];

    /// Stable preference key and data-font value.
    pub const fn attr(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::InterPlex => "inter-plex",
            Self::BarlowDm => "barlow-dm",
            Self::DmSans => "dm-sans",
            Self::Urbanist => "urbanist",
            Self::Manrope => "manrope",
            Self::Geist => "geist",
            Self::SpaceGrotesk => "space-grotesk",
            Self::Serif => "instrument-serif",
            Self::Inter => "inter",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Auto => "Theme default",
            Self::InterPlex => "Inter",
            Self::BarlowDm => "Barlow + DM Sans",
            Self::DmSans => "DM Sans",
            Self::Urbanist => "Urbanist",
            Self::Manrope => "Manrope",
            Self::Geist => "Geist",
            Self::SpaceGrotesk => "Space Grotesk",
            Self::Serif => "Instrument Serif",
            Self::Inter => "Inter",
        }
    }

    /// The display face (titles, headings, big numbers), the text face (all
    /// other text), the display face's weight and the three heading sizes:
    /// narrow and serif faces step up, as they look smaller. Every scope gets all,
    /// so a preview cannot inherit type from an enclosing theme. `InterPlex` is
    /// kept for saved preferences and is the same as `Inter`.
    pub const fn vars(self) -> &'static str {
        match self {
            Self::Auto => "",
            Self::InterPlex | Self::Inter => "--ff-display:Inter,system-ui,sans-serif;--ff-text:Inter,system-ui,sans-serif;--fw-display:700;--fs-lg:18px;--fs-title:22px;--fs-figure:28px;",
            Self::BarlowDm => "--ff-display:'Barlow Condensed',system-ui,sans-serif;--ff-text:'DM Sans',system-ui,sans-serif;--fw-display:800;--fs-lg:20px;--fs-title:24px;--fs-figure:30px;",
            Self::DmSans => "--ff-display:'DM Sans',system-ui,sans-serif;--ff-text:'DM Sans',system-ui,sans-serif;--fw-display:700;--fs-lg:18px;--fs-title:22px;--fs-figure:28px;",
            Self::Urbanist => "--ff-display:Urbanist,system-ui,sans-serif;--ff-text:Urbanist,system-ui,sans-serif;--fw-display:700;--fs-lg:18px;--fs-title:22px;--fs-figure:28px;",
            Self::Manrope => "--ff-display:Manrope,system-ui,sans-serif;--ff-text:Manrope,system-ui,sans-serif;--fw-display:700;--fs-lg:18px;--fs-title:22px;--fs-figure:28px;",
            Self::Geist => "--ff-display:Geist,system-ui,sans-serif;--ff-text:Geist,system-ui,sans-serif;--fw-display:700;--fs-lg:18px;--fs-title:22px;--fs-figure:28px;",
            Self::SpaceGrotesk => "--ff-display:'Space Grotesk',system-ui,sans-serif;--ff-text:'Space Grotesk',system-ui,sans-serif;--fw-display:700;--fs-lg:18px;--fs-title:22px;--fs-figure:28px;",
            Self::Serif => "--ff-display:'Instrument Serif',system-ui,sans-serif;--ff-text:'DM Sans',system-ui,sans-serif;--fw-display:400;--fs-lg:21px;--fs-title:26px;--fs-figure:32px;",
        }
    }
}

/// Each bundled face has its own OFL.txt alongside it in assets/fonts.
/// Fontsource Latin subsets use system fallback for other scripts.
pub(crate) fn append_css(css: &mut String) {
    let urbanist = include_bytes!("../../../assets/fonts/Urbanist.ttf");
    let _ = write!(
        css,
        "@font-face{{font-family:'Urbanist';font-weight:100 900;font-display:swap;src:url(data:font/ttf;base64,{}) format('truetype')}}",
        STANDARD.encode(urbanist)
    );
    for (family, weight, metrics, bytes) in FACES {
        let _ = write!(
            css,
            "@font-face{{font-family:'{family}';font-weight:{weight};{metrics};font-display:swap;src:url(data:font/woff2;base64,{}) format('woff2')}}",
            STANDARD.encode(bytes)
        );
    }
    for font in Font::ALL {
        if font != Font::Auto {
            let id = font.attr();
            let _ = write!(
                css,
                ".ui-theme[data-font='{id}'],.ui-theme-preview[data-font='{id}']{{{}}}",
                font.vars()
            );
        }
    }
    // The roles sit beside the faces they read. `font` resets
    // `font-variant-numeric`, so digits are kept tabular on every element.
    let _ = write!(
        css,
        ".ui-theme,.ui-theme-preview{{{}font:var(--type-body);font-synthesis:none}}\
         .ui-theme,.ui-theme-preview,.ui-theme *,.ui-theme-preview *{{font-variant-numeric:tabular-nums!important}}",
        type_vars()
    );
}

/// Family, weight range, metrics and file. `size-adjust` matches each face's
/// x-height to Urbanist's, so a pixel size looks the same in every theme. The
/// overrides give every face Urbanist's line box (0.95em up, 0.25em down, no
/// gap); `size-adjust` scales them too, so each is Urbanist's value divided by
/// the face's adjustment.
const FACES: &[(&str, &str, &str, &[u8])] = &[
    (
        "Inter",
        "100 900",
        "size-adjust:91.6%;ascent-override:103.7%;descent-override:27.3%;line-gap-override:0%",
        include_bytes!("../../../assets/fonts/inter/inter-latin-wght-normal.woff2"),
    ),
    (
        "Barlow Condensed",
        "800",
        "size-adjust:96.7%;ascent-override:98.2%;descent-override:25.9%;line-gap-override:0%",
        include_bytes!(
            "../../../assets/fonts/barlow-condensed/barlow-condensed-latin-800-normal.woff2"
        ),
    ),
    (
        "DM Sans",
        "100 1000",
        "size-adjust:99.2%;ascent-override:95.8%;descent-override:25.2%;line-gap-override:0%",
        include_bytes!("../../../assets/fonts/dm-sans/dm-sans-latin-wght-normal.woff2"),
    ),
    (
        "Manrope",
        "200 800",
        "size-adjust:92.6%;ascent-override:102.6%;descent-override:27.0%;line-gap-override:0%",
        include_bytes!("../../../assets/fonts/manrope/manrope-latin-wght-normal.woff2"),
    ),
    (
        "Geist",
        "100 900",
        "size-adjust:94.3%;ascent-override:100.7%;descent-override:26.5%;line-gap-override:0%",
        include_bytes!("../../../assets/fonts/geist/geist-latin-wght-normal.woff2"),
    ),
    (
        "Space Grotesk",
        "300 700",
        "size-adjust:102.9%;ascent-override:92.3%;descent-override:24.3%;line-gap-override:0%",
        include_bytes!("../../../assets/fonts/space-grotesk/space-grotesk-latin-wght-normal.woff2"),
    ),
    (
        "Instrument Serif",
        "400",
        "size-adjust:98.0%;ascent-override:96.9%;descent-override:25.5%;line-gap-override:0%",
        include_bytes!(
            "../../../assets/fonts/instrument-serif/instrument-serif-latin-400-normal.woff2"
        ),
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_typeface_sets_both_faces_and_the_display_weight() {
        for font in Font::ALL.into_iter().filter(|f| *f != Font::Auto) {
            let vars = font.vars();
            for name in ["--ff-display:", "--ff-text:", "--fw-display:"] {
                assert!(vars.contains(name), "{} {name}", font.attr());
            }
            assert_eq!(
                vars.matches("system-ui,sans-serif;").count(),
                2,
                "{}",
                font.attr()
            );
        }
        assert_eq!(Font::InterPlex.vars(), Font::Inter.vars());
    }

    #[test]
    fn every_bundled_face_but_urbanist_is_size_matched() {
        let mut css = String::new();
        append_css(&mut css);
        assert_eq!(css.matches("@font-face").count(), FACES.len() + 1);
        assert_eq!(css.matches("size-adjust:").count(), FACES.len());
        assert_eq!(css.matches("ascent-override:").count(), FACES.len());
        assert_eq!(css.matches("descent-override:").count(), FACES.len());
    }
}
