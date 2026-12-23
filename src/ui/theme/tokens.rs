//! Non-colour design tokens. One scale each; no aliases (`sm` == `small` style
//! duplicates are forbidden).

/// Spacing scale (px): 4-based.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Space {
    /// 4px
    Xs,
    /// 8px
    Sm,
    /// 12px
    #[default]
    Md,
    /// 16px — default screen gutter.
    Lg,
    /// 24px
    Xl,
    /// 32px
    Xxl,
}

/// Corner radius scale.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Radius {
    /// 6px — inputs, small chips.
    Sm,
    /// 20px — cards, list groups.
    #[default]
    Md,
    /// 28px — sheets.
    Lg,
    /// fully rounded — pills, avatars.
    Full,
}

/// Type scale (px). Paired with a line-height in CSS.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FontSize {
    /// 11px — tab captions, table headers, date stamps.
    Xs,
    /// 13px — captions, subtitles, labels inside cards.
    Sm,
    /// 15px — body, section headings.
    #[default]
    Md,
    /// 16px — list row titles.
    Row,
    /// 18px — card headings.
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
    pub const ALL: [Space; 6] = [Self::Xs, Self::Sm, Self::Md, Self::Lg, Self::Xl, Self::Xxl];

    /// Pixel value.
    pub const fn px(self) -> u16 {
        match self {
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
            Self::Md => "20px",
            Self::Lg => "28px",
            Self::Full => "9999px",
        }
    }

    pub const ALL: [Radius; 4] = [Self::Sm, Self::Md, Self::Lg, Self::Full];

    /// CSS variable name suffix.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Sm => "sm",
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
