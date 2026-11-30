//! Design system shared by every feature: theme tokens, reusable primitives
//! and the app shell (tab bar, top bar, screen scaffold, routing).
//!
//! Rules for features:
//! - Never hard-code colours, spacing or radii; use `theme` tokens or a primitive.
//! - Never write inline layout CSS for cards, rows, badges, sheets, etc.; use
//!   the matching primitive from `primitives`.
//! - Screens are wrapped in `layout::Screen`, never a bare `div`.

pub mod layout;
pub mod patterns;
pub mod primitives;
pub mod stylesheet;
pub mod theme;

// Convenience re-exports so features can `use crate::ui::*;`.
pub use layout::{Route, Screen, TopBar};
pub use patterns::*;
pub use primitives::*;
pub use theme::{use_theme, Elevation, FontSize, FontWeight, Radius, Space, Tone};
