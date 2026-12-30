//! Non-colour design tokens. One scale each; no aliases (`sm` == `small` style
//! duplicates are forbidden).

/// Spacing scale (px): 4-based, with one half step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Space {
    /// 2px — a title and the subtitle under it.
    Xxs,
    /// 4px — lines of one text.
    Xs,
    /// 8px — a heading and its content.
    Sm,
    /// 12px — between cards.
    #[default]
    Md,
    /// 16px — default screen gutter.
    Lg,
    /// 24px — between sections; padding of main cards, sheets and dialogs.
    Xl,
    /// 32px
    Xxl,
}

/// Corner radius scale.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Radius {
    /// 6px — small marks.
    Sm,
    /// 12px — fields and tiles inside a card.
    Inner,
    /// 20px — cards, list groups.
    #[default]
    Md,
    /// 28px — sheets.
    Lg,
    /// fully rounded — pills, avatars.
    Full,
}

/// Type scale (px). Paired with a line-height in CSS. `Lg`, `Title` and
/// `Figure` are a step larger in narrow and serif display faces
/// (`Font::vars`), so CSS reads them as `--fs-*`, never as numbers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FontSize {
    /// 11px — tab captions, table headers, date stamps.
    Xs,
    /// 13px — captions, subtitles, labels inside cards.
    Sm,
    /// 15px — body.
    #[default]
    Md,
    /// 16px — list row titles.
    Row,
    /// 18px — section and card headings.
    Lg,
    /// 22px — sheet titles and top-of-screen sections.
    Title,
    /// 28px — screen titles, number tiles and figures inside cards.
    Figure,
    /// 40px — the one main number of a screen.
    Display,
}

/// Font weights.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FontWeight {
    #[default]
    Regular,
    Medium,
    Semibold,
    Bold,
}

/// Named text style: size, weight, line height and face together, emitted as a
/// whole `font` shorthand (`--type-<key>`). Titles and numbers use the theme's
/// display face; everything else uses its text face.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeRole {
    /// The one main number of a screen.
    Display,
    /// Screen titles, stat and ring numbers.
    Figure,
    /// Sheet titles, headlines in words, large section headers.
    Title,
    /// Section and card headings, meal names, date heads.
    Heading,
    /// List-row and card-item titles.
    Row,
    /// Body copy.
    Body,
    /// Labels, chips, tabs, badges, buttons.
    Label,
    /// Captions, subtitles.
    Caption,
    /// Table headers, tab captions, date stamps.
    Micro,
}

/// Shadow depth.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Elevation {
    #[default]
    None,
    Low,
    High,
}

impl Space {
    /// Every step, smallest first (CSS emission order).
    pub const ALL: [Space; 7] = [
        Self::Xxs,
        Self::Xs,
        Self::Sm,
        Self::Md,
        Self::Lg,
        Self::Xl,
        Self::Xxl,
    ];

    /// Pixel value.
    pub const fn px(self) -> u16 {
        match self {
            Self::Xxs => 2,
            Self::Xs => 4,
            Self::Sm => 8,
            Self::Md => 12,
            Self::Lg => 16,
            Self::Xl => 24,
            Self::Xxl => 32,
        }
    }

    /// CSS variable name suffix (`xs` → `--space-xs`).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Xxs => "xxs",
            Self::Xs => "xs",
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
            Self::Xl => "xl",
            Self::Xxl => "xxl",
        }
    }

    /// `var(--space-*)` reference.
    pub const fn var(self) -> &'static str {
        match self {
            Self::Xxs => "var(--space-xxs)",
            Self::Xs => "var(--space-xs)",
            Self::Sm => "var(--space-sm)",
            Self::Md => "var(--space-md)",
            Self::Lg => "var(--space-lg)",
            Self::Xl => "var(--space-xl)",
            Self::Xxl => "var(--space-xxl)",
        }
    }
}

impl Radius {
    /// CSS length (e.g. `"12px"`, `"9999px"`).
    pub const fn css(self) -> &'static str {
        match self {
            Self::Sm => "6px",
            Self::Inner => "12px",
            Self::Md => "20px",
            Self::Lg => "28px",
            Self::Full => "9999px",
        }
    }

    pub const ALL: [Radius; 5] = [Self::Sm, Self::Inner, Self::Md, Self::Lg, Self::Full];

    /// CSS variable name suffix.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Inner => "inner",
            Self::Md => "md",
            Self::Lg => "lg",
            Self::Full => "full",
        }
    }
}

impl FontSize {
    /// Pixel value.
    pub const fn px(self) -> u16 {
        match self {
            Self::Xs => 11,
            Self::Sm => 13,
            Self::Md => 15,
            Self::Row => 16,
            Self::Lg => 18,
            Self::Title => 22,
            Self::Figure => 28,
            Self::Display => 40,
        }
    }

    pub const ALL: [FontSize; 8] = [
        Self::Xs,
        Self::Sm,
        Self::Md,
        Self::Row,
        Self::Lg,
        Self::Title,
        Self::Figure,
        Self::Display,
    ];

    /// CSS variable name suffix.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Xs => "xs",
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Row => "row",
            Self::Lg => "lg",
            Self::Title => "title",
            Self::Figure => "figure",
            Self::Display => "display",
        }
    }
}

impl TypeRole {
    pub const ALL: [TypeRole; 9] = [
        Self::Display,
        Self::Figure,
        Self::Title,
        Self::Heading,
        Self::Row,
        Self::Body,
        Self::Label,
        Self::Caption,
        Self::Micro,
    ];

    /// CSS variable name suffix.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Display => "display",
            Self::Figure => "figure",
            Self::Title => "title",
            Self::Heading => "heading",
            Self::Row => "row",
            Self::Body => "body",
            Self::Label => "label",
            Self::Caption => "caption",
            Self::Micro => "micro",
        }
    }

    pub const fn size(self) -> FontSize {
        match self {
            Self::Display => FontSize::Display,
            Self::Figure => FontSize::Figure,
            Self::Title => FontSize::Title,
            Self::Heading => FontSize::Lg,
            Self::Row => FontSize::Row,
            Self::Body => FontSize::Md,
            Self::Label | Self::Caption => FontSize::Sm,
            Self::Micro => FontSize::Xs,
        }
    }

    /// Unitless CSS line height.
    pub const fn line_height(self) -> &'static str {
        match self {
            Self::Display => "1.1",
            Self::Figure => "1.2",
            Self::Title | Self::Heading => "1.25",
            Self::Row => "1.35",
            Self::Body => "1.45",
            Self::Label | Self::Micro => "1.3",
            Self::Caption => "1.4",
        }
    }

    /// The text face's weight, or `None` for a display role, which takes the
    /// theme's display face at its own weight (`--fw-display`).
    pub const fn text_weight(self) -> Option<FontWeight> {
        match self {
            Self::Display | Self::Figure | Self::Title | Self::Heading => None,
            Self::Row | Self::Label | Self::Micro => Some(FontWeight::Semibold),
            Self::Body | Self::Caption => Some(FontWeight::Regular),
        }
    }
}

impl FontWeight {
    /// Numeric CSS weight (400/500/600/700).
    pub const fn css(self) -> u16 {
        match self {
            Self::Regular => 400,
            Self::Medium => 500,
            Self::Semibold => 600,
            Self::Bold => 700,
        }
    }
}

impl Elevation {
    /// CSS `box-shadow` value (light mode; dark mode uses no shadows and
    /// lifts with `surface_alt` instead).
    pub const fn css(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Low => "0 1px 2px rgba(16, 20, 40, 0.06), 0 1px 3px rgba(16, 20, 40, 0.08)",
            Self::High => "0 8px 28px rgba(16, 20, 40, 0.18)",
        }
    }
}
