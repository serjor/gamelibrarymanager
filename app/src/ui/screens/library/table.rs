//! The library as a table: dense, sortable and with multiple selection.
//!
//! It is virtual: only the rows in view are drawn, and all of the rows have
//! one height, thus the list is arithmetic and not measurement. The headers
//! are out of the list that scrolls, thus they stay at the top as a sticky
//! header did, and the two have the same columns.

use gpui::{
    AnyElement, App, ClickEvent, Context, Div, FontWeight, SharedString, div, prelude::*, px,
    uniform_list,
};
use time::OffsetDateTime;

use super::{LibraryScreen, empty_state, gone_badge, status_badge};
use crate::ui::kit::{checkbox, hint};
use crate::ui::theme::{E_1, E_2, E_3, T_M, T_XS, theme};
use crate::view::sort::SortField;

/// A fixed row height: the virtual list is arithmetic, not measurement.
const ROW_HEIGHT: f32 = 38.;

/// The column of the check box: 2.2rem.
const CHECK_WIDTH: f32 = 35.2;

/// The range in which this view operates: from 56rem up. Below that it
/// scrolls horizontally in its own box and does not move the remainder of the
/// screen. The eight columns with a fixed width are 40.7rem and the title
/// keeps the space that stays, thus below 56rem the title starts to be cut to
/// "Ba…" and the table becomes useless.
const TABLE_MIN: f32 = 896.;

/// The table keeps its own readable maximum: 96rem. The inspector has its
/// separate column, so opening a record does not move the table. A row wider
/// than this is also not readable: the title stays at one end and the year at
/// the other.
const TABLE_MAX: f32 = 1536.;

struct Column {
    field: SortField,
    /// `None` for the title, which takes the space that stays.
    width: Option<f32>,
    numeric: bool,
}

const COLUMNS: [Column; 8] = [
    Column {
        field: SortField::Title,
        width: None,
        numeric: false,
    },
    Column {
        field: SortField::Year,
        width: Some(72.),
        numeric: true,
    },
    Column {
        field: SortField::Genre,
        width: Some(112.),
        numeric: false,
    },
    Column {
        field: SortField::Stores,
        width: Some(104.),
        numeric: false,
    },
    Column {
        field: SortField::Hours,
        width: Some(80.),
        numeric: true,
    },
    Column {
        field: SortField::Last,
        width: Some(80.),
        numeric: true,
    },
    Column {
        field: SortField::Status,
        width: Some(104.),
        numeric: false,
    },
    Column {
        field: SortField::Rating,
        width: Some(64.),
        numeric: true,
    },
];

/// The name of a column, as its header writes it.
fn column_label(field: SortField) -> String {
    match field {
        SortField::Title => t!("library-column-title"),
        SortField::Year => t!("library-column-year"),
        SortField::Genre => t!("library-column-genre"),
        SortField::Stores => t!("library-column-stores"),
        SortField::Hours => t!("library-column-hours"),
        SortField::Last => t!("library-column-last"),
        SortField::Status => t!("library-column-status"),
        SortField::Rating => t!("library-column-rating"),
    }
}

/// The time played in a cell. Zero is a dash and not "not played": in a
/// column of numbers a phrase stands out more than the numbers.
pub(super) fn table_hours(minutes: i64) -> String {
    if minutes <= 0 {
        "—".to_owned()
    } else if minutes < 60 {
        t!("library-table-minutes", minutes = minutes)
    } else {
        t!("library-table-hours", hours = (minutes + 30) / 60)
    }
}

/// The year is sufficient to see whether a game has waited a long time, and
/// it uses four characters.
pub(super) fn last_year(epoch: Option<i64>) -> String {
    epoch
        .and_then(|seconds| OffsetDateTime::from_unix_timestamp(seconds).ok())
        .map_or_else(|| "—".to_owned(), |moment| moment.year().to_string())
}

/// A cell of the table, with its width.
fn cell(column: Option<&Column>) -> Div {
    let cell = div()
        .flex()
        .items_center()
        .h_full()
        .px(E_3)
        .overflow_hidden()
        .whitespace_nowrap();
    match column {
        None => cell.flex_none().w(px(CHECK_WIDTH)).px_0().justify_center(),
        Some(Column { width: None, .. }) => cell.flex_1().min_w_0(),
        Some(Column {
            width: Some(width),
            numeric,
            ..
        }) => cell
            .flex_none()
            .w(px(*width))
            .when(*numeric, |cell| cell.justify_end()),
    }
}

/// The text of a cell of numbers. You compare numbers vertically, thus they
/// go to the right and in the font of the figures.
fn number(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .font_family(theme(cx).font_mono.clone())
        .truncate()
        .child(text.into())
}

impl LibraryScreen {
    /// The table, or the card that says why it has no row, in the same
    /// region: a filter that hides every game for a moment does not take the
    /// region away.
    pub(super) fn render_table(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut region = div()
            .id("library-table-viewport")
            .debug_selector(|| "library-table".to_owned())
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_x_scroll();
        // The wheel moves the rows and not the box that scrolls to the side.
        region.style().restrict_scroll_to_axis = Some(true);

        if self.visible.is_empty() {
            let total = self.summary.shown();
            let wishes = self.data.read(cx).wished_records();
            return region
                .child(empty_state(total, wishes, cx))
                .into_any_element();
        }

        // The box of the columns has a minimum and no maximum: the rows set
        // the maximum, thus the space at the side still answers the wheel.
        region
            .child(
                div()
                    .flex()
                    .flex_col()
                    .size_full()
                    .min_w(px(TABLE_MIN))
                    .child(self.render_header(cx))
                    .child(
                        uniform_list(
                            "library-rows",
                            self.visible.len(),
                            cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                                range
                                    .map(|index| this.render_row(index, cx))
                                    .collect::<Vec<_>>()
                            }),
                        )
                        .track_scroll(self.table_scroll.clone())
                        .flex_1()
                        .min_h_0()
                        .w_full(),
                    ),
            )
            .into_any_element()
    }

    /// The headers are buttons that sort.
    fn render_header(&self, cx: &mut Context<Self>) -> Div {
        let theme = theme(cx).clone();
        let colours = &theme.colours;
        let hover = colours.surface_accent;
        let mut header = div()
            .flex()
            .flex_none()
            .w_full()
            .max_w(px(TABLE_MAX))
            .bg(colours.surface_sunken)
            .border_b_2()
            .border_color(colours.border_strong)
            .text_size(T_XS)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(colours.text_muted)
            .child(cell(None));
        for (index, column) in COLUMNS.iter().enumerate() {
            let field = column.field;
            let sorted = self.sort.field == field;
            let label = column_label(field).to_uppercase();
            let text = match (sorted, self.sort.desc) {
                (false, _) => label,
                (true, true) => format!("{label} ↓"),
                (true, false) => format!("{label} ↑"),
            };
            header = header.child(
                cell(Some(column))
                    .id(("library-sort", index))
                    .debug_selector(move || format!("library-sort-{index}"))
                    .py(E_2)
                    .cursor_pointer()
                    .hover(move |style| style.bg(hover))
                    .when(sorted, |cell| cell.text_color(colours.text))
                    .child(text)
                    .on_click(cx.listener(move |this, _, _, cx| this.sort_by(field, cx))),
            );
        }
        header
    }

    fn render_row(&self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        let frame = div()
            .id(("library-row", index))
            .debug_selector(move || format!("library-row-{index}"))
            .flex()
            .w_full()
            .h(px(ROW_HEIGHT));
        // The list is made before each draw, thus the position is good. A row
        // that is not there draws an empty row and does not stop the
        // application.
        let Some(row) = self.visible_row(index, cx) else {
            return frame.into_any_element();
        };
        let theme = theme(cx).clone();
        let colours = &theme.colours;
        let game_id = row.game_id;
        let checked = self.selection.contains(game_id);
        let open = self
            .opened
            .as_ref()
            .is_some_and(|opened| opened.game_id == game_id);
        let hover = colours.surface_accent;

        let stores: AnyElement = if !row.owned_stores.is_empty() {
            // The badges share a fixed column: they shrink as a group so
            // that two stores never go out of the cell.
            div()
                .flex()
                .min_w_0()
                .gap(E_1)
                .overflow_hidden()
                .children(row.owned_stores.iter().map(|store| {
                    div()
                        .min_w_0()
                        .px(E_1)
                        .rounded(theme.radius_s)
                        .border_1()
                        .border_color(colours.border)
                        .text_size(T_XS)
                        .text_color(colours.text_muted)
                        .truncate()
                        .child(store.clone())
                }))
                .into_any_element()
        } else {
            // "What I have" shows no record that is only wished: a record with
            // no owned copy here left every store.
            gone_badge(t!("library-not-in-a-store"), cx).into_any_element()
        };

        let status: AnyElement = match row.status {
            Some(status) => status_badge(status, cx).into_any_element(),
            None => hint("—", cx).into_any_element(),
        };

        let line = div()
            .relative()
            .flex()
            .w_full()
            .max_w(px(TABLE_MAX))
            .h_full()
            .border_b_1()
            .border_color(colours.border)
            .bg(if checked {
                colours.surface_selected
            } else {
                colours.surface_raised
            })
            .when(!checked, |line| line.hover(move |style| style.bg(hover)))
            .text_size(T_M)
            .text_color(colours.text)
            .child(cell(None).child(checkbox(
                ("library-check", index),
                checked,
                "",
                cx,
                cx.listener(move |this, event: &ClickEvent, _, cx| {
                    this.mark(index, event.modifiers().shift, cx);
                }),
            )))
            .child(
                cell(Some(&COLUMNS[0])).child(
                    div()
                        .id(("library-open", index))
                        .debug_selector(move || format!("library-open-{index}"))
                        .min_w_0()
                        .font_weight(FontWeight::SEMIBOLD)
                        .truncate()
                        .cursor_pointer()
                        .child(row.title.clone())
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open(game_id, window, cx);
                        })),
                ),
            )
            .child(
                cell(Some(&COLUMNS[1])).child(number(
                    row.release_year
                        .map_or_else(|| "—".to_owned(), |year| year.to_string()),
                    cx,
                )),
            )
            .child(
                cell(Some(&COLUMNS[2])).child(
                    div().truncate().child(
                        row.genres
                            .first()
                            .cloned()
                            .unwrap_or_else(|| "—".to_owned()),
                    ),
                ),
            )
            .child(cell(Some(&COLUMNS[3])).child(stores))
            .child(cell(Some(&COLUMNS[4])).child(number(table_hours(row.playtime_minutes), cx)))
            .child(cell(Some(&COLUMNS[5])).child(number(last_year(row.last_played_at), cx)))
            .child(cell(Some(&COLUMNS[6])).child(status))
            .child(
                cell(Some(&COLUMNS[7])).child(number(
                    row.rating
                        .map_or_else(|| "—".to_owned(), |rating| rating.to_string()),
                    cx,
                )),
            )
            // The row that the record shows, with a border as one row and not
            // as nine cells.
            .when(open, |line| {
                line.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .border_1()
                        .border_color(colours.accent),
                )
            });

        frame.child(line).into_any_element()
    }
}
