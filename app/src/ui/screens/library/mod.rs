//! The library: two ways to look at the same games, not two sets of games.
//!
//! The library has two presentations — a table and a wall of covers — and
//! **one state**. The filter, the sort, the selection and the open record live
//! in [`LibraryScreen`]. It applies the filter and the sort **one time** and
//! the view in use shows the result already calculated. A view does not
//! filter, it does not sort and it keeps nothing that the other view also
//! needs. See `docs/ui/one-state-for-the-two-view-modes.md`.
//!
//! The view mode lives here too. The screen entity stays while the user goes
//! to another tab, thus a return from "Review" finds the view that the user
//! left.

mod bulk;
mod selection;
mod table;
#[cfg(test)]
mod tests;
mod wall;

use std::cell::Cell;
use std::rc::Rc;

use domain::{GameId, PlayStatus};
use gpui::{
    AlignItems, App, Context, Div, Entity, FocusHandle, Focusable, FontWeight, KeyBinding, Pixels, Rgba,
    ScrollStrategy, SharedString, Subscription, UniformListScrollHandle, Window, actions, div,
    prelude::*, px,
};
use storage::repositories::LibraryRow;

use crate::ui::app::Escape;
use crate::ui::data::Data;
use crate::ui::kit::{InputEvent, Select, SelectEvent, SelectOption, TextInput, hint};
use crate::ui::screens::game_detail::{DetailEvent, GameDetail, Presentation};
use crate::ui::theme::{Colours, E_1, E_2, E_3, E_4, E_5, E_7, T_L, T_S, T_XS, theme};
use crate::view::filters::{
    Availability, Filters, StatusFilter, apply_filters, collect_genres, collect_stores,
};
use crate::view::sort::{Sort, SortField, sort_positions};
use crate::view::status::status_label;

use bulk::Bulk;
use selection::Selection;

actions!(library, [NextRecord, PreviousRecord]);

/// The keys of the library. ↑↓ go through the list while the record is open
/// beside the table.
///
/// A text field binds the same keys in its own context, which is deeper, thus
/// while you write a note ↑↓ move the cursor and not the game.
pub fn bind_keys(cx: &mut App) {
    let context = Some("Library");
    cx.bind_keys([
        KeyBinding::new("down", NextRecord, context),
        KeyBinding::new("up", PreviousRecord, context),
    ]);
}

/// The width of the window at which the inspector goes beside the table:
/// 96rem.
///
/// It is not a round number: it is the sum of what each piece needs to
/// operate. The table stops being usable below 56rem, the inspector is 22rem,
/// the gap is 1rem, the rail is 14rem, and the workspace uses 3rem of padding.
///
/// Below that width, the game record opens as a sheet. The other option — to
/// keep the inspector and let the table scroll horizontally beside it — cuts
/// the title to "Ba…" exactly when you compare records, which is when you most
/// need to read it.
///
/// It is the width of the window and not of the screen: what you must know is
/// whether the window is sufficient for the two pieces, and you know that
/// before you show either of them. With a measurement of the container you
/// would have to show the inspector to find that it did not fit.
pub const INSPECTOR_FITS: f32 = 1536.;

/// Two ways to look at the same games, not two sets of games.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Table,
    Wall,
}

/// The choices of the filter by status. "Not marked" is a question of its
/// own: it is not "any status", which is no filter.
const STATUS_FILTERS: [(&str, &str); 5] = [
    ("backlog", "Backlog"),
    ("playing", "Playing"),
    ("finished", "Finished"),
    ("abandoned", "Abandoned"),
    ("unset", "Not marked"),
];

fn status_filter_from(value: &str) -> Option<StatusFilter> {
    match value {
        "unset" => Some(StatusFilter::Unset),
        other => crate::ui::screens::game_detail::status_from_key(other).map(StatusFilter::Is),
    }
}

/// From the wall it is always a sheet: the inspector wastes the art, which is
/// the only thing that makes that view different. From the table, it is
/// beside the table while it fits.
pub(crate) fn presentation_for(view: View, window_width: Pixels) -> Presentation {
    if view == View::Wall || window_width < px(INSPECTOR_FITS) {
        Presentation::Sheet
    } else {
        Presentation::Inspector
    }
}

/// How many games the filters show, of how many.
fn filter_count(shown: usize, total: usize) -> String {
    if shown == total {
        format!("{total} games")
    } else {
        format!("{shown} of {total}")
    }
}

/// A click on the column that already sorts inverts the direction; a change
/// of column always starts with the ascending direction.
fn next_sort(current: Sort, field: SortField) -> Sort {
    Sort {
        field,
        desc: current.field == field && !current.desc,
    }
}

fn status_colour(status: PlayStatus, colours: &Colours) -> Rgba {
    match status {
        PlayStatus::Backlog => colours.status_backlog,
        PlayStatus::Playing => colours.status_playing,
        PlayStatus::Finished => colours.status_finished,
        PlayStatus::Abandoned => colours.status_abandoned,
    }
}

/// The shape of a status mark: small, with a border, on one line.
fn mark_shape(text: impl Into<SharedString>, colour: Rgba, border: Rgba, cx: &App) -> Div {
    div()
        .flex_none()
        .px(E_1)
        .rounded(theme(cx).radius_s)
        .border_1()
        .border_color(border)
        .text_size(T_XS)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(colour)
        .whitespace_nowrap()
        .overflow_hidden()
        .text_ellipsis()
        .child(text.into())
}

/// The status of a game, in its own colour.
pub fn status_badge(status: PlayStatus, cx: &App) -> Div {
    let colour = status_colour(status, &theme(cx).colours);
    mark_shape(status_label(status), colour, colour, cx)
}

/// The mark of a record that left every store. It has the shape of a status
/// and no colour of its own: it is a fact about the stores, not a state of
/// the game. See `docs/ui/record-with-no-live-copy.md`.
pub fn gone_badge(text: impl Into<SharedString>, cx: &App) -> Div {
    let colours = &theme(cx).colours;
    mark_shape(text, colours.text_muted, colours.border_strong, cx)
}

/// The card that says why the view has no game, and what to do next.
fn empty_state(total: usize, cx: &App) -> Div {
    let theme = theme(cx);
    let (title, text) = if total == 0 {
        (
            "Your library is empty",
            "Synchronise a store to bring your owned and wished-for games into this archive.",
        )
    } else {
        ("No games match this filter", "No game agrees with your filter.")
    };
    div()
        .debug_selector(|| "library-empty".to_owned())
        .flex()
        .flex_col()
        .flex_none()
        .justify_center()
        .gap(E_3)
        .w_full()
        .max_w(px(672.))
        .min_h(px(192.))
        .p(E_7)
        .rounded(theme.radius_l)
        .border_1()
        .border_color(theme.colours.border)
        .bg(theme.colours.surface_raised)
        .child(
            div()
                .text_size(T_L)
                .font_weight(FontWeight::BOLD)
                .text_color(theme.colours.text)
                .child(title),
        )
        .child(hint(text, cx))
        .when(total > 0, |card| {
            card.child(hint("Change or clear a filter to see more games.", cx))
        })
}

/// The record that is open, and the game that it shows.
struct Opened {
    game_id: GameId,
    detail: Entity<GameDetail>,
    _subscription: Subscription,
}

pub struct LibraryScreen {
    data: Entity<Data>,
    /// The revision of the data that the lists below were made from.
    seen_revision: Option<u64>,
    view: View,
    filters: Filters,
    sort: Sort,
    /// The rows that the filters show, in order, as positions in the rows of
    /// `seen_revision`. The two views show this list and no other.
    visible: Vec<usize>,
    stores: Vec<String>,
    genres: Vec<String>,
    selection: Selection,
    opened: Option<Opened>,
    search: Entity<TextInput>,
    store_select: Entity<Select>,
    availability_select: Entity<Select>,
    status_select: Entity<Select>,
    genre_select: Entity<Select>,
    bulk: Bulk,
    table_scroll: UniformListScrollHandle,
    wall_scroll: UniformListScrollHandle,
    /// The width of the wall as the last frame measured it. The number of
    /// covers in a row comes from it.
    wall_width: Rc<Cell<Pixels>>,
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl Focusable for LibraryScreen {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl LibraryScreen {
    pub fn new(data: Entity<Data>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| TextInput::new(cx).placeholder("Search in the library"));
        let store_select = cx.new(|_| Select::new(store_options(&[]), ""));
        let availability_select = cx.new(|_| {
            Select::new(
                vec![
                    SelectOption::new("", "All games"),
                    SelectOption::new("gone", "No longer in a store"),
                ],
                "",
            )
        });
        let status_select = cx.new(|_| {
            Select::new(
                std::iter::once(SelectOption::new("", "Any status"))
                    .chain(
                        STATUS_FILTERS
                            .iter()
                            .map(|(value, label)| SelectOption::new(*value, *label)),
                    )
                    .collect(),
                "",
            )
        });
        let genre_select = cx.new(|_| Select::new(genre_options(&[]), ""));

        let subscriptions = vec![
            cx.observe(&data, |this, _, cx| {
                this.sync(cx);
                cx.notify();
            }),
            cx.subscribe(&search, |this, search, event: &InputEvent, cx| {
                if *event == InputEvent::Changed {
                    let text = search.read(cx).text().to_owned();
                    this.change_filters(cx, |filters| filters.search = text);
                }
            }),
            cx.subscribe(&store_select, |this, _, event: &SelectEvent, cx| {
                let SelectEvent::Changed(value) = event;
                let store = (!value.is_empty()).then(|| value.to_string());
                this.change_filters(cx, |filters| filters.store = store);
            }),
            cx.subscribe(&availability_select, |this, _, event: &SelectEvent, cx| {
                let SelectEvent::Changed(value) = event;
                let availability = (value.as_ref() == "gone").then_some(Availability::Gone);
                this.change_filters(cx, |filters| filters.availability = availability);
            }),
            cx.subscribe(&status_select, |this, _, event: &SelectEvent, cx| {
                let SelectEvent::Changed(value) = event;
                let status = status_filter_from(value);
                this.change_filters(cx, |filters| filters.status = status);
            }),
            cx.subscribe(&genre_select, |this, _, event: &SelectEvent, cx| {
                let SelectEvent::Changed(value) = event;
                let genre = (!value.is_empty()).then(|| value.to_string());
                this.change_filters(cx, |filters| filters.genre = genre);
            }),
        ];

        // A first guess of the width of the wall, so that the first frame does
        // not draw one cover in each row: the window less the rail and the
        // padding of the workspace. The frame measures the true width.
        let guess = (window.viewport_size().width - px(272.)).max(px(0.));

        let mut this = Self {
            data,
            seen_revision: None,
            view: View::Table,
            filters: Filters::default(),
            sort: Sort::default(),
            visible: Vec::new(),
            stores: Vec::new(),
            genres: Vec::new(),
            selection: Selection::default(),
            opened: None,
            search,
            store_select,
            availability_select,
            status_select,
            genre_select,
            bulk: Bulk::new(cx),
            table_scroll: UniformListScrollHandle::new(),
            wall_scroll: UniformListScrollHandle::new(),
            wall_width: Rc::new(Cell::new(guess)),
            focus: cx.focus_handle(),
            _subscriptions: subscriptions,
        };
        this.sync(cx);
        this
    }

    pub fn view(&self) -> View {
        self.view
    }

    /// Makes the lists again if the rows changed. The lists hold positions,
    /// thus they are good for one revision only.
    fn sync(&mut self, cx: &mut Context<Self>) {
        let revision = self.data.read(cx).revision;
        if self.seen_revision == Some(revision) {
            return;
        }
        self.seen_revision = Some(revision);

        {
            let rows = &self.data.read(cx).rows;
            self.stores = collect_stores(rows);
            self.genres = collect_genres(rows);
        }
        let stores = store_options(&self.stores);
        self.store_select
            .update(cx, |select, cx| select.set_options(stores, cx));
        let genres = genre_options(&self.genres);
        self.genre_select
            .update(cx, |select, cx| select.set_options(genres, cx));

        self.refresh_visible(cx);

        // A record that is no longer in the library has nothing to show.
        if let Some(opened) = &self.opened
            && self.data.read(cx).row(opened.game_id).is_none()
        {
            self.opened = None;
        }
    }

    /// The filter and the sort are applied one time, here, and the two views
    /// show the result. That a change of view cannot change which games are in
    /// front of you is not a condition to test: there are not two places where
    /// they could become different.
    fn refresh_visible(&mut self, cx: &App) {
        let rows = &self.data.read(cx).rows;
        let mut visible = apply_filters(rows, &self.filters);
        sort_positions(rows, &mut visible, self.sort);
        self.visible = visible;
    }

    /// The games in front of the user, in order.
    fn shown_ids(&self, cx: &App) -> Vec<GameId> {
        let rows = &self.data.read(cx).rows;
        self.visible
            .iter()
            .filter_map(|&at| rows.get(at).map(|row| row.game_id))
            .collect()
    }

    /// The row at a position of the visible list, copied out: the art of a
    /// game wants the application, thus a row cannot stay borrowed from the
    /// data while it draws.
    fn visible_row(&self, index: usize, cx: &App) -> Option<LibraryRow> {
        let at = *self.visible.get(index)?;
        self.data.read(cx).rows.get(at).cloned()
    }

    /// A change of the filter empties the selection. Without that, the
    /// selected games stay there and you do not see them, and the bulk bar
    /// would write on games that are no longer on the screen. That is the
    /// kind of surprise that makes a user distrust a button that touches four
    /// hundred records.
    fn change_filters(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Filters)) {
        change(&mut self.filters);
        self.selection.clear();
        self.refresh_visible(cx);
        // A different list starts at its start.
        self.table_scroll.scroll_to_item(0, ScrollStrategy::Top);
        self.wall_scroll.scroll_to_item(0, ScrollStrategy::Top);
        cx.notify();
    }

    fn sort_by(&mut self, field: SortField, cx: &mut Context<Self>) {
        self.sort = next_sort(self.sort, field);
        self.refresh_visible(cx);
        cx.notify();
    }

    fn set_view(&mut self, view: View, cx: &mut Context<Self>) {
        if self.view != view {
            self.view = view;
            cx.notify();
        }
    }

    /// Marks or clears the game at `index` of the visible list: one at a
    /// click, a range with the shift key.
    fn mark(&mut self, index: usize, with_shift: bool, cx: &mut Context<Self>) {
        let shown = self.shown_ids(cx);
        self.selection.click(&shown, index, with_shift);
        cx.notify();
    }

    fn clear_selection(&mut self, cx: &mut Context<Self>) {
        self.selection.clear();
        cx.notify();
    }

    fn presentation(&self, window: &Window) -> Presentation {
        presentation_for(self.view, window.viewport_size().width)
    }

    /// Opens the record of a game. A different game gets a record of its own:
    /// the state of the form is made one time from the row, and what the user
    /// is writing must not go to the next game. The same game keeps its
    /// record.
    fn open(&mut self, game_id: GameId, window: &mut Window, cx: &mut Context<Self>) {
        if self
            .opened
            .as_ref()
            .is_some_and(|opened| opened.game_id == game_id)
        {
            return;
        }
        let presentation = self.presentation(window);
        let data = self.data.clone();
        let detail = cx.new(|cx| GameDetail::new(game_id, presentation, data, window, cx));
        let subscription = cx.subscribe_in(&detail, window, |this, _, event, window, cx| {
            match event {
                DetailEvent::Closed => this.close(window, cx),
            }
        });
        self.opened = Some(Opened {
            game_id,
            detail,
            _subscription: subscription,
        });
        if presentation == Presentation::Inspector {
            // The screen keeps the focus, thus ↑↓ and Escape reach it.
            window.focus(&self.focus);
        }
        self.scroll_to_opened(cx);
        cx.notify();
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(opened) = self.opened.take() else {
            return;
        };
        // The focus was in the record, which goes away: it comes back to the
        // screen, so that the keys still reach the library.
        if opened.detail.focus_handle(cx).contains_focused(window, cx) {
            window.focus(&self.focus);
        }
        cx.notify();
    }

    /// With ↑↓ the open row goes out of the visible part of the table as soon
    /// as you go down twenty games, and the inspector shows a game that is no
    /// longer on the screen. To bring the row into view is what makes the
    /// keyboard really go through the list.
    ///
    /// It is the same scroll as the virtual list: by the position of the row,
    /// with no measurement. A row that is already in view does not move.
    fn scroll_to_opened(&self, cx: &App) {
        let Some(opened) = &self.opened else { return };
        if let Some(index) = self
            .shown_ids(cx)
            .iter()
            .position(|&id| id == opened.game_id)
        {
            self.table_scroll.scroll_to_item(index, ScrollStrategy::Top);
        }
    }

    /// ↑↓ goes through the list and does not close the game record, which is
    /// the reason that the inspector exists: to compare games one at a time
    /// without you go back to the table to find the next one.
    ///
    /// The action is on the screen and not on the row because the table is
    /// virtual: at a change of game, the row that had the focus can stop being
    /// drawn.
    fn step(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(opened) = &self.opened else {
            cx.propagate();
            return;
        };
        if self.presentation(window) != Presentation::Inspector {
            cx.propagate();
            return;
        }
        let shown = self.shown_ids(cx);
        let Some(current) = shown.iter().position(|&id| id == opened.game_id) else {
            return;
        };
        // At the end it does not close and does not go to the other end: it
        // stays where it is.
        let next = if forward {
            current.checked_add(1)
        } else {
            current.checked_sub(1)
        };
        if let Some(index) = next.filter(|&index| index < shown.len()) {
            self.open(shown[index], window, cx);
        }
    }

    /// The filters and the buttons of the view mode.
    fn render_toolbar(&self, cx: &mut Context<Self>) -> Div {
        let theme = theme(cx).clone();
        let colours = &theme.colours;
        let field = |label: &'static str, select: &Entity<Select>| {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .flex_basis(px(120.))
                .min_w(px(120.))
                .gap(E_1)
                .child(filter_label(label, cx))
                .child(select.clone())
        };

        let filters = div()
            .flex()
            .flex_1()
            .flex_wrap()
            .gap(E_4)
            .min_w_0()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .flex_basis(px(240.))
                    .min_w(px(240.))
                    .justify_end()
                    .gap(E_1)
                    .child(filter_label("Search", cx))
                    .child(self.search.clone()),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .flex_grow()
                    .flex_basis(px(512.))
                    .min_w_0()
                    .items_end()
                    .gap(E_3)
                    .child(field("Store", &self.store_select))
                    .child(field("Availability", &self.availability_select))
                    .child(field("Status", &self.status_select))
                    .child(field("Genre", &self.genre_select)),
            )
            .child(
                align_end(div())
                    .debug_selector(|| "library-count".to_owned())
                    .flex_none()
                    .py(E_2)
                    .text_size(T_S)
                    .text_color(colours.text_muted)
                    .whitespace_nowrap()
                    .child(filter_count(
                        self.visible.len(),
                        self.data.read(cx).rows.len(),
                    )),
            );

        let view_button = |view: View, id: &'static str, label: &'static str| {
            let on = self.view == view;
            let hover = colours.surface_accent;
            div()
                .id(id)
                .flex()
                .items_center()
                .min_h(px(40.))
                .px(E_4)
                .py(E_2)
                .text_size(T_S)
                .cursor_pointer()
                .when(on, |button| {
                    button
                        .bg(colours.accent)
                        .text_color(colours.on_accent)
                        .font_weight(FontWeight::SEMIBOLD)
                })
                .when(!on, |button| {
                    button
                        .text_color(colours.text_muted)
                        .hover(move |style| style.bg(hover))
                })
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| this.set_view(view, cx)))
        };
        let views = align_end(div())
            .flex()
            .flex_none()
            .rounded(theme.radius_m)
            .border_1()
            .border_color(colours.border)
            .bg(colours.surface)
            .overflow_hidden()
            .child(view_button(View::Table, "view-table", "Table"))
            .child(view_button(View::Wall, "view-wall", "Covers"));

        div()
            .flex()
            .flex_none()
            .flex_wrap()
            .justify_between()
            .gap(E_4)
            .px(E_5)
            .py(E_4)
            .rounded(theme.radius_l)
            .border_1()
            .border_color(colours.border)
            .bg(colours.surface_sunken)
            .child(filters)
            .child(views)
    }
}

fn store_options(stores: &[String]) -> Vec<SelectOption> {
    std::iter::once(SelectOption::new("", "All of the stores"))
        .chain(
            stores
                .iter()
                .map(|store| SelectOption::new(store.clone(), store.clone())),
        )
        .collect()
}

fn genre_options(genres: &[String]) -> Vec<SelectOption> {
    std::iter::once(SelectOption::new("", "Any genre"))
        .chain(
            genres
                .iter()
                .map(|genre| SelectOption::new(genre.clone(), genre.clone())),
        )
        .collect()
}

/// A piece that goes to the end of the cross axis of its row, whatever the
/// row does with the others.
fn align_end(mut piece: Div) -> Div {
    piece.style().align_self = Some(AlignItems::FlexEnd);
    piece
}

/// The name of a filter, above its field.
fn filter_label(text: &'static str, cx: &App) -> Div {
    div()
        .text_size(T_XS)
        .font_weight(FontWeight::BOLD)
        .text_color(theme(cx).colours.text_muted)
        .child(text.to_uppercase())
}

impl Render for LibraryScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The data can change between the notice and the draw. The lists hold
        // positions, thus they are checked again here.
        self.sync(cx);

        let presentation = self.presentation(window);
        // A window that became narrow, or a change to the covers, changes the
        // container of the record and keeps the record: a note that is half
        // written must not go away.
        let detail = self.opened.as_ref().map(|opened| opened.detail.clone());
        if let Some(detail) = &detail
            && detail.read(cx).presentation() != presentation
        {
            detail.update(cx, |detail, cx| {
                detail.set_presentation(presentation, window, cx)
            });
        }

        let region = match self.view {
            View::Table => self.render_table(cx),
            View::Wall => self.render_wall(cx),
        };

        let main = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .child(region)
            .children(self.render_bulk(cx));

        // `stretch` and not `start`: with `start` the column of the list is the
        // size of the list and not the size that stays in the window, and then
        // `flex_1` on the region divides nothing. A piece that must not
        // stretch says so alone, which is what the inspector does.
        let mut body = div().flex().flex_1().min_h_0().gap(E_5);
        body.style().align_items = Some(AlignItems::Stretch);
        let body = body
            .child(main)
            .when_some(
                detail
                    .clone()
                    .filter(|_| presentation == Presentation::Inspector),
                |body, detail| {
                    body.child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_none()
                            .min_h_0()
                            .items_start()
                            .child(detail),
                    )
                },
            );

        div()
            .id("library")
            .key_context("Library")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Escape, window, cx| {
                if this.opened.is_some() {
                    this.close(window, cx);
                } else {
                    cx.propagate();
                }
            }))
            .on_action(
                cx.listener(|this, _: &NextRecord, window, cx| this.step(true, window, cx)),
            )
            .on_action(
                cx.listener(|this, _: &PreviousRecord, window, cx| this.step(false, window, cx)),
            )
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .gap(E_3)
            .child(self.render_toolbar(cx))
            .child(body)
            // The sheet covers all of the window, thus it is attached to the
            // screen and not to the row where the inspector lives.
            .when_some(
                detail.filter(|_| presentation == Presentation::Sheet),
                |root, detail| root.child(detail),
            )
    }
}
