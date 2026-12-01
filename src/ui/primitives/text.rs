//! Typography primitive. The only way features render styled text.

use crate::ui::theme::Tone;
use dioxus::prelude::*;

/// Text role → size/weight/line-height preset. Exactly five roles; no
/// h1..h6/body1/body2 aliases.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextVariant {
    /// Screen title (Xl, bold).
    Title,
    /// Section / card heading (Lg, semibold).
    Heading,
    /// Default paragraph text (Md, regular).
    #[default]
    Body,
    /// Secondary small text (Sm, text-secondary colour).
    Caption,
    /// Uppercase micro label (Xs, semibold, letter-spaced).
    Label,
}

/// Styled text span.
/// - `variant`: role preset.
/// - `tone`: colour role; `Neutral` = variant default colour.
/// - `muted`: use `text-muted` instead of the tone colour.
/// - `truncate`: single line with ellipsis (replaces marquee scrolling text).
/// - `children`: the text content.
#[component]
pub fn Text(
    #[props(default)] variant: TextVariant,
    #[props(default)] tone: Tone,
    #[props(default)] muted: bool,
    #[props(default)] truncate: bool,
    children: Element,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
