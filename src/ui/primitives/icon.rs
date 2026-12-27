//! Inline-SVG icon set. One closed enum, one stroke style — no mixing of
//! multiple icon families. Paths follow the Feather/Lucide 24×24 grid.

use crate::ui::theme::Tone;
use dioxus::prelude::*;

/// Every icon the app uses. Add variants here; never inline ad-hoc SVG in features.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconName {
    Home,
    Clock,
    Chart,
    Calendar,
    Map,
    Grid,
    Back,
    Close,
    ChevronRight,
    ChevronDown,
    Settings,
    Refresh,
    Offline,
    Alert,
    Check,
    Info,
    User,
    Users,
    Book,
    Search,
    Award,
    FileText,
    Clipboard,
    Building,
    Bell,
    Sun,
    Moon,
    Contrast,
    Compass,
    Plus,
    Pencil,
    Share,
    Qr,
    Flag,
    Eye,
    EyeOff,
    Expand,
    Shrink,
    More,
    Graduation,
    CreditCard,
    Message,
    Mail,
    Utensils,
    Cup,
    Heart,
}

/// Full circle of radius `r` at (cx, cy) as a path fragment.
macro_rules! circle {
    ($cx:literal, $cy:literal, $r:literal, $d:literal) => {
        concat!(
            "M", $cx, " ", $cy, "m-", $r, " 0a", $r, " ", $r, " 0 1 0 ", $d, " 0a", $r, " ", $r,
            " 0 1 0 -", $d, " 0"
        )
    };
}

impl IconName {
    /// SVG path data (24×24 viewBox, 2px stroke, round caps).
    pub const fn path(self) -> &'static str {
        match self {
            Self::Home => "M3 10l9-7 9 7v10a2 2 0 0 1-2 2h-4v-7H9v7H5a2 2 0 0 1-2-2z",
            Self::Clock => concat!(circle!("12", "12", "10", "20"), "M12 6v6l4 2"),
            Self::Chart => "M18 20V10M12 20V4M6 20v-6",
            Self::Calendar => "M5 4h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zM16 2v4M8 2v4M3 10h18",
            Self::Map => "M1 6v16l7-4 8 4 7-4V2l-7 4-8-4-7 4zM8 2v16M16 6v16",
            Self::Grid => "M4 4h6v6H4zM14 4h6v6h-6zM14 14h6v6h-6zM4 14h6v6H4z",
            Self::Back => "M15 18l-6-6 6-6",
            Self::Close => "M18 6L6 18M6 6l12 12",
            Self::ChevronRight => "M9 18l6-6-6-6",
            Self::ChevronDown => "M6 9l6 6 6-6",
            Self::Settings => "M4 21v-7M4 10V3M12 21v-9M12 8V3M20 21v-5M20 12V3M1 14h6M9 8h6M17 16h6",
            Self::Refresh => "M23 4v6h-6M1 20v-6h6M3.51 9a9 9 0 0 1 14.85-3.36L23 10M1 14l4.64 4.36A9 9 0 0 0 20.49 15",
            Self::Offline => "M1 1l22 22M16.72 11.06A10.94 10.94 0 0 1 19 12.55M5 12.55a10.94 10.94 0 0 1 5.17-2.39M10.71 5.05A16 16 0 0 1 22.58 9M1.42 9a15.91 15.91 0 0 1 4.7-2.88M8.53 16.11a6 6 0 0 1 6.95 0M12 20h.01",
            Self::Alert => concat!(circle!("12", "12", "10", "20"), "M12 8v4M12 16h.01"),
            Self::Check => "M20 6L9 17l-5-5",
            Self::Info => concat!(circle!("12", "12", "10", "20"), "M12 16v-4M12 8h.01"),
            Self::User => concat!("M20 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2", circle!("12", "7", "4", "8")),
            Self::Users => concat!(
                "M17 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2",
                circle!("9", "7", "4", "8"),
                "M23 21v-2a4 4 0 0 0-3-3.87M16 3.13a4 4 0 0 1 0 7.75"
            ),
            Self::Book => "M4 19.5A2.5 2.5 0 0 1 6.5 17H20M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z",
            Self::Search => concat!(circle!("11", "11", "8", "16"), "M21 21l-4.35-4.35"),
            Self::Award => concat!(circle!("12", "8", "7", "14"), "M8.21 13.89L7 23l5-3 5 3-1.21-9.12"),
            Self::FileText => "M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8zM14 2v6h6M16 13H8M16 17H8M10 9H8",
            Self::Clipboard => "M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2M9 2h6a1 1 0 0 1 1 1v2a1 1 0 0 1-1 1H9a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1zM9 12h6M9 16h4",
            Self::Building => "M6 22V4a2 2 0 0 1 2-2h8a2 2 0 0 1 2 2v18zM6 12H4a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2h2M18 9h2a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2h-2M10 6h4M10 10h4M10 14h4M10 18h4",
            Self::Bell => "M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9M13.73 21a2 2 0 0 1-3.46 0",
            Self::Sun => concat!(
                circle!("12", "12", "5", "10"),
                "M12 1v2M12 21v2M4.22 4.22l1.42 1.42M18.36 18.36l1.42 1.42M1 12h2M21 12h2M4.22 19.78l1.42-1.42M18.36 5.64l1.42-1.42"
            ),
            Self::Moon => "M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z",
            Self::Contrast => concat!(circle!("12", "12", "10", "20"), "M12 2v20M12 7h5M12 12h7M12 17h5"),
            Self::Compass => concat!(circle!("12", "12", "10", "20"), "M16.24 7.76l-2.12 6.36-6.36 2.12 2.12-6.36z"),
            Self::Plus => "M12 5v14M5 12h14",
            Self::Pencil => "M17 3a2.83 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5z",
            Self::Share => concat!(
                circle!("18", "5", "3", "6"),
                circle!("6", "12", "3", "6"),
                circle!("18", "19", "3", "6"),
                "M8.59 13.51l6.83 3.98M15.41 6.51l-6.82 3.98"
            ),
            Self::Qr => "M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h3v3h-3zM20 14h1M14 20h1M18 18h3v3h-3zM6.5 6.5h.01M17.5 6.5h.01M6.5 17.5h.01",
            Self::Flag => "M4 15s1-1 4-1 5 2 8 2 4-1 4-1V3s-1 1-4 1-5-2-8-2-4 1-4 1zM4 22v-7",
            Self::Eye => "M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12zM15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0z",
            Self::EyeOff => "M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12zM15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM3 3l18 18",
            Self::Expand => "M8 3H5a2 2 0 0 0-2 2v3M21 8V5a2 2 0 0 0-2-2h-3M16 21h3a2 2 0 0 0 2-2v-3M3 16v3a2 2 0 0 0 2 2h3",
            Self::More => concat!(circle!("12", "5", "1", "2"), circle!("12", "12", "1", "2"), circle!("12", "19", "1", "2")),
            Self::Graduation => "M22 10L12 5 2 10l10 5zM6 12v5c0 1.7 2.7 3 6 3s6-1.3 6-3v-5M22 10v6",
            Self::CreditCard => "M3 5h18a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H3a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2zM1 10h22",
            Self::Message => "M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z",
            Self::Mail => "M4 4h16a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zM22 6l-10 7L2 6",
            Self::Utensils => "M3 2v7a2 2 0 0 0 2 2h4a2 2 0 0 0 2-2V2M7 2v20M21 15V2a5 5 0 0 0-5 5v6a2 2 0 0 0 2 2h3zM21 15v7",
            Self::Cup => "M6 2v2M10 2v2M14 2v2M3 8h14v9a4 4 0 0 1-4 4H7a4 4 0 0 1-4-4zM17 8h1a4 4 0 0 1 0 8h-1",
            Self::Heart => "M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z",
            Self::Shrink => "M8 3v3a2 2 0 0 1-2 2H3M21 8h-3a2 2 0 0 1-2-2V3M3 16h3a2 2 0 0 1 2 2v3M16 21v-3a2 2 0 0 1 2-2h3",
        }
    }
}

/// Renders an icon.
/// - `name`: which icon.
/// - `size`: px edge length (default 20).
/// - `tone`: colour role; `Neutral` inherits `currentColor`.
/// - `label`: accessible label; `None` marks it decorative (`aria-hidden`).
#[component]
pub fn Icon(
    name: IconName,
    #[props(default = 20)] size: u16,
    #[props(default)] tone: Tone,
    label: Option<String>,
) -> Element {
    let color = if tone == Tone::Neutral {
        "currentColor"
    } else {
        tone.var()
    };
    let hidden = if label.is_none() { "true" } else { "false" };
    rsx! {
        svg {
            class: "ui-icon",
            width: "{size}",
            height: "{size}",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{color}",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            role: if label.is_some() { "img" },
            "aria-label": label.clone(),
            "aria-hidden": hidden,
            path { d: name.path() }
        }
    }
}

pub(crate) const CSS: &str = ".ui-icon{flex:none;display:block}";
