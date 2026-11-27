//! Placeholder: the screen is written in a later step.

use gpui::{Context, Entity, Window, div, prelude::*};

use crate::ui::data::Data;

pub struct ReviewScreen {
    #[allow(dead_code)]
    data: Entity<Data>,
}

impl ReviewScreen {
    pub fn new(data: Entity<Data>, _window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self { data }
    }
}

impl Render for ReviewScreen {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().child("review")
    }
}
