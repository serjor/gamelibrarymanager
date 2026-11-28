//! Skins: files that give values to the tokens of `crate::ui::theme`.
//!
//! A skin is JSON and not code. It can set the colours of each mode, the
//! three fonts and the three corners, and nothing more: it cannot hide a
//! button, change a text or move a panel. Each value is examined and the
//! contrast is measured before the skin is applied, thus a skin with text
//! that is hard to read never reaches the window.
//!
//! - `format` is the skin and `validate_skin`, the one examination that the
//!   included skins and the skins of other persons go through.
//! - `contrast` measures the pairs that each mode must keep readable.
//! - `included` has the ten skins that come inside the program.
//! - `user` examines the files of the skins folder and finds a skin by its
//!   key.
//! - `preferences` keeps the mode and the skin that the user selected.
//!
//! The format is a contract with persons outside this repository: `SKINS.md`
//! is their guide. A token that changes its name keeps its old name in
//! `TOKEN_ALIASES`. See `docs/ui/a-skin-only-sets-tokens.md` and the plan
//! `.agents/plans/0009-skins/plan.html`.

mod contrast;
mod format;
mod included;
mod preferences;
mod user;

pub use contrast::{CONTRAST_PAIRS, ContrastPair, check_contrast, contrast_ratio};
pub use format::{
    DEFAULT_FONT_NAME, MAX_LABEL, PartialColours, RADIUS_MAX, RADIUS_MIN, SKIN_FORMAT, Skin,
    SkinFonts, SkinRadius, TOKEN_ALIASES, parse_colour, validate_skin,
};
pub use included::included_skins;
pub use preferences::{PREFERENCES_FILE, Preferences, ThemePreference};
pub use user::{
    SkinChoice, SkinChoices, SkinKey, SkinNotice, UserSkinSet, load_user_skins,
    missing_skin_notice, resolve, skin_choices, theme_for,
};

#[cfg(test)]
mod tests;
