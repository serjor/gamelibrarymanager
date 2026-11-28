//! The form that adds a wish by hand: a game, and the device that you want it
//! for.
//!
//! The game comes from one of three places. A record of the library keeps its
//! notes and its status; a game of IGDB comes with its cover and its data; a
//! new title is only a title, for the game that IGDB does not have.

use domain::{Candidate, PlatformFamily};
use gpui::{
    AnyElement, App, ClickEvent, Context, Div, ElementId, Entity, EventEmitter, FocusHandle,
    Focusable, SharedString, Stateful, Subscription, Window, div, prelude::*, px,
};
use serde_json::json;
use storage::repositories::LibraryRow;

use super::{family_from, family_options};
use crate::commands::manual_wish::{AddWishInput, add_manual_wish, search_manual_wish_games};
use crate::ui::app::Escape;
use crate::ui::backend;
use crate::ui::data::{Data, change_wish};
use crate::ui::kit::{
    Button, InputEvent, Select, SelectEvent, SelectOption, TextInput, error_text, field_label,
    heading, hint,
};
use crate::ui::language::ActiveLanguage;
use crate::ui::theme::{E_2, E_3, E_4, E_5, T_M, theme};
use crate::view::text::{contains_folded, fold};

/// How many records the list of the library shows. The search narrows it: a
/// list of four thousand titles is not a list that a person reads.
const MATCHES: usize = 30;

/// The longest title and the longest model that the use case accepts. The
/// fields stop there, as `maxLength` did.
const TITLE_MAX: usize = 200;
pub(super) const MODEL_MAX: usize = 80;

/// The width of the form: 42rem.
const FORM_WIDTH: f32 = 672.;

/// Where the game of the wish comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Source {
    /// A record that the library already has.
    Existing,
    /// A game that the user finds in IGDB.
    Igdb,
    /// A title that the user writes.
    Title,
}

/// The game that the form asks the use case to add the wish to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Target {
    Existing { game_id: String },
    Igdb { igdb_id: i64 },
    Title { title: String },
}

/// What the form tells the screen that opened it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormEvent {
    /// The wish was added, or the user closed the form.
    Closed,
}

/// The target that the state of the form gives, or `None` if the user did not
/// choose a game or write a title yet.
pub(super) fn target_of(
    source: Source,
    selected_game: &str,
    selected_igdb: Option<i64>,
    query: &str,
) -> Option<Target> {
    match source {
        Source::Existing => (!selected_game.is_empty()).then(|| Target::Existing {
            game_id: selected_game.to_owned(),
        }),
        Source::Igdb => selected_igdb.map(|igdb_id| Target::Igdb { igdb_id }),
        Source::Title => {
            let title = query.trim();
            (!title.is_empty()).then(|| Target::Title {
                title: title.to_owned(),
            })
        }
    }
}

/// The input of the use case. Its fields are private and it only reads JSON,
/// thus the form writes the JSON that the old interface sent.
pub(super) fn wish_input(
    target: &Target,
    family: PlatformFamily,
    model: &str,
) -> Result<AddWishInput, serde_json::Error> {
    let target = match target {
        Target::Existing { game_id } => json!({ "kind": "existing", "game_id": game_id }),
        Target::Igdb { igdb_id } => json!({ "kind": "igdb", "igdb_id": igdb_id }),
        Target::Title { title } => json!({ "kind": "title", "title": title }),
    };
    serde_json::from_value(json!({
        "target": target,
        "family": family.as_str(),
        "model": model,
    }))
}

/// The example that the field of the model shows for each family.
/// The examples are names of products, thus only "Other" is translated.
pub(super) fn model_placeholder(family: PlatformFamily) -> String {
    match family {
        PlatformFamily::Playstation => "PS5".to_owned(),
        PlatformFamily::Nintendo => "Switch".to_owned(),
        PlatformFamily::Xbox => "Series X".to_owned(),
        PlatformFamily::Pc => "PC".to_owned(),
        PlatformFamily::Other => t!("wishlist-form-model-placeholder-other"),
    }
}

/// The label of the field of the model. Only "Other" needs a model: the other
/// families have a name without one.
pub(super) fn model_label(family: PlatformFamily) -> String {
    if family == PlatformFamily::Other {
        t!("wishlist-form-model-required")
    } else {
        t!("wishlist-form-model-optional")
    }
}

/// The text of one result of IGDB: the name, and the year when IGDB has it.
pub(super) fn candidate_label(candidate: &Candidate) -> String {
    match candidate.release_year {
        Some(year) => format!("{} ({year})", candidate.name),
        None => candidate.name.clone(),
    }
}

/// The records whose title has the query, as choices: at most [`MATCHES`], in
/// the order of the library, after the choice that selects nothing.
pub(super) fn game_options(rows: &[LibraryRow], query: &str) -> Vec<SelectOption> {
    let needle = fold(query.trim());
    std::iter::once(SelectOption::new("", t!("wishlist-form-choose-game")))
        .chain(
            rows.iter()
                .filter(|row| contains_folded(&row.title, &needle))
                .take(MATCHES)
                .map(|row| SelectOption::new(row.game_id.as_uuid().to_string(), row.title.clone())),
        )
        .collect()
}

/// The first `max` characters of the text, or `None` if it is not longer.
pub(super) fn cut_to(text: &str, max: usize) -> Option<String> {
    (text.chars().count() > max).then(|| text.chars().take(max).collect())
}

pub struct ManualWishForm {
    data: Entity<Data>,
    source: Source,
    /// One text for the three sources, as before: what you wrote to search the
    /// library is still there when you change to "New title".
    query: Entity<TextInput>,
    game: Entity<Select>,
    selected_igdb: Option<i64>,
    candidates: Vec<Candidate>,
    family: PlatformFamily,
    family_select: Entity<Select>,
    model: Entity<TextInput>,
    busy: bool,
    error: Option<String>,
    /// The revision of the data that the list of the library was made from.
    seen_revision: u64,
    /// The fields are made again when their placeholder changes, and the
    /// subscription of the old field goes with it.
    query_subscription: Subscription,
    model_subscription: Subscription,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<FormEvent> for ManualWishForm {}

impl ManualWishForm {
    pub fn new(data: Entity<Data>, cx: &mut Context<Self>) -> Self {
        let (source, options, revision) = {
            let data = data.read(cx);
            let source = if data.rows.is_empty() {
                Source::Title
            } else {
                Source::Existing
            };
            (source, game_options(&data.rows, ""), data.revision)
        };
        let (query, query_subscription) = Self::query_field(source, "", cx);
        let family = PlatformFamily::Pc;
        let (model, model_subscription) = Self::model_field(family, "", cx);
        let game = cx.new(|_| Select::new(options, "").named("wish-game"));
        let family_select =
            cx.new(|_| Select::new(family_options(), family.as_str()).named("wish-family"));

        let subscriptions = vec![
            cx.subscribe(&game, |_, _, _: &SelectEvent, cx| cx.notify()),
            cx.subscribe(&family_select, |this, _, event: &SelectEvent, cx| {
                let SelectEvent::Changed(value) = event;
                this.set_family(family_from(value), cx);
            }),
            cx.observe_global::<ActiveLanguage>(|this, cx| this.relabel(cx)),
            // A synchronisation can end while the form is open, and the list
            // of the library must show the records of this moment.
            cx.observe(&data, |this, data, cx| {
                if data.read(cx).revision != this.seen_revision {
                    this.refresh_matches(cx);
                }
                cx.notify();
            }),
        ];

        Self {
            data,
            source,
            query,
            game,
            selected_igdb: None,
            candidates: Vec::new(),
            family,
            family_select,
            model,
            busy: false,
            error: None,
            seen_revision: revision,
            query_subscription,
            model_subscription,
            _subscriptions: subscriptions,
        }
    }

    /// Puts the cursor in the first field, so that the user can write at once
    /// and Escape reaches the form.
    pub fn focus_first(&self, window: &mut Window, cx: &App) {
        window.focus(&self.query.focus_handle(cx));
    }

    fn query_field(
        source: Source,
        text: &str,
        cx: &mut Context<Self>,
    ) -> (Entity<TextInput>, Subscription) {
        let placeholder = if source == Source::Existing {
            t!("wishlist-search-placeholder")
        } else {
            String::new()
        };
        let text = text.to_owned();
        let field = cx.new(|cx| {
            TextInput::new(cx)
                .placeholder(placeholder)
                .with_text(text)
                .named("wish-query")
        });
        let subscription = cx.subscribe(&field, |this, _, event: &InputEvent, cx| match event {
            InputEvent::Changed => this.query_changed(cx),
            InputEvent::Submitted => this.query_submitted(cx),
            InputEvent::Up | InputEvent::Down => {}
        });
        (field, subscription)
    }

    fn model_field(
        family: PlatformFamily,
        text: &str,
        cx: &mut Context<Self>,
    ) -> (Entity<TextInput>, Subscription) {
        let text = text.to_owned();
        let field = cx.new(|cx| {
            TextInput::new(cx)
                .placeholder(model_placeholder(family))
                .with_text(text)
                .named("wish-model")
        });
        let subscription =
            cx.subscribe(&field, |this, field, event: &InputEvent, cx| match event {
                InputEvent::Changed => {
                    let cut = cut_to(field.read(cx).text(), MODEL_MAX);
                    if let Some(cut) = cut {
                        field.update(cx, |field, cx| field.set_text(cut, cx));
                    }
                    cx.notify();
                }
                InputEvent::Submitted => this.submit(cx),
                InputEvent::Up | InputEvent::Down => {}
            });
        (field, subscription)
    }

    /// The text that the form keeps in its state, in the active language: the
    /// choices of the two lists and the placeholders of the two fields.
    fn relabel(&mut self, cx: &mut Context<Self>) {
        self.refresh_matches(cx);
        self.family_select
            .update(cx, |select, cx| select.set_options(family_options(), cx));
        let text = self.query_text(cx);
        let (query, subscription) = Self::query_field(self.source, &text, cx);
        self.query = query;
        self.query_subscription = subscription;
        let text = self.model.read(cx).text().to_owned();
        let (model, subscription) = Self::model_field(self.family, &text, cx);
        self.model = model;
        self.model_subscription = subscription;
        cx.notify();
    }

    fn query_text(&self, cx: &App) -> String {
        self.query.read(cx).text().to_owned()
    }

    fn set_source(&mut self, source: Source, cx: &mut Context<Self>) {
        if self.source == source {
            return;
        }
        self.source = source;
        // The placeholder belongs to the source, and a field cannot change
        // its placeholder: a new field takes the text of the old one.
        let text = self.query_text(cx);
        let (query, subscription) = Self::query_field(source, &text, cx);
        self.query = query;
        self.query_subscription = subscription;
        cx.notify();
    }

    fn set_family(&mut self, family: PlatformFamily, cx: &mut Context<Self>) {
        if self.family == family {
            return;
        }
        self.family = family;
        let text = self.model.read(cx).text().to_owned();
        let (model, subscription) = Self::model_field(family, &text, cx);
        self.model = model;
        self.model_subscription = subscription;
        cx.notify();
    }

    /// Starts the form with a title, as "Add a wish by hand" of the home does.
    pub fn set_query(&mut self, text: &str, cx: &mut Context<Self>) {
        self.query.update(cx, |field, cx| field.set_text(text, cx));
        self.query_changed(cx);
    }

    fn query_changed(&mut self, cx: &mut Context<Self>) {
        match self.source {
            Source::Existing => self.refresh_matches(cx),
            // The results belong to the text that was searched: with a
            // different text they are the results of a different question.
            Source::Igdb => {
                self.candidates.clear();
                self.selected_igdb = None;
            }
            Source::Title => {
                let cut = cut_to(self.query.read(cx).text(), TITLE_MAX);
                if let Some(cut) = cut {
                    self.query.update(cx, |field, cx| field.set_text(cut, cx));
                }
            }
        }
        cx.notify();
    }

    /// Enter in the field of the game. In the search of IGDB it searches,
    /// because that is what the user asks for there; in the other two it
    /// sends the form.
    fn query_submitted(&mut self, cx: &mut Context<Self>) {
        if self.source == Source::Igdb {
            if !self.busy && !self.query_text(cx).trim().is_empty() {
                self.search(cx);
            }
        } else {
            self.submit(cx);
        }
    }

    /// Makes the list of the library again from the rows and the query. A
    /// game that the list no longer shows is no longer selected: a selection
    /// that you cannot see must not go into the wishlist.
    fn refresh_matches(&mut self, cx: &mut Context<Self>) {
        let query = self.query_text(cx);
        let (options, revision) = {
            let data = self.data.read(cx);
            (game_options(&data.rows, &query), data.revision)
        };
        self.seen_revision = revision;
        self.game.update(cx, |select, cx| {
            let kept = options.iter().any(|option| &option.value == select.value());
            select.set_options(options, cx);
            if !kept {
                select.set_value("", cx);
            }
        });
    }

    fn search(&mut self, cx: &mut Context<Self>) {
        let title = self.query_text(cx).trim().to_owned();
        self.busy = true;
        self.error = None;
        self.selected_igdb = None;
        self.candidates.clear();
        cx.notify();
        let searched = title.clone();
        backend::run(
            cx,
            move |state| async move { search_manual_wish_games(&state, title).await },
            move |this: &mut Self, result, cx| {
                this.busy = false;
                match result {
                    // The answer of a text that the user changed while it
                    // came is the answer of a different question.
                    Ok(candidates) => {
                        if this.source == Source::Igdb && this.query_text(cx).trim() == searched {
                            this.candidates = candidates;
                        }
                    }
                    Err(error) => this.error = Some(error.to_string()),
                }
                cx.notify();
            },
        );
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let query = self.query_text(cx);
        let selected_game = self.game.read(cx).value().to_string();
        let Some(target) = target_of(self.source, &selected_game, self.selected_igdb, &query)
        else {
            self.error = Some(t!("wishlist-form-error-no-game"));
            cx.notify();
            return;
        };
        let model = self.model.read(cx).text().trim().to_owned();
        if self.family == PlatformFamily::Other && model.is_empty() {
            self.error = Some(t!("wishlist-form-error-no-model"));
            cx.notify();
            return;
        }
        let input = match wish_input(&target, self.family, &model) {
            Ok(input) => input,
            Err(error) => {
                self.error = Some(error.to_string());
                cx.notify();
                return;
            }
        };
        self.busy = true;
        self.error = None;
        cx.notify();
        let data = self.data.clone();
        change_wish(
            &data,
            cx,
            |state| async move { add_manual_wish(&state, input).await },
            |this: &mut Self, result, cx| {
                this.busy = false;
                match result {
                    Ok(()) => cx.emit(FormEvent::Closed),
                    Err(error) => this.error = Some(error),
                }
                cx.notify();
            },
        );
    }

    #[cfg(test)]
    pub(super) fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    #[cfg(test)]
    pub(super) fn source(&self) -> Source {
        self.source
    }

    #[cfg(test)]
    pub(super) fn fields(&self) -> (Entity<TextInput>, Entity<Select>, Entity<TextInput>) {
        (
            self.query.clone(),
            self.family_select.clone(),
            self.model.clone(),
        )
    }

    #[cfg(test)]
    pub(super) fn send(&mut self, cx: &mut Context<Self>) {
        self.submit(cx);
    }

    #[cfg(test)]
    pub(super) fn choose_family(&mut self, family: PlatformFamily, cx: &mut Context<Self>) {
        self.family_select
            .update(cx, |select, cx| select.set_value(family.as_str(), cx));
        self.set_family(family, cx);
    }

    fn render_source(&self, cx: &Context<Self>) -> Div {
        let (has_rows, has_igdb) = {
            let data = self.data.read(cx);
            (!data.rows.is_empty(), data.has_igdb)
        };
        let choice = |id: &'static str, label: String, source: Source| {
            radio(
                id,
                self.source == source,
                label,
                cx,
                cx.listener(move |this, _, _, cx| this.set_source(source, cx)),
            )
        };
        // A source that cannot give a game does not appear: with an empty
        // library there is no record to choose, and with no IGDB key there is
        // nothing to search.
        div()
            .flex()
            .flex_col()
            .gap(E_2)
            .child(field_label(t!("wishlist-form-source"), cx))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(E_4)
                    .when(has_rows, |row| {
                        row.child(choice(
                            "wish-source-existing",
                            t!("wishlist-form-source-library"),
                            Source::Existing,
                        ))
                    })
                    .when(has_igdb, |row| {
                        row.child(choice(
                            "wish-source-igdb",
                            t!("wishlist-form-source-igdb"),
                            Source::Igdb,
                        ))
                    })
                    .child(choice(
                        "wish-source-title",
                        t!("wishlist-form-source-title"),
                        Source::Title,
                    )),
            )
    }

    fn render_game(&self, cx: &Context<Self>) -> Div {
        let fields = div().flex().flex_col().gap(E_3);
        match self.source {
            Source::Existing => fields
                .child(labelled(
                    t!("wishlist-form-find-library-game"),
                    self.query.clone(),
                    cx,
                ))
                .child(labelled(
                    t!("wishlist-form-game"),
                    div().flex().child(self.game.clone()),
                    cx,
                )),
            Source::Igdb => {
                let query_empty = self.query_text(cx).trim().is_empty();
                let fields = fields.child(labelled(
                    t!("wishlist-form-search-title"),
                    div()
                        .flex()
                        .items_center()
                        .gap(E_2)
                        .child(div().flex_1().min_w_0().child(self.query.clone()))
                        .child(
                            Button::new("wish-igdb-search", t!("wishlist-form-search"))
                                .disabled(self.busy || query_empty)
                                .on_click(cx.listener(|this, _, _, cx| this.search(cx))),
                        ),
                    cx,
                ));
                if self.candidates.is_empty() {
                    fields.child(hint(t!("wishlist-form-igdb-hint"), cx))
                } else {
                    let mut results = div()
                        .flex()
                        .flex_col()
                        .gap(E_2)
                        .child(field_label(t!("wishlist-form-igdb-results"), cx));
                    for (index, candidate) in self.candidates.iter().enumerate() {
                        let igdb_id = candidate.igdb_id;
                        results = results.child(radio(
                            ("wish-igdb-result", index),
                            self.selected_igdb == Some(igdb_id),
                            candidate_label(candidate),
                            cx,
                            cx.listener(move |this, _, _, cx| {
                                this.selected_igdb = Some(igdb_id);
                                cx.notify();
                            }),
                        ));
                    }
                    fields.child(results)
                }
            }
            Source::Title => fields.child(labelled(
                t!("wishlist-form-game-title"),
                self.query.clone(),
                cx,
            )),
        }
    }
}

/// A field with its name above it.
fn labelled(label: impl Into<SharedString>, field: impl IntoElement, cx: &App) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(field_label(label, cx))
        .child(field)
}

/// One of a group of which one is chosen, with its label beside it.
///
/// The mark is a circle inside a circle and not a glyph: a font of a skin can
/// lack the glyph, and a box is always there.
fn radio(
    id: impl Into<ElementId>,
    checked: bool,
    label: impl Into<SharedString>,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let theme = theme(cx);
    let colours = &theme.colours;
    let id: ElementId = id.into();
    let selector = id.to_string();
    div()
        .id(id)
        .debug_selector(move || selector)
        .flex()
        .items_center()
        .gap(E_2)
        .cursor_pointer()
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(16.))
                .rounded_full()
                .border_1()
                .border_color(if checked {
                    colours.command_accent
                } else {
                    colours.border_strong
                })
                .bg(colours.surface_raised)
                .when(checked, |outer| {
                    outer.child(div().size(px(8.)).rounded_full().bg(colours.command_accent))
                }),
        )
        .child(
            div()
                .text_size(T_M)
                .text_color(colours.text)
                .child(label.into()),
        )
        .on_click(on_click)
}

impl Focusable for ManualWishForm {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.query.focus_handle(cx)
    }
}

impl Render for ManualWishForm {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme(cx).clone();
        let colours = &theme.colours;
        let error: Option<AnyElement> = self
            .error
            .clone()
            .map(|error| error_text(error, cx).into_any_element());

        div()
            .id("manual-wish-form")
            .debug_selector(|| "manual-wish-form".to_owned())
            .key_context("ManualWishForm")
            .on_action(cx.listener(|_, _: &Escape, _, cx| cx.emit(FormEvent::Closed)))
            .flex()
            .flex_col()
            .gap(E_3)
            .w(px(FORM_WIDTH))
            .max_w_full()
            // The form is as tall as its fields. In a window that is too low
            // for it, it scrolls inside the frame and does not go out of it.
            .min_h_0()
            .overflow_y_scroll()
            .p(E_5)
            .rounded(theme.radius_m)
            .border_1()
            .border_color(colours.border)
            .bg(colours.surface)
            .child(heading(t!("wishlist-form-heading"), cx))
            .child(hint(t!("wishlist-form-intro"), cx))
            .child(self.render_source(cx))
            .child(self.render_game(cx))
            .child(labelled(
                t!("wishlist-form-device-family"),
                div().flex().child(self.family_select.clone()),
                cx,
            ))
            .child(labelled(model_label(self.family), self.model.clone(), cx))
            .children(error)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(E_3)
                    .child(
                        Button::new(
                            "wish-submit",
                            if self.busy {
                                t!("wishlist-form-saving")
                            } else {
                                t!("wishlist-form-submit")
                            },
                        )
                        .primary()
                        .disabled(self.busy)
                        .on_click(cx.listener(|this, _, _, cx| this.submit(cx))),
                    )
                    .child(
                        Button::new("wish-cancel", t!("wishlist-form-cancel"))
                            .link()
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(FormEvent::Closed))),
                    ),
            )
    }
}
