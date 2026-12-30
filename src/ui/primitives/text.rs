//! Typography primitive. The only way features render styled text.

use crate::ui::theme::Tone;
use dioxus::prelude::*;

/// Text role → size/weight/line-height preset. Exactly six roles; no
/// h1..h6/body1/body2 aliases.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextVariant {
    /// Card-leading number, or a name that is the screen's own title (Figure).
    Title,
    /// Main card headline in words (Title, 22px): "Checked in".
    Headline,
    /// Section / card heading (Lg, semibold).
    Heading,
    /// Default paragraph text (Md, regular).
    #[default]
    Body,
    /// Secondary small text (Sm, text-secondary colour).
    Caption,
    /// Small label over a value or field (Sm, semibold).
    Label,
}

impl TextVariant {
    /// Class suffix (`ui-text--<class>`).
    pub const fn class(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Headline => "headline",
            Self::Heading => "heading",
            Self::Body => "body",
            Self::Caption => "caption",
            Self::Label => "label",
        }
    }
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
    let mut class = format!("ui-text ui-text--{}", variant.class());
    if tone != Tone::Neutral {
        class.push_str(" ui-tone--");
        class.push_str(tone.class());
    }
    if muted {
        class.push_str(" ui-text--muted");
    }
    if truncate {
        class.push_str(" ui-text--truncate");
    }
    rsx! {
        span { class, {children} }
    }
}

pub(crate) const CSS: &str = ".ui-text{display:block;min-width:0}.ui-text--title{font:var(--type-figure);line-height:1.25;letter-spacing:-0.01em}.ui-text--headline{font:var(--type-title);letter-spacing:-0.01em;color:var(--c-text);overflow-wrap:break-word}.ui-text--heading{font:var(--type-heading);color:var(--c-text)}.ui-text--body{font:var(--type-body)}.ui-text--caption{font:var(--type-caption);color:var(--c-text-secondary)}.ui-text--label{font:var(--type-label);color:var(--c-text-secondary)}.ui-text--muted{color:var(--c-text-muted)}.ui-text--truncate{white-space:nowrap;overflow:hidden;text-overflow:ellipsis}.ui-tone--primary{color:var(--c-emphasis)}.ui-tone--success{color:var(--c-success)}.ui-tone--warning{color:var(--c-warning)}.ui-tone--danger{color:var(--c-danger)}.ui-tone--info{color:var(--c-info)}";
