//! Placeholder: the record of a game is written in a later step.

use domain::GameId;
use gpui::{Context, Entity, EventEmitter, Window, div, prelude::*};

use crate::ui::data::Data;

/// Beside the table, or on top of the covers. It is the same record with two
/// ways to show it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presentation {
    Inspector,
    Sheet,
}

/// What the record tells the screen that opened it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetailEvent {
    /// The user closed the record.
    Closed,
}

pub struct GameDetail {
    #[allow(dead_code)]
    data: Entity<Data>,
    #[allow(dead_code)]
    game_id: GameId,
    #[allow(dead_code)]
    presentation: Presentation,
}

impl EventEmitter<DetailEvent> for GameDetail {}

impl GameDetail {
    pub fn new(
        game_id: GameId,
        presentation: Presentation,
        data: Entity<Data>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Self {
        Self {
            data,
            game_id,
            presentation,
        }
    }
}

impl Render for GameDetail {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().child("record")
    }
}
