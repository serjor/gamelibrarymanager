//! The language of the window, as GPUI sees it.
//!
//! Most text is written at each draw with `t!`, thus a draw after the change
//! is enough. A screen that keeps text in its state — the choices of a
//! `Select` — observes [`ActiveLanguage`] and writes that text again:
//!
//! ```ignore
//! cx.observe_global::<ActiveLanguage>(|this, cx| this.relabel(cx))
//! ```
//!
//! A message that a use case already gave (a notice, an error) stays in the
//! language that it was written in until the next one replaces it.

use gpui::{App, Global};

use crate::i18n::LanguagePreference;

/// The tag of the active language. GPUI tells each observer when it changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActiveLanguage(pub &'static str);

impl Global for ActiveLanguage {}

/// Makes the language of `preference` active, and draws each window again if
/// it changed. It gives the tag that is now active.
pub fn apply(preference: &LanguagePreference, cx: &mut App) -> &'static str {
    let tag = preference.apply();
    if cx.try_global::<ActiveLanguage>().map(|active| active.0) != Some(tag) {
        cx.set_global(ActiveLanguage(tag));
        cx.refresh_windows();
    }
    tag
}
