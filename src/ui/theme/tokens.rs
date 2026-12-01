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
    /// 12px — cards, list groups.
    #[default]
    Md,
    /// 20px — sheets, large cards.
    Lg,
    /// fully rounded — pills, avatars.
    Full,
}

/// Type scale (px). Paired with a line-height in CSS.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FontSize {
    /// 11px — micro labels, tab captions.
    Xs,
    /// 13px — captions.
    Sm,
    /// 15px — body.
    #[default]
    Md,
    /// 18px — section headings.
    Lg,
    /// 22px — screen titles.
    Xl,
    /// 32px — big numbers (stat tiles, CGPA).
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
    /// Pixel value.
    pub const fn px(self) -> u16 {
        todo!()
    }
}

impl Radius {
    /// CSS length (e.g. `"12px"`, `"9999px"`).
    pub const fn css(self) -> &'static str {
        todo!()
    }
}

impl FontSize {
    /// Pixel value.
    pub const fn px(self) -> u16 {
        todo!()
    }
}

impl FontWeight {
    /// Numeric CSS weight (400/500/600/700).
    pub const fn css(self) -> u16 {
        todo!()
    }
}

impl Elevation {
    /// CSS `box-shadow` value.
    pub const fn css(self) -> &'static str {
        todo!()
    }
}
