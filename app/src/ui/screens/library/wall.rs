//! The library as a wall of covers.
//!
//! It shares state with the table: the same filters, the same order and the
//! same selection. A change of view does not change which games are in front
//! of you, only how you look at them.
//!
//! It is virtual as the table is: one item of the list is one row of covers,
//! and the number of covers in a row comes from the width that the last frame
//! measured. To show one thousand covers together is one thousand images to
//! load, and that is where the wall starts to jump.

use gpui::{
    AnyElement, ClickEvent, Context, Div, FontWeight, Pixels, canvas, div, prelude::*, px,
    relative, uniform_list,
};
use storage::repositories::LibraryRow;

use super::{LibraryScreen, empty_state, gone_badge, status_colour};
use crate::ui::game::game_art;
use crate::ui::kit::checkbox;
use crate::ui::theme::{E_1, E_2, T_S, T_XS, theme};
use crate::view::artwork::ArtworkSurface;
use crate::view::filters::is_no_longer_in_store;

/// The measurements of the tile, in one place and in pixels.
///
/// The cover has an explicit height and the column has an explicit width:
/// they are the same measurements with which the wall calculates which rows
/// apply. 150×200 is the 3:4 ratio of the covers, and the shelves of "Today"
/// use the same sizes: a tile with a different size on each screen would not
/// be the same tile.
pub(super) const WIDTH: f32 = 150.;
pub(super) const COVER_HEIGHT: f32 = 200.;
/// The cover plus the label: two lines of title (31), the line of stores or
/// the gone marker (18) and the two spaces of 4 between the three.
const TILE_HEIGHT: f32 = COVER_HEIGHT + 60.;
const GAP: f32 = 12.;

/// The name of the group of a tile: the check box appears when the pointer
/// goes over its tile.
const TILE_GROUP: &str = "wall-tile";

/// How many covers go in one row of a wall of this width. Never fewer than
/// one: a wall narrower than a cover still shows the covers, one below the
/// other.
pub(super) fn columns_for(width: Pixels) -> usize {
    let columns = (f32::from(width) / (WIDTH + GAP)).floor();
    if columns.is_finite() && columns >= 1. {
        columns as usize
    } else {
        1
    }
}

/// The number of rows of covers for this number of games.
pub(super) fn rows_for(games: usize, columns: usize) -> usize {
    games.div_ceil(columns.max(1))
}

/// The line below the title of a tile: the stores of the owned copies.
/// "What I have" shows no record that is only wished, thus a record with no
/// owned copy here left every store.
pub(super) fn tile_line(row: &LibraryRow) -> String {
    if row.owned_stores.is_empty() {
        "Not in a store".to_owned()
    } else {
        row.owned_stores.join(" · ")
    }
}

impl LibraryScreen {
    pub(super) fn render_wall(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut region = div()
            .id("library-wall-viewport")
            .debug_selector(|| "library-wall".to_owned())
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0();

        if self.visible.is_empty() {
            let total = self.summary.shown();
            let wishes = self.data.read(cx).wished_records();
            return region
                .child(empty_state(total, wishes, cx))
                .into_any_element();
        }

        // The frame measures the width of the wall. A new width that changes
        // the number of covers in a row draws the screen again, after this
        // frame and not during it.
        let measured = self.wall_width.clone();
        let screen = cx.entity_id();
        region = region.child(
            canvas(
                move |bounds, _, cx| {
                    let before = columns_for(measured.get());
                    measured.set(bounds.size.width);
                    if columns_for(bounds.size.width) != before {
                        cx.defer(move |cx| cx.notify(screen));
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        );

        let columns = columns_for(self.wall_width.get());
        region
            .child(
                uniform_list(
                    "library-wall-rows",
                    rows_for(self.visible.len(), columns),
                    cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                        range
                            .map(|line| this.render_wall_row(line, columns, cx))
                            .collect::<Vec<_>>()
                    }),
                )
                .track_scroll(self.wall_scroll.clone())
                .size_full(),
            )
            .into_any_element()
    }

    /// One row of covers. The last row is completed with empty places, so
    /// that its covers stay in the columns of the rows above.
    fn render_wall_row(&self, line: usize, columns: usize, cx: &mut Context<Self>) -> AnyElement {
        let start = line * columns;
        let mut row = div()
            .id(("wall-row", line))
            .debug_selector(move || format!("wall-row-{line}"))
            .flex()
            .items_start()
            .justify_between()
            .w_full()
            .h(px(TILE_HEIGHT + GAP));
        for index in start..start + columns {
            row = row.child(match self.visible_row(index, cx) {
                Some(game) => self.render_tile(index, &game, cx).into_any_element(),
                None => div().flex_none().w(px(WIDTH)).into_any_element(),
            });
        }
        row.into_any_element()
    }

    fn render_tile(&self, index: usize, game: &LibraryRow, cx: &mut Context<Self>) -> Div {
        let theme = theme(cx).clone();
        let colours = &theme.colours;
        let game_id = game.game_id;
        let checked = self.selection.contains(game_id);
        let open = self
            .opened
            .as_ref()
            .is_some_and(|opened| opened.game_id == game_id);
        // While there is a selection, the check boxes stay in view: if they
        // showed only when the pointer went over them, you would not see what
        // is selected.
        let selecting = !self.selection.is_empty();

        let mut cover = div()
            .relative()
            .w_full()
            .h(px(COVER_HEIGHT))
            .rounded(theme.radius_m)
            .overflow_hidden()
            .bg(colours.placeholder)
            .child(game_art(game, ArtworkSurface::Portrait, cx));
        if open {
            cover = cover.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .rounded(theme.radius_m)
                    .border_2()
                    .border_color(colours.text),
            );
        }
        if checked {
            let inset = if open { px(2.) } else { px(0.) };
            cover = cover.child(
                div()
                    .absolute()
                    .top(inset)
                    .left(inset)
                    .right(inset)
                    .bottom(inset)
                    .rounded(theme.radius_m)
                    .border_3()
                    .border_color(colours.accent),
            );
        }

        let below: AnyElement = if is_no_longer_in_store(game) {
            div()
                .flex()
                .child(gone_badge("Not in a store", cx))
                .into_any_element()
        } else {
            div()
                .text_size(T_XS)
                .text_color(colours.text_muted)
                .truncate()
                .child(tile_line(game))
                .into_any_element()
        };

        let tile = div()
            .id(("wall-open", index))
            .debug_selector(move || format!("wall-open-{index}"))
            .flex()
            .flex_col()
            .gap(E_1)
            .w_full()
            .cursor_pointer()
            .child(cover)
            .child(
                // Two lines and no more: the row has its size and a long
                // title cannot push the row below.
                div()
                    .text_size(T_S)
                    .line_height(relative(1.2))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colours.text)
                    .line_clamp(2)
                    .child(game.title.clone()),
            )
            .child(below)
            .on_click(cx.listener(move |this, _, window, cx| this.open(game_id, window, cx)));

        // The check box is a nuisance only when nobody uses it: it appears
        // when the pointer goes over the tile, when it is checked, or while
        // there is a selection.
        let check = div()
            .absolute()
            .top(E_2)
            .left(E_2)
            .when(!(checked || selecting), |check| {
                check
                    .opacity(0.)
                    .group_hover(TILE_GROUP, |style| style.opacity(1.))
            })
            .child(checkbox(
                ("wall-check", index),
                checked,
                "",
                cx,
                cx.listener(move |this, event: &ClickEvent, _, cx| {
                    // The click is for the box, not for the tile below it.
                    cx.stop_propagation();
                    this.mark(index, event.modifiers().shift, cx);
                }),
            ));

        // The status, in a corner and in its own colour, with a ring of the
        // page around it so that it reads over any cover.
        let dot = game.status.map(|status| {
            div()
                .absolute()
                .top(E_2)
                .right(E_2)
                .size(px(13.))
                .rounded_full()
                .border_2()
                .border_color(colours.background)
                .bg(status_colour(status, colours))
        });

        // The virtual list counts the rows with arithmetic: a tile that is
        // higher than its height does not move only its row, it moves all of
        // the rows below.
        div()
            .group(TILE_GROUP)
            .relative()
            .flex_none()
            .w(px(WIDTH))
            .h(px(TILE_HEIGHT))
            .overflow_hidden()
            .child(tile)
            .child(check)
            .children(dot)
    }
}
