//! The record of one game: the metadata, the stores that have the copy, and
//! the only data that the user writes.
//!
//! The save is explicit so that a note that is half written does not go away
//! when the panel closes.
//!
//! The state of the form is initialised one time, in [`GameDetail::new`], and
//! it does not synchronise with the row: the screen that opens a record makes
//! a new `GameDetail` when the game changes, thus nothing must copy the row to
//! the form a second time.
//!
//! There is only one call to `commands::set_user_state` in all of the file,
//! and that is the proof that the two presentations save through the same
//! path: there is no second place where one of them could start to validate
//! differently from the other.

use domain::{GameId, PlayStatus};
use gpui::{
    AnyElement, Context, Entity, EventEmitter, FocusHandle, Focusable, FontWeight, MouseButton,
    SharedString, Subscription, Window, anchored, deferred, div, point, prelude::*, px, relative,
};
use storage::repositories::LibraryRow;

use crate::commands;
use crate::ui::app::Escape;
use crate::ui::backend;
use crate::ui::data::{Data, store_name};
use crate::ui::game::{family_mark, game_art, luna_mark};
use crate::ui::kit::{
    self, Button, InputEvent, Select, SelectOption, TextInput, error_text, field_label, heading,
    hint,
};
use crate::ui::theme::{E_1, E_2, E_3, E_5, T_L, T_M, T_XS, theme};
use crate::view::artwork::ArtworkSurface;
use crate::view::filters::is_no_longer_in_store;
use crate::view::format::hours;
use crate::view::status::{STATUSES, status_label};
use crate::view::time_to_beat::{durations, format_duration, submissions_label};

/// Beside the table, or on top of the covers.
///
/// They are not two records: it is the same record with two ways to show it.
/// What changes is the container and the art; the form, the save and the
/// validation are the same objects in the same place.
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

/// The width of the inspector: 22rem. The library adds it to what the table
/// needs to decide whether the two fit.
pub const INSPECTOR_WIDTH: f32 = 352.;
/// The width of the sheet when the window permits it: 42rem.
const SHEET_WIDTH: f32 = 672.;
/// The height of the art in the two presentations: 15rem.
const ART_HEIGHT: f32 = 240.;
/// Seven lines of the summary at 14 px and a line height of 1.5. With a
/// height that is not a whole number of lines, the last line is cut in half,
/// and a line cut in half reads as broken text and not as text that continues
/// below.
const SYNOPSIS_HEIGHT: f32 = 147.;

/// The value of "Not marked" in the list of statuses.
const NOT_MARKED: &str = "";

/// The value that a status has in a list of choices.
pub(crate) const fn status_key(status: PlayStatus) -> &'static str {
    match status {
        PlayStatus::Backlog => "backlog",
        PlayStatus::Playing => "playing",
        PlayStatus::Finished => "finished",
        PlayStatus::Abandoned => "abandoned",
    }
}

/// The status behind a value of a list of choices. "Not marked", and a value
/// that is not a status, give `None`.
pub(crate) fn status_from_key(key: &str) -> Option<PlayStatus> {
    STATUSES
        .into_iter()
        .find(|&status| status_key(status) == key)
}

/// "Not marked" and then the four statuses: the choices of the record and of
/// the bulk bar.
pub(crate) fn status_options() -> Vec<SelectOption> {
    std::iter::once(SelectOption::new(NOT_MARKED, "Not marked"))
        .chain(
            STATUSES
                .into_iter()
                .map(|status| SelectOption::new(status_key(status), status_label(status))),
        )
        .collect()
}

/// The device of a wish that the user wrote: the model, or the family when
/// the user gave no model.
pub(crate) fn wish_devices(row: &LibraryRow) -> String {
    row.manual_wishes
        .iter()
        .map(|wish| {
            if wish.model.is_empty() {
                wish.family.as_str()
            } else {
                wish.model.as_str()
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The names of some stores, as the interface shows them.
pub(crate) fn store_names(stores: &[String], separator: &str) -> String {
    stores
        .iter()
        .map(|store| store_name(store))
        .collect::<Vec<_>>()
        .join(separator)
}

/// The first line below the title: the year, the time played and the genres.
fn facts_line(row: &LibraryRow) -> String {
    let mut line = match row.release_year {
        Some(year) => year.to_string(),
        None => "year unknown".to_owned(),
    };
    line.push_str(" · ");
    line.push_str(&hours(row.playtime_minutes));
    if !row.genres.is_empty() {
        line.push_str(" · ");
        line.push_str(&row.genres.join(", "));
    }
    line
}

/// Where the user has the game and where they want it. A record that left
/// every store does not use this line: it shows the mark "No longer in a
/// store".
fn stores_line(row: &LibraryRow) -> String {
    let mut line = if row.owned_stores.is_empty() {
        "You do not have it in a store".to_owned()
    } else {
        format!("Owned in: {}", store_names(&row.owned_stores, ", "))
    };
    if !row.wishlist_stores.is_empty() {
        line.push_str(" · Wished for in: ");
        line.push_str(&store_names(&row.wishlist_stores, ", "));
    }
    if !row.manual_wishes.is_empty() {
        line.push_str(" · Wanted for: ");
        line.push_str(&wish_devices(row));
    }
    line
}

/// What a field of a rating can hold: digits, and no more than the two that
/// "10" needs. It does what `type="number"` did in the browser.
fn rating_digits(text: &str) -> String {
    text.chars()
        .filter(char::is_ascii_digit)
        .take(2)
        .collect()
}

/// The rating that the field holds. An empty field is "no rating"; a number
/// out of the range from 1 to 10 is an error and is not saved.
fn rating_from_text(text: &str) -> Result<Option<u8>, &'static str> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    match text.parse::<u8>() {
        Ok(rating @ 1..=10) => Ok(Some(rating)),
        _ => Err("The rating is a number from 1 to 10."),
    }
}

/// The notes as they are saved: with no space at the ends, and absent when
/// nothing stays.
fn notes_to_save(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

pub struct GameDetail {
    data: Entity<Data>,
    game_id: GameId,
    presentation: Presentation,
    status: Entity<Select>,
    rating: Entity<TextInput>,
    notes: Entity<TextInput>,
    busy: bool,
    error: Option<String>,
    /// Why IGDB did not give the time to beat when the record opened.
    time_error: Option<String>,
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<DetailEvent> for GameDetail {}

impl Focusable for GameDetail {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl GameDetail {
    pub fn new(
        game_id: GameId,
        presentation: Presentation,
        data: Entity<Data>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (status, rating, notes) = match data.read(cx).row(game_id) {
            Some(row) => (
                row.status.map_or(NOT_MARKED, status_key),
                row.rating.map(|rating| rating.to_string()).unwrap_or_default(),
                row.notes.clone().unwrap_or_default(),
            ),
            None => (NOT_MARKED, String::new(), String::new()),
        };
        let status = cx.new(|_| Select::new(status_options(), status));
        let rating = cx.new(|cx| TextInput::new(cx).with_text(rating));
        let notes = cx.new(|cx| TextInput::new(cx).multiline().with_text(notes));

        let subscriptions = vec![
            // The record shows the row, and the row changes below it: a save,
            // or the answer of IGDB.
            cx.observe(&data, |_, _, cx| cx.notify()),
            cx.subscribe(&rating, |_, rating, event, cx| {
                if *event != InputEvent::Changed {
                    return;
                }
                let digits = rating_digits(rating.read(cx).text());
                if digits != rating.read(cx).text() {
                    rating.update(cx, |rating, cx| rating.set_text(digits, cx));
                }
            }),
        ];

        let focus = cx.focus_handle();
        // The sheet is a modal: it takes the focus when it opens, thus Escape
        // reaches it and the keys do not go to what it covers.
        if presentation == Presentation::Sheet {
            window.focus(&focus);
        }

        // The time to beat moves as players answer, thus the record asks IGDB
        // again each time it opens. What the cache has shows at once and the
        // answer replaces it; a record with no IGDB identity gets `None` back
        // and nothing changes. If the record closed before the answer, the
        // answer goes to nobody.
        let id = game_id.as_uuid().to_string();
        backend::run(
            cx,
            move |state| async move { commands::refresh_time_to_beat(&state, id).await },
            |this, result, cx| match result {
                Ok(Some(fresh)) => this
                    .data
                    .update(cx, |data, cx| data.patch_rows(vec![fresh], cx)),
                Ok(None) => {}
                Err(error) => {
                    this.time_error = Some(error.to_string());
                    cx.notify();
                }
            },
        );

        Self {
            data,
            game_id,
            presentation,
            status,
            rating,
            notes,
            busy: false,
            error: None,
            time_error: None,
            focus,
            _subscriptions: subscriptions,
        }
    }

    pub fn game_id(&self) -> GameId {
        self.game_id
    }

    pub fn presentation(&self) -> Presentation {
        self.presentation
    }

    /// Changes the container and keeps the form: a window that became narrow
    /// must not delete a note that is half written.
    pub fn set_presentation(
        &mut self,
        presentation: Presentation,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.presentation == presentation {
            return;
        }
        self.presentation = presentation;
        if presentation == Presentation::Sheet {
            window.focus(&self.focus);
        }
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        cx.emit(DetailEvent::Closed);
    }

    /// What the form holds, as the save writes it.
    fn form(&self, cx: &gpui::App) -> Result<FormState, &'static str> {
        Ok(FormState {
            status: status_from_key(self.status.read(cx).value()),
            rating: rating_from_text(self.rating.read(cx).text())?,
            notes: notes_to_save(self.notes.read(cx).text()),
        })
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let form = match self.form(cx) {
            Ok(form) => form,
            Err(reason) => {
                self.error = Some(reason.to_owned());
                cx.notify();
                return;
            }
        };
        self.busy = true;
        self.error = None;
        cx.notify();

        let id = self.game_id.as_uuid().to_string();
        backend::run(
            cx,
            move |state| async move {
                commands::set_user_state(&state, id, form.status, form.rating, form.notes).await
            },
            |this, result, cx| {
                this.busy = false;
                match result {
                    // The row that the save gave back, so that nobody asks
                    // for the library.
                    Ok(saved) => this
                        .data
                        .update(cx, |data, cx| data.patch_rows(vec![saved], cx)),
                    Err(error) => this.error = Some(error.to_string()),
                }
                cx.notify();
            },
        );
    }

    /// The record itself, which the two presentations put in their container.
    fn card(&self, row: &LibraryRow, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let theme = theme(cx).clone();
        let colours = &theme.colours;
        let mut card: Vec<AnyElement> = Vec::new();

        card.push(
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap(E_3)
                .child(
                    heading(row.title.clone(), cx)
                        .flex_1()
                        .min_w_0()
                        .debug_selector(|| "record-title".to_owned()),
                )
                .child(
                    Button::new("close-record", "close")
                        .link()
                        .on_click(cx.listener(|this, _, _, cx| this.close(cx))),
                )
                .into_any_element(),
        );

        card.push(hint(facts_line(row), cx).into_any_element());

        card.push(if is_no_longer_in_store(row) {
            div()
                .flex()
                .child(crate::ui::screens::library::gone_badge(
                    "No longer in a store",
                    cx,
                ))
                .into_any_element()
        } else {
            hint(stores_line(row), cx).into_any_element()
        });

        // Before the purchase and before the status: you can play it today
        // with Prime, or a member of your Steam family can lend it. Nothing
        // appears when neither is true.
        let marks: Vec<AnyElement> = [
            luna_mark("record-luna", row, &self.data, cx),
            family_mark("record-family", row, &self.data, cx),
        ]
        .into_iter()
        .flatten()
        .collect();
        if !marks.is_empty() {
            card.push(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(E_1)
                    .mt(E_1)
                    .children(marks)
                    .into_any_element(),
            );
        }

        // The summary comes from IGDB, thus it is absent exactly in the
        // records that came from the title of the store. To say that is
        // better than an empty space with no words: it is the same promise as
        // the message in the header.
        card.push(match row.summary.as_deref().filter(|text| !text.is_empty()) {
            Some(summary) => {
                let text = div()
                    .text_size(T_M)
                    .line_height(relative(1.5))
                    .text_color(colours.text)
                    .child(SharedString::from(summary.to_owned()));
                match self.presentation {
                    // In the inspector the summary must not take the space of
                    // the form when it is long: the text keeps its height and
                    // scrolls inside.
                    Presentation::Inspector => div()
                        .id("synopsis")
                        .flex_none()
                        .max_h(px(SYNOPSIS_HEIGHT))
                        .overflow_y_scroll()
                        .child(text)
                        .into_any_element(),
                    Presentation::Sheet => text.into_any_element(),
                }
            }
            None => hint(
                "No summary: the record was made with the title of the store.",
                cx,
            )
            .into_any_element(),
        });

        // The answer to "does it fit in my week", before the status that the
        // user is about to change. Absent when IGDB has no durations: an
        // empty block of dashes would say less than no block.
        match &row.time_to_beat {
            Some(time) => {
                let mut figures = div().flex().flex_wrap().gap(E_3);
                for (label, seconds) in durations(time) {
                    figures = figures.child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .flex_basis(px(88.))
                            .px(E_3)
                            .py(E_2)
                            .rounded(theme.radius_m)
                            .border_1()
                            .border_color(colours.border)
                            .bg(colours.surface_sunken)
                            .child(
                                div()
                                    .text_size(T_L)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(colours.text)
                                    .child(format_duration(seconds)),
                            )
                            .child(
                                div()
                                    .text_size(T_XS)
                                    .text_color(colours.text_muted)
                                    .child(label),
                            ),
                    );
                }
                let mut section = div()
                    .flex()
                    .flex_col()
                    .gap(E_2)
                    .debug_selector(|| "record-time-to-beat".to_owned())
                    .child(
                        div()
                            .text_size(T_M)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(colours.text)
                            .child("Time to beat"),
                    )
                    .child(figures)
                    .child(hint(submissions_label(time), cx));
                if let Some(reason) = &self.time_error {
                    section = section.child(hint(
                        format!(
                            "IGDB did not answer ({reason}): these are the last figures kept."
                        ),
                        cx,
                    ));
                }
                card.push(section.into_any_element());
            }
            None => {
                if let Some(reason) = &self.time_error {
                    card.push(
                        hint(
                            format!("No time to beat: IGDB did not answer ({reason})."),
                            cx,
                        )
                        .into_any_element(),
                    );
                }
            }
        }

        card.push(field_label("Status", cx).into_any_element());
        card.push(self.status.clone().into_any_element());
        card.push(field_label("Rating (1-10)", cx).into_any_element());
        card.push(self.rating.clone().into_any_element());
        card.push(field_label("Notes", cx).into_any_element());
        card.push(self.notes.clone().into_any_element());

        if let Some(error) = &self.error {
            card.push(error_text(error.clone(), cx).into_any_element());
        }

        card.push(
            Button::new("save-record", if self.busy { "Saving…" } else { "Save" })
                .disabled(self.busy)
                .on_click(cx.listener(|this, _, _, cx| this.save(cx)))
                .into_any_element(),
        );
        card
    }
}

/// What the form holds when the user saves.
struct FormState {
    status: Option<PlayStatus>,
    rating: Option<u8>,
    notes: Option<String>,
}

impl Render for GameDetail {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // A record that the library no longer has shows nothing: the screen
        // that opened it closes it when it sees the same change.
        let Some(row) = self.data.read(cx).row(self.game_id).cloned() else {
            return div().into_any_element();
        };
        let theme = theme(cx).clone();
        let colours = &theme.colours;
        let card = self.card(&row, cx);

        match self.presentation {
            // It does not stretch with the table: it takes the height of its
            // content, and it is the record that scrolls inside when the
            // window is lower than the form.
            Presentation::Inspector => div()
                .id("record")
                .debug_selector(|| "record-inspector".to_owned())
                .track_focus(&self.focus)
                .flex()
                .flex_col()
                .flex_none()
                .gap(E_2)
                .w(px(INSPECTOR_WIDTH))
                .max_h_full()
                .overflow_y_scroll()
                .p(E_5)
                .rounded(theme.radius_l)
                .border_1()
                .border_color(colours.border)
                .bg(colours.surface_raised)
                .child(
                    div()
                        .flex_none()
                        .w_full()
                        .h(px(ART_HEIGHT))
                        .child(game_art(&row, ArtworkSurface::Portrait, cx)),
                )
                .children(card)
                .into_any_element(),
            // The sheet covers all of the window and not only the screen that
            // opened it, thus it is anchored to the corner of the window and
            // takes the size of the window. `kit::modal` fills its parent,
            // and the parent of a record is one screen.
            Presentation::Sheet => {
                let size = window.viewport_size();
                let scrim = div()
                    .id("record-sheet")
                    .debug_selector(|| "record-sheet".to_owned())
                    .track_focus(&self.focus)
                    .on_action(cx.listener(|this, _: &Escape, _, cx| this.close(cx)))
                    .w(size.width)
                    .h(size.height)
                    .flex()
                    .items_center()
                    .justify_center()
                    .p(E_5)
                    .bg(colours.scrim)
                    .occlude()
                    // A click out of the box closes the record, and a click
                    // inside the box does not reach the scrim.
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| this.close(cx)),
                    )
                    .child(
                        div()
                            .id("record-sheet-box")
                            .flex()
                            .flex_col()
                            .w(px(SHEET_WIDTH))
                            .max_w_full()
                            .max_h_full()
                            .overflow_y_scroll()
                            .rounded(theme.radius_l)
                            .border_1()
                            .border_color(colours.border)
                            .bg(colours.surface_raised)
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            // Wide and from the store, which is what the
                            // sheet has and the inspector does not: the Steam
                            // header or the GOG logo, cut to the same box so
                            // that the record always starts at the same
                            // height. Decoration: the title is immediately
                            // below.
                            .child(
                                div()
                                    .flex_none()
                                    .w_full()
                                    .h(px(ART_HEIGHT))
                                    .child(game_art(&row, ArtworkSurface::Wide, cx)),
                            )
                            .child(div().flex().flex_col().gap(E_2).p(E_5).children(card)),
                    );
                deferred(anchored().position(point(px(0.), px(0.))).child(scrim))
                    .with_priority(1)
                    .into_any_element()
            }
        }
    }
}

// `kit` is used for its items above; this keeps the path in one place for the
// tests below.
#[allow(unused_imports)]
use kit as _;

#[cfg(test)]
mod tests {
    use domain::{PlatformFamily, TimeToBeat};
    use gpui::{TestAppContext, VisualTestContext};

    use super::*;
    use crate::ui::testing::{draw, init};
    use crate::view::fixtures::{manual_wish, row, wished};

    #[test]
    fn each_status_has_a_key_and_the_key_gives_the_status_back() {
        for status in STATUSES {
            assert_eq!(status_from_key(status_key(status)), Some(status));
        }
        assert_eq!(status_from_key(NOT_MARKED), None);
        assert_eq!(status_from_key("unset"), None);
        let options = status_options();
        assert_eq!(options.len(), 5);
        assert_eq!(options[0].label.as_ref(), "Not marked");
    }

    #[test]
    fn the_rating_field_keeps_only_two_digits() {
        assert_eq!(rating_digits("1a0"), "10");
        assert_eq!(rating_digits("-7.5"), "75");
        assert_eq!(rating_digits("1234"), "12");
        assert_eq!(rating_digits(""), "");
    }

    #[test]
    fn an_empty_rating_is_no_rating_and_a_rating_out_of_range_is_not_saved() {
        assert_eq!(rating_from_text(""), Ok(None));
        assert_eq!(rating_from_text(" 7 "), Ok(Some(7)));
        assert_eq!(rating_from_text("10"), Ok(Some(10)));
        assert!(rating_from_text("0").is_err());
        assert!(rating_from_text("11").is_err());
    }

    #[test]
    fn notes_with_only_spaces_are_saved_as_no_notes() {
        assert_eq!(notes_to_save("  \n "), None);
        assert_eq!(notes_to_save("  good \n"), Some("good".to_owned()));
    }

    #[test]
    fn the_lines_below_the_title_say_what_the_row_knows() {
        let mut game = row("Prey");
        assert_eq!(facts_line(&game), "year unknown · not played");
        game.release_year = Some(2017);
        game.playtime_minutes = 45;
        game.genres = vec!["Shooter".to_owned(), "RPG".to_owned()];
        assert_eq!(facts_line(&game), "2017 · 45 min · Shooter, RPG");

        game.owned_stores = vec!["steam".to_owned(), "gog".to_owned()];
        assert_eq!(stores_line(&game), "Owned in: Steam, GOG");

        let mut wish = wished("Silksong");
        assert_eq!(
            stores_line(&wish),
            "You do not have it in a store · Wished for in: Steam"
        );
        wish.manual_wishes = vec![
            manual_wish(&wish, PlatformFamily::Nintendo, "Switch 2"),
            manual_wish(&wish, PlatformFamily::Pc, ""),
        ];
        assert_eq!(
            stores_line(&wish),
            "You do not have it in a store · Wished for in: Steam · Wanted for: Switch 2, pc"
        );
    }

    fn data_with(cx: &mut TestAppContext, rows: Vec<LibraryRow>) -> Entity<Data> {
        cx.new(|_| Data {
            rows,
            revision: 1,
            ..Data::default()
        })
    }

    #[gpui::test]
    fn the_form_starts_from_the_row_and_a_later_change_of_the_row_does_not_touch_it(
        cx: &mut TestAppContext,
    ) {
        let _dir = init(cx);
        let mut game = row("Prey");
        game.status = Some(PlayStatus::Playing);
        game.rating = Some(8);
        game.notes = Some("the mimic".to_owned());
        game.time_to_beat = Some(TimeToBeat {
            hastily: Some(3600 * 16),
            normally: None,
            completely: None,
            submissions: 2,
        });
        let id = game.game_id;
        let data = data_with(cx, vec![game.clone()]);

        let window = cx.add_window({
            let data = data.clone();
            move |window, cx| GameDetail::new(id, Presentation::Inspector, data, window, cx)
        });
        let detail = window.root(cx).expect("the record");
        draw(cx, window.into());

        detail.read_with(cx, |detail, cx| {
            let form = detail.form(cx).expect("a form that can be saved");
            assert_eq!(form.status, Some(PlayStatus::Playing));
            assert_eq!(form.rating, Some(8));
            assert_eq!(form.notes.as_deref(), Some("the mimic"));
        });

        // The answer of IGDB, or a bulk save, changes the row below the form.
        game.status = Some(PlayStatus::Finished);
        game.notes = None;
        data.update(cx, |data, cx| data.patch_rows(vec![game], cx));
        draw(cx, window.into());
        detail.read_with(cx, |detail, cx| {
            let form = detail.form(cx).expect("a form that can be saved");
            assert_eq!(form.status, Some(PlayStatus::Playing));
            assert_eq!(form.notes.as_deref(), Some("the mimic"));
        });

        let mut cx = VisualTestContext::from_window(window.into(), cx);
        assert!(cx.debug_bounds("record-inspector").is_some());
        assert!(cx.debug_bounds("record-time-to-beat").is_some());
        assert!(cx.debug_bounds("record-sheet").is_none());
    }

    #[gpui::test]
    fn the_sheet_covers_all_of_the_window_and_closes(cx: &mut TestAppContext) {
        let _dir = init(cx);
        // No store cover and no summary: the sheet still opens.
        let game = row("Prey");
        let id = game.game_id;
        let data = data_with(cx, vec![game]);

        let window = cx.add_window(move |window, cx| {
            GameDetail::new(id, Presentation::Sheet, data, window, cx)
        });
        let detail = window.root(cx).expect("the record");
        let closed = std::rc::Rc::new(std::cell::Cell::new(0));
        let _subscription = cx.update({
            let closed = closed.clone();
            let detail = detail.clone();
            move |cx| {
                cx.subscribe(&detail, move |_, event, _| {
                    assert_eq!(*event, DetailEvent::Closed);
                    closed.set(closed.get() + 1);
                })
            }
        });
        draw(cx, window.into());

        let mut cx = VisualTestContext::from_window(window.into(), cx);
        let viewport = cx.update(|window, _| window.viewport_size());
        let sheet = cx.debug_bounds("record-sheet").expect("the sheet");
        assert_eq!(sheet.size, viewport);
        assert!(cx.debug_bounds("record-inspector").is_none());
        assert!(cx.debug_bounds("record-time-to-beat").is_none());

        detail.update(&mut cx, |detail, cx| detail.close(cx));
        cx.run_until_parked();
        assert_eq!(closed.get(), 1);
    }
}
