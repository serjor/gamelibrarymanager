//! Placeholder: the screen is written in a later step.

use gpui::{Context, Entity, EventEmitter, Window, div, prelude::*};

use crate::ui::data::Data;

/// What the wishlist asks the application to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WishlistEvent {
    /// Open the setup screen of ITAD.
    SetupItad,
}

pub struct WishlistScreen {
    #[allow(dead_code)]
    data: Entity<Data>,
}

impl EventEmitter<WishlistEvent> for WishlistScreen {}

impl WishlistScreen {
    pub fn new(data: Entity<Data>, _window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self { data }
    }
}

impl Render for WishlistScreen {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().child("wishlist")
    }
}
