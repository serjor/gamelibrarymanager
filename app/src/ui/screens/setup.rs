//! Placeholder: the setup screens are written in a later step.

use gpui::{Context, EventEmitter, Window, div, prelude::*};

/// What a setup screen connects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetupTarget {
    Steam,
    Gog,
    Epic,
    Igdb,
    Itad,
}

/// How a setup screen ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetupEvent {
    /// The credential is kept: the application reads everything again.
    Connected,
    /// The user went back with nothing changed.
    Back,
}

pub struct SetupScreen {
    #[allow(dead_code)]
    target: SetupTarget,
    #[allow(dead_code)]
    can_go_back: bool,
}

impl EventEmitter<SetupEvent> for SetupScreen {}

impl SetupScreen {
    /// `can_go_back` is `false` on the first screen of the application: there
    /// is nothing behind it.
    pub fn new(
        target: SetupTarget,
        can_go_back: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Self {
        Self {
            target,
            can_go_back,
        }
    }
}

impl Render for SetupScreen {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().child("setup")
    }
}

/// How the unlock screen ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnlockEvent {
    Unlocked,
}

/// Asks for the passphrase of the encrypted store, on a machine with no
/// keyring.
pub struct UnlockScreen;

impl EventEmitter<UnlockEvent> for UnlockScreen {}

impl UnlockScreen {
    pub fn new(_window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self
    }
}

impl Render for UnlockScreen {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().child("unlock")
    }
}
