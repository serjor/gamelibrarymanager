//! "Do I have it?": the home of the application.
//!
//! One field, a list of local matches under it, and one answer card. The
//! moment that costs money is the moment before a purchase, and this is that
//! moment: the user types a title, and the card says whether they own it, can
//! borrow it, can play it on Luna, already wish it, or do not have it — and
//! where the answer looked and how old its data is.
//!
//! The rules are in `crate::view::answer`. While the user types, the list
//! comes from the data on this computer only. The network is asked on Enter:
//! IGDB to name the game, and ITAD for the price of a game that is not owned
//! and not wished. A half-typed title never goes to a third party. Each
//! question carries a number, and a network answer for an older question is
//! dropped.
//!
//! The home recommends no game. Its panel "Found by itself" reports only facts
//! that the application found, and the shelf "Lately on Steam" shows what
//! Steam says the user played last, with no status in the rule.

use domain::{Candidate, GameId};
use gpui::{
    AnyElement, App, Context, Corner, Entity, EventEmitter, FocusHandle, Focusable, FontWeight,
    KeyBinding, Rgba, SharedString, Subscription, Window, actions, anchored, deferred, div,
    prelude::*, px, relative,
};

use crate::commands;
use crate::commands::lookup::PriceLookup;
use crate::error::AppError;
use crate::ui::app::Escape;
use crate::ui::backend;
use crate::ui::data::{Data, seconds_now, store_name};
use crate::ui::game::title_art;
use crate::ui::kit::{self, Button, InputEvent, TextInput};
use crate::ui::language::ActiveLanguage;
use crate::ui::links;
use crate::ui::screens::game_detail::{DetailEvent, GameDetail, Presentation};
use crate::ui::theme::{E_1, E_2, E_3, E_4, E_5, E_6, T_L, T_M, T_S, T_XS, theme};
use crate::view::answer::{
    Also, Answer, CheckReason, Found, Named, Source, Sources, Suggestion, Verdict, answer,
    found_by_itself, suggestions, with_igdb,
};
use crate::view::artwork::steam_cover;
use crate::view::freshness::age_label;
use crate::view::prices::{PriceVerdict, best_deal, money, price_verdict};
use crate::view::shelves::{Recent, lately_on_steam};

actions!(ask, [AskTyped]);

/// Ctrl Enter (Cmd Enter on macOS) answers the text as typed, and not the row
/// that the list highlights.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("secondary-enter", AskTyped, Some("Ask"))]);
}

/// What the home asks the root to open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AskEvent {
    /// The question of Review for one copy: its store entry.
    Review(String),
    /// The screen "On sale".
    OnSale,
    /// The form of a wish by hand, with this title.
    AddWish(String),
}

/// The state of one question to the network.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Network<T> {
    /// Not asked: the answer did not need it, or there is no key.
    NotAsked,
    Asking,
    Done(T),
    Failed(String),
}

/// The size of a cover of the shelf: the size of a cover of the wall.
const TILE_WIDTH: f32 = 120.;
const COVER_HEIGHT: f32 = 160.;
/// The card and the panel gain nothing at 1920 px.
const CARD_MAX_WIDTH: f32 = 880.;

/// What the card says, as text, so that the card is made with no borrow of
/// the data.
struct CardWords {
    word: String,
    headline: String,
    reading: bool,
    evidence: Vec<String>,
    /// The position in the queue, the store entry, and the line.
    unchecked: Vec<(usize, String, String)>,
    family: Option<(String, String)>,
    luna: Option<(String, String)>,
    also: Vec<String>,
    /// The names of IGDB, and whether the user owns each one when there are
    /// two.
    named: Vec<(String, Option<String>)>,
    price: Option<String>,
    note: Option<String>,
    looked_in: String,
    date_line: String,
    old: bool,
    record: Option<GameId>,
    add_wish: Option<String>,
}

/// Resolve the five positions while the lists are borrowed. A click keeps
/// the record or entry ID even if the lists change before the next frame.
enum Origin {
    Owned(GameId),
    Review(String),
    Family,
}

struct RecentGame {
    title: String,
    cover_url: Option<String>,
    last_played_at: Option<i64>,
    playtime_minutes: Option<i64>,
    origin: Origin,
}

impl RecentGame {
    fn at(position: Recent, data: &Data) -> Self {
        match position {
            Recent::Owned(i) => {
                let row = &data.rows[i];
                Self {
                    title: row.title.clone(),
                    cover_url: row.cover_url.clone(),
                    last_played_at: row.last_played_at,
                    playtime_minutes: Some(row.playtime_minutes),
                    origin: Origin::Owned(row.game_id),
                }
            }
            Recent::Review(i) => {
                let item = &data.queue[i];
                Self {
                    title: item.title.clone(),
                    cover_url: steam_cover(&item.store_app_id),
                    last_played_at: item.last_played_at,
                    playtime_minutes: item.playtime_minutes,
                    origin: Origin::Review(item.store_entry_id.clone()),
                }
            }
            Recent::Family(i) => {
                let app = &data.family_apps[i];
                Self {
                    title: app.title.clone(),
                    cover_url: steam_cover(&app.app_id),
                    last_played_at: app.last_played_at,
                    playtime_minutes: app.playtime_minutes,
                    origin: Origin::Family,
                }
            }
        }
    }
}

pub struct AskScreen {
    data: Entity<Data>,
    pub(crate) field: Entity<TextInput>,
    /// The list under the field, for the text as it is now.
    pub(crate) suggestions: Vec<Suggestion>,
    /// The row of the list that Enter takes.
    pub(crate) highlighted: usize,
    /// The list closes on Enter, on Escape and when the field loses the focus.
    pub(crate) list_open: bool,
    /// The question that the card answers, as the user asked it.
    pub(crate) question: Option<String>,
    pub(crate) answer: Option<Answer>,
    /// The number of the last question. A network answer with another number
    /// is for an older question, and it is dropped.
    pub(crate) asked: u64,
    pub(crate) igdb: Network<Vec<Candidate>>,
    pub(crate) itad: Network<Option<PriceLookup>>,
    /// The record that is open as a sheet.
    opened: Option<(GameId, Entity<GameDetail>)>,
    seen_revision: u64,
    focus: FocusHandle,
    _opened_subscription: Option<Subscription>,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<AskEvent> for AskScreen {}

impl AskScreen {
    pub fn new(data: Entity<Data>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| {
            TextInput::new(cx)
                .placeholder(t!("ask-field-placeholder"))
                .named("ask-input")
        });
        let subscriptions = vec![
            cx.subscribe(&field, |this, _, event: &InputEvent, cx| match event {
                InputEvent::Changed => this.text_changed(cx),
                InputEvent::Submitted => this.submit(cx),
                InputEvent::Up => this.move_highlight(-1, cx),
                InputEvent::Down => this.move_highlight(1, cx),
            }),
            // The empty field speaks the new language.
            cx.observe_global::<ActiveLanguage>(|this, cx| {
                this.field.update(cx, |field, cx| {
                    field.set_placeholder(t!("ask-field-placeholder"), cx)
                });
            }),
            cx.observe(&data, |this, _, cx| {
                if this.data.read(cx).revision != this.seen_revision {
                    this.data_changed(cx);
                }
                cx.notify();
            }),
        ];
        let focus_out = field.read(cx).focus_handle(cx);
        cx.on_focus_out(&focus_out, window, |this, _, _, cx| {
            this.list_open = false;
            cx.notify();
        })
        .detach();
        let seen_revision = data.read(cx).revision;
        Self {
            data,
            field,
            suggestions: Vec::new(),
            highlighted: 0,
            list_open: false,
            question: None,
            answer: None,
            asked: 0,
            igdb: Network::NotAsked,
            itad: Network::NotAsked,
            opened: None,
            seen_revision,
            focus: cx.focus_handle(),
            _opened_subscription: None,
            _subscriptions: subscriptions,
        }
    }

    /// Gives the focus to the field: when the window opens, and on Ctrl L.
    pub fn focus_field(&self, window: &mut Window, cx: &App) {
        let handle = self.field.read(cx).focus_handle(cx);
        window.focus(&handle);
    }

    /// The text as the user typed it.
    fn typed(&self, cx: &App) -> String {
        self.field.read(cx).text().to_owned()
    }

    /// Each key makes the list again, from the local data only.
    pub(crate) fn text_changed(&mut self, cx: &mut Context<Self>) {
        let typed = self.typed(cx);
        let data = self.data.read(cx);
        let network = data.has_igdb || data.has_itad;
        self.suggestions = suggestions(&typed, &data.sources(), network);
        self.highlighted = 0;
        self.list_open = !self.suggestions.is_empty();
        cx.notify();
    }

    fn move_highlight(&mut self, step: isize, cx: &mut Context<Self>) {
        if self.suggestions.is_empty() {
            return;
        }
        self.list_open = true;
        let last = self.suggestions.len() - 1;
        self.highlighted = self.highlighted.saturating_add_signed(step).min(last);
        cx.notify();
    }

    /// Enter: the highlighted row of the list, or the text when the list is
    /// closed or the row is the one of the network.
    pub(crate) fn submit(&mut self, cx: &mut Context<Self>) {
        let typed = self.typed(cx);
        let chosen = if self.list_open {
            let data = self.data.read(cx);
            let sources = data.sources();
            self.suggestions
                .get(self.highlighted)
                .and_then(|suggestion| suggestion.title(&sources))
                .map(str::to_owned)
        } else {
            None
        };
        self.ask(chosen.unwrap_or(typed), cx);
    }

    /// Ctrl Enter: the text as typed.
    fn ask_typed(&mut self, cx: &mut Context<Self>) {
        let typed = self.typed(cx);
        self.ask(typed, cx);
    }

    /// Escape: the field, the list and the card go.
    pub(crate) fn clear(&mut self, cx: &mut Context<Self>) {
        self.field.update(cx, |field, cx| field.set_text("", cx));
        self.suggestions.clear();
        self.list_open = false;
        self.question = None;
        self.answer = None;
        // A network answer that comes now is for no question.
        self.asked += 1;
        self.igdb = Network::NotAsked;
        self.itad = Network::NotAsked;
        cx.notify();
    }

    /// Answers `question` from the local data at once, then asks the network.
    pub(crate) fn ask(&mut self, question: String, cx: &mut Context<Self>) {
        self.list_open = false;
        self.asked += 1;
        self.igdb = Network::NotAsked;
        self.itad = Network::NotAsked;
        let (local, has_igdb) = {
            let data = self.data.read(cx);
            (answer(&question, &data.sources()), data.has_igdb)
        };
        self.answer = local;
        if self.answer.is_none() {
            self.question = None;
            cx.notify();
            return;
        }
        self.question = Some(question.clone());

        if has_igdb {
            self.ask_igdb(question, cx);
        } else {
            self.ask_price(cx);
        }
        cx.notify();
    }

    fn ask_igdb(&mut self, question: String, cx: &mut Context<Self>) {
        let number = self.asked;
        self.igdb = Network::Asking;
        backend::run(
            cx,
            move |state| async move {
                commands::manual_wish::search_manual_wish_games(&state, question).await
            },
            move |this, result, cx| this.igdb_answered(number, result, cx),
        );
    }

    /// What IGDB said about the question `number`. An answer for an older
    /// question is dropped: "hollow" must not answer after "hollow crown".
    pub(crate) fn igdb_answered(
        &mut self,
        number: u64,
        result: Result<Vec<Candidate>, AppError>,
        cx: &mut Context<Self>,
    ) {
        if self.asked != number {
            return;
        }
        self.igdb = match result {
            Ok(candidates) => Network::Done(candidates),
            Err(error) => Network::Failed(error.to_string()),
        };
        self.remake_answer(cx);
        self.ask_price(cx);
        cx.notify();
    }

    /// Asks ITAD when the answer has a price question and there is a key.
    fn ask_price(&mut self, cx: &mut Context<Self>) {
        let Some(price) = self.answer.as_ref().and_then(|a| a.price.clone()) else {
            return;
        };
        if !self.data.read(cx).has_itad {
            return;
        }
        let number = self.asked;
        self.itad = Network::Asking;
        backend::run(
            cx,
            move |state| async move {
                commands::lookup::price_for_title(&state, price.title, price.steam_app_id).await
            },
            move |this, result, cx| this.price_answered(number, result, cx),
        );
    }

    /// What ITAD said about the question `number`, dropped when it is late.
    pub(crate) fn price_answered(
        &mut self,
        number: u64,
        result: Result<Option<PriceLookup>, AppError>,
        cx: &mut Context<Self>,
    ) {
        if self.asked != number {
            return;
        }
        self.itad = match result {
            Ok(found) => Network::Done(found),
            Err(error) => Network::Failed(error.to_string()),
        };
        cx.notify();
    }

    /// The local answer again, from the data as it is now, with what IGDB
    /// said. The price that ITAD gave stays: it is of the same question.
    fn remake_answer(&mut self, cx: &mut Context<Self>) {
        let Some(question) = &self.question else {
            return;
        };
        let data = self.data.read(cx);
        let sources = data.sources();
        let local = answer(question, &sources);
        self.answer = match (&self.igdb, local) {
            (Network::Done(candidates), Some(local)) => {
                Some(with_igdb(local, candidates, &sources))
            }
            (_, local) => local,
        };
    }

    /// The data moved: the list and the card are made again. A "not found —
    /// yet" becomes its real answer when the read ends.
    fn data_changed(&mut self, cx: &mut Context<Self>) {
        self.seen_revision = self.data.read(cx).revision;
        if !self.typed(cx).is_empty() {
            let open = self.list_open;
            self.text_changed(cx);
            self.list_open = open && !self.suggestions.is_empty();
        }
        self.remake_answer(cx);
        if let Some((game_id, _)) = &self.opened
            && self.data.read(cx).row(*game_id).is_none()
        {
            self.close(cx);
        }
    }

    /// Opens the record of a game as a sheet.
    fn open(&mut self, game_id: GameId, window: &mut Window, cx: &mut Context<Self>) {
        let data = self.data.clone();
        let detail = cx.new(|cx| GameDetail::new(game_id, Presentation::Sheet, data, window, cx));
        self._opened_subscription = Some(cx.subscribe(&detail, |this, _, event, cx| match event {
            DetailEvent::Closed => this.close(cx),
        }));
        self.opened = Some((game_id, detail));
        // The list of suggestions is deferred and the sheet is not: an open
        // list would be drawn over the sheet.
        self.list_open = false;
        window.focus(&self.focus);
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.opened = None;
        self._opened_subscription = None;
        cx.notify();
    }

    /// What the card says about the network: what it did not ask, and why.
    /// `None` when it has nothing to say.
    pub(crate) fn network_note(&self, cx: &App) -> Option<String> {
        let found = self.answer.as_ref()?;
        let data = self.data.read(cx);
        let no_igdb = !data.has_igdb;
        let no_prices = found.price.is_some() && !data.has_itad;
        let mut notes = Vec::new();
        match (no_igdb, no_prices) {
            (false, false) => {}
            (true, false) => notes.push(t!("ask-note-igdb-not-asked")),
            (false, true) => notes.push(t!("ask-note-prices-not-asked")),
            (true, true) => notes.push(t!("ask-note-both-not-asked")),
        }
        match &self.igdb {
            Network::Asking => notes.push(t!("ask-note-asking-igdb")),
            Network::Failed(error) => notes.push(t!("ask-note-igdb-failed", error = error)),
            Network::NotAsked | Network::Done(_) => {}
        }
        match &self.itad {
            Network::Asking => notes.push(t!("ask-note-asking-prices")),
            Network::Failed(error) => notes.push(t!("ask-note-prices-failed", error = error)),
            Network::NotAsked | Network::Done(_) => {}
        }
        if notes.is_empty() {
            return None;
        }
        let mut text = notes.join(". ");
        if matches!(found.verdict, Verdict::NotFound { .. }) && (no_igdb || no_prices) {
            text = t!("ask-note-not-found", notes = text);
        }
        Some(text)
    }

    // ---- What the screen draws --------------------------------------------

    fn render_field(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = theme(cx).clone();
        let colours = &theme.colours;
        let line = self.data.read(cx).date_line(seconds_now());
        let line_colour = if line.old {
            colours.status_backlog
        } else {
            colours.text_muted
        };

        let mut field_box = div()
            .debug_selector(|| "ask-field".into())
            .flex()
            .flex_col()
            .flex_none()
            .gap(E_2)
            .w_full()
            .max_w(px(CARD_MAX_WIDTH))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .gap(E_4)
                    .child(kit::hint(t!("ask-field-hint"), cx))
                    .child(kit::hint(t!("ask-field-shortcut"), cx)),
            )
            .child(
                div()
                    .px(E_4)
                    .py(E_3)
                    .rounded(theme.radius_m)
                    .border_1()
                    .border_color(colours.border_strong)
                    .bg(colours.surface)
                    .text_size(T_L)
                    .child(self.field.clone()),
            )
            .child(
                div()
                    .text_size(T_S)
                    .text_color(colours.text_muted)
                    .child(t!("ask-field-sources")),
            )
            .child(
                div()
                    .debug_selector(|| "ask-date-line".into())
                    .text_size(T_S)
                    .text_color(line_colour)
                    .child(line.label(seconds_now())),
            );
        if self.list_open && !self.suggestions.is_empty() {
            field_box = field_box.child(
                deferred(
                    anchored()
                        .anchor(Corner::TopLeft)
                        .snap_to_window_with_margin(px(8.))
                        .child(self.render_list(cx)),
                )
                .with_priority(2),
            );
        }
        field_box.into_any_element()
    }

    fn render_list(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = theme(cx).clone();
        let colours = &theme.colours;
        let typed = self.typed(cx);
        let entries: Vec<(String, String)> = {
            let data = self.data.read(cx);
            let sources = data.sources();
            self.suggestions
                .iter()
                .map(|suggestion| match suggestion.source {
                    Source::Network => (
                        t!("ask-list-network", text = typed.trim()),
                        t!("ask-list-network-keys"),
                    ),
                    _ => (
                        suggestion.title(&sources).unwrap_or_default().to_owned(),
                        source_label(suggestion, &sources),
                    ),
                })
                .collect()
        };
        let mut list = div()
            .id("ask-list")
            .debug_selector(|| "ask-list".into())
            .flex()
            .flex_col()
            .w(px(CARD_MAX_WIDTH - 40.))
            .py(E_1)
            .rounded(theme.radius_m)
            .border_1()
            .border_color(colours.border_strong)
            .bg(colours.surface_raised)
            .occlude();
        for (index, (title, source)) in entries.into_iter().enumerate() {
            let highlighted = index == self.highlighted;
            list = list.child(
                div()
                    .id(("ask-suggestion", index))
                    .debug_selector(move || format!("ask-suggestion-{index}"))
                    .flex()
                    .justify_between()
                    .gap(E_4)
                    .px(E_4)
                    .py(E_2)
                    .when(highlighted, |row| row.bg(colours.surface_selected))
                    .cursor_pointer()
                    .child(
                        div()
                            .text_size(T_M)
                            .text_color(colours.text)
                            .truncate()
                            .child(title),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_size(T_XS)
                            .text_color(colours.text)
                            .child(source),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.highlighted = index;
                        this.submit(cx);
                    })),
            );
        }
        list.into_any_element()
    }

    /// Everything that the card says, worked out from the data before a
    /// single element is made.
    fn card_words(&self, found: &Answer, cx: &App) -> CardWords {
        let data = self.data.read(cx);
        let sources = data.sources();
        let now = seconds_now();
        let line = data.date_line(now);
        CardWords {
            word: verdict_word(found),
            headline: headline(found, &sources),
            reading: found.reading && !matches!(found.verdict, Verdict::NotFound { .. }),
            evidence: evidence_lines(found, &sources),
            unchecked: found
                .unchecked_owned(&sources)
                .map(|copy| {
                    let item = &sources.queue[copy.at];
                    (
                        copy.at,
                        item.store_entry_id.clone(),
                        t!(
                            "ask-card-unchecked",
                            title = &item.title,
                            store = store_name(item.store)
                        ),
                    )
                })
                .collect(),
            family: found.family.map(|at| {
                let app = &sources.family[at];
                (
                    t!("ask-card-family", owners = owners(app)),
                    format!("https://store.steampowered.com/app/{}", app.app_id),
                )
            }),
            luna: match (found.luna, sources.luna_site) {
                (Some(at), Some(site)) => {
                    let offer = &sources.luna[at];
                    Some((
                        t!("ask-card-luna", title = &offer.title),
                        format!("https://{site}{}", offer.path),
                    ))
                }
                _ => None,
            },
            also: also_lines(found, &sources),
            named: match &found.named {
                Some(Named::One(pick)) => {
                    vec![(t!("ask-card-igdb-names", name = pick_name(pick)), None)]
                }
                Some(Named::Two(pair)) => pair
                    .iter()
                    .map(|pick| {
                        (
                            pick_name(pick),
                            Some(match pick.owned {
                                Some(_) => t!("ask-card-pick-owned"),
                                None => t!("ask-card-pick-not-owned"),
                            }),
                        )
                    })
                    .collect(),
                None => Vec::new(),
            },
            price: price_line(found, &sources, &self.itad, now),
            note: self.network_note(cx),
            looked_in: t!("ask-card-looked-in", places = found.looked_in.label()),
            date_line: line.label(now),
            old: line.old,
            record: found
                .owned
                .iter()
                .chain(&found.gone)
                .chain(&found.wished)
                .chain(&found.close)
                .next()
                .map(|&at| sources.rows[at].game_id),
            add_wish: (found.wished.is_empty() && found.owned.is_empty())
                .then(|| found.question.trim().to_owned()),
        }
    }

    fn render_card(&self, found: &Answer, cx: &mut Context<Self>) -> AnyElement {
        let words = self.card_words(found, cx);
        let theme = theme(cx).clone();
        let colours = &theme.colours;
        let (surface, word, edge) = verdict_colours(found.verdict, colours);
        let verdict = found.verdict;
        let text = |content: String| div().text_size(T_M).text_color(colours.text).child(content);

        let mut card = div()
            .debug_selector(|| "ask-card".into())
            .flex()
            .flex_col()
            .flex_none()
            .gap(E_4)
            .w_full()
            .max_w(px(CARD_MAX_WIDTH))
            .p(E_5)
            .rounded(theme.radius_l)
            .border_1()
            .border_color(colours.border)
            .bg(colours.surface);

        // The verdict: one word, one line, and why.
        card = card.child(
            div()
                .flex()
                .flex_col()
                .gap(E_1)
                .px(E_4)
                .py(E_3)
                .rounded(theme.radius_m)
                .border_l_4()
                .border_color(edge)
                .bg(surface)
                .child(
                    div()
                        .debug_selector(move || format!("ask-verdict-{}", verdict_slug(verdict)))
                        .child(
                            div()
                                .debug_selector(|| "ask-verdict".into())
                                .text_size(T_S)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(word)
                                .child(words.word.to_uppercase()),
                        ),
                )
                .child(
                    div()
                        .font_family(theme.font_display.clone())
                        .text_size(T_L)
                        .font_weight(FontWeight::BOLD)
                        .text_color(colours.text)
                        .child(words.headline),
                )
                .when(words.reading, |verdict| {
                    verdict.child(text(t!("ask-card-reading")))
                }),
        );

        // The evidence: one row for each record and each unchecked copy.
        let mut evidence = div().flex().flex_col().gap(E_2);
        for line in words.evidence {
            evidence = evidence.child(text(line));
        }
        card = card.child(evidence);
        for (at, entry, line) in words.unchecked {
            let check = Button::new(
                SharedString::from(format!("check-{at}")),
                t!("ask-card-check-now"),
            )
            .on_click(cx.listener(move |_, _, _, cx| cx.emit(AskEvent::Review(entry.clone()))));
            card = card.child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(E_3)
                    .px(E_4)
                    .py(E_3)
                    .rounded(theme.radius_m)
                    .bg(colours.surface_backlog)
                    .child(text(line).flex_1().min_w(px(240.)))
                    .child(check),
            );
        }

        // The family and Luna, with their pages.
        if let Some((line, url)) = words.family {
            card = card.child(link_row(
                text(line),
                t!("ask-card-steam-page"),
                url,
                "ask-family-page",
            ));
        }
        if let Some((line, url)) = words.luna {
            card = card.child(link_row(
                text(line),
                t!("ask-card-luna-page"),
                url,
                "ask-luna-page",
            ));
        }

        // What is also true.
        if !words.also.is_empty() {
            let mut block = div().flex().flex_col().gap(E_1).child(
                div()
                    .text_size(T_S)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colours.text_muted)
                    .child(t!("ask-card-also")),
            );
            for line in words.also {
                block = block.child(text(line));
            }
            card = card.child(block);
        }

        // The game that IGDB names, or the two side by side.
        if !words.named.is_empty() {
            let mut side = div().flex().flex_wrap().gap(E_4);
            for (name, owned) in words.named {
                let mut pick = div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(220.))
                    .gap(E_1)
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(colours.text)
                            .child(name),
                    );
                if let Some(owned) = owned {
                    pick = pick
                        .p(E_4)
                        .rounded(theme.radius_m)
                        .border_1()
                        .border_color(colours.border)
                        .child(text(owned));
                }
                side = side.child(pick);
            }
            card = card.child(side);
        }

        // The price and its verdict, and what the network did not answer.
        if let Some(line) = words.price {
            card = card.child(text(line).debug_selector(|| "ask-price".into()));
        }
        if let Some(note) = words.note {
            card = card.child(
                div()
                    .debug_selector(|| "ask-network".into())
                    .text_size(T_M)
                    .text_color(colours.text_muted)
                    .child(note),
            );
        }

        // Where it looked, and how old the data is.
        card = card.child(kit::hint(words.looked_in, cx)).child(
            div()
                .text_size(T_S)
                .text_color(if words.old {
                    colours.status_backlog
                } else {
                    colours.text_muted
                })
                .child(words.date_line),
        );

        // What to do next.
        let mut actions = kit::row().flex_wrap();
        if let Some(game_id) = words.record {
            actions = actions.child(
                Button::new("ask-open-record", t!("ask-card-open-record")).on_click(
                    cx.listener(move |this, _, window, cx| this.open(game_id, window, cx)),
                ),
            );
        }
        if let Some(title) = words.add_wish {
            actions = actions.child(
                Button::new("ask-add-wish", t!("ask-card-add-wish"))
                    .link()
                    .on_click(
                        cx.listener(move |_, _, _, cx| cx.emit(AskEvent::AddWish(title.clone()))),
                    ),
            );
        }
        card.child(actions).into_any_element()
    }

    fn render_found(&self, found: &Found, cx: &mut Context<Self>) -> AnyElement {
        let theme = theme(cx).clone();
        let colours = &theme.colours;
        let lines: Vec<(&'static str, String, String, bool)> = {
            let rows = &self.data.read(cx).rows;
            let titles = |list: &[usize]| {
                list.iter()
                    .take(2)
                    .map(|&at| rows[at].title.clone())
                    .collect::<Vec<_>>()
                    .join(" · ")
            };
            let mut lines = Vec::new();
            if !found.lowest.is_empty() {
                lines.push((
                    "found-lowest",
                    t!("ask-found-lowest", count = found.lowest.len()),
                    titles(&found.lowest),
                    true,
                ));
            }
            if !found.without_buying.is_empty() {
                lines.push((
                    "found-without-buying",
                    t!(
                        "ask-found-without-buying",
                        count = found.without_buying.len()
                    ),
                    titles(&found.without_buying),
                    true,
                ));
            }
            if !found.already_yours.is_empty() {
                lines.push((
                    "found-yours",
                    t!("ask-found-yours", count = found.already_yours.len()),
                    titles(&found.already_yours),
                    true,
                ));
            }
            if found.to_check > 0 {
                lines.push((
                    "found-to-check",
                    t!("ask-found-to-check", count = found.to_check),
                    t!("ask-found-to-check-detail"),
                    false,
                ));
            }
            lines
        };

        let mut panel = div()
            .debug_selector(|| "ask-found".into())
            .flex()
            .flex_col()
            .flex_none()
            .gap(E_3)
            .w_full()
            .max_w(px(CARD_MAX_WIDTH))
            .child(kit::heading(t!("ask-found-heading"), cx))
            .child(kit::hint(t!("ask-found-hint"), cx));
        if lines.is_empty() {
            return panel
                .child(
                    div()
                        .debug_selector(|| "ask-nothing-to-do".into())
                        .text_size(T_M)
                        .text_color(colours.text)
                        .child(t!("ask-found-nothing")),
                )
                .into_any_element();
        }
        for (id, line, detail, sale) in lines {
            let button = if sale {
                Button::new(id, t!("ask-found-on-sale"))
                    .link()
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(AskEvent::OnSale)))
            } else {
                Button::new(id, t!("ask-found-review"))
                    .link()
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(AskEvent::Review(String::new()))))
            };
            panel = panel.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(E_4)
                    .px(E_4)
                    .py(E_3)
                    .rounded(theme.radius_m)
                    .border_1()
                    .border_color(colours.border)
                    .bg(colours.surface)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(T_M)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(colours.text)
                                    .child(line),
                            )
                            .child(
                                div()
                                    .text_size(T_S)
                                    .text_color(colours.text_muted)
                                    .child(detail),
                            ),
                    )
                    .child(button),
            );
        }
        panel.into_any_element()
    }

    fn render_lately(&self, rows: Vec<RecentGame>, cx: &mut Context<Self>) -> Option<AnyElement> {
        if rows.is_empty() {
            return None;
        }
        let theme = theme(cx).clone();
        let colours = &theme.colours;
        let now = seconds_now();
        let mut tiles = div().flex().flex_wrap().gap(E_4);
        for (index, row) in rows.into_iter().enumerate() {
            let age = age_label(row.last_played_at, now);
            let played = match row.playtime_minutes {
                Some(minutes) if minutes < 60 => {
                    format!("{} · {}", age, t!("ask-minutes", minutes = minutes))
                }
                Some(minutes) => format!("{} · {}", age, hours(minutes)),
                None => age,
            };
            let (origin, label) = match &row.origin {
                Origin::Owned(_) => ("owned", t!("ask-lately-owned")),
                Origin::Family => ("family", t!("ask-lately-family")),
                Origin::Review(_) => ("review", t!("ask-lately-review")),
            };
            tiles = tiles.child(
                div()
                    .id(("ask-lately", index))
                    .debug_selector(move || format!("ask-lately-{index}-{origin}"))
                    .flex()
                    .flex_col()
                    .flex_none()
                    .w(px(TILE_WIDTH))
                    .gap(E_1)
                    .cursor_pointer()
                    .child(
                        div()
                            .w_full()
                            .h(px(COVER_HEIGHT))
                            .rounded(theme.radius_m)
                            .overflow_hidden()
                            .child(title_art(&row.title, row.cover_url.as_deref(), cx)),
                    )
                    .child(
                        div()
                            .text_size(T_XS)
                            .text_color(colours.text_muted)
                            .child(label),
                    )
                    .child(
                        div()
                            .text_size(T_S)
                            .line_height(relative(1.2))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(colours.text)
                            .line_clamp(2)
                            .child(row.title.clone()),
                    )
                    .child(
                        div()
                            .text_size(T_XS)
                            .text_color(colours.text_muted)
                            .child(played),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| match &row.origin {
                        Origin::Owned(id) => this.open(*id, window, cx),
                        Origin::Review(entry) => cx.emit(AskEvent::Review(entry.clone())),
                        Origin::Family => {
                            this.field
                                .update(cx, |field, cx| field.set_text(row.title.clone(), cx));
                            this.ask(row.title.clone(), cx);
                        }
                    })),
            );
        }
        Some(
            div()
                .debug_selector(|| "ask-lately".into())
                .flex()
                .flex_col()
                .flex_none()
                .gap(E_3)
                .w_full()
                .max_w(px(CARD_MAX_WIDTH))
                .child(kit::heading(t!("ask-lately-heading"), cx))
                .child(kit::hint(t!("ask-lately-hint"), cx))
                .child(tiles)
                .into_any_element(),
        )
    }
}

#[cfg(test)]
impl AskScreen {
    pub(crate) fn record_open(&self) -> bool {
        self.opened.is_some()
    }
}

impl Render for AskScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (found, lately) = {
            let data = self.data.read(cx);
            let found = found_by_itself(&data.rows, &data.prices, &data.queue, seconds_now());
            let lately = lately_on_steam(&data.rows, &data.queue, &data.family_apps)
                .into_iter()
                .map(|position| RecentGame::at(position, data))
                .collect();
            (found, lately)
        };
        let field = self.render_field(cx);
        let card = self
            .answer
            .clone()
            .map(|found| self.render_card(&found, cx));
        let found = self.render_found(&found, cx);
        let lately = self.render_lately(lately, cx);

        // The one region that scrolls: the card, the panel and the shelf. The
        // field stays above it. The region has no maximum width: the pieces
        // set their own, thus the wheel answers also at the sides.
        let region = div()
            .id("ask-region")
            .debug_selector(|| "ask-region".into())
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap(E_6)
            .pb(E_6)
            .overflow_y_scroll()
            .children(card)
            .child(found)
            .children(lately);

        div()
            .key_context("Ask")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Escape, _, cx| {
                if this.opened.is_some() {
                    this.close(cx);
                } else if this.list_open || this.answer.is_some() || !this.typed(cx).is_empty() {
                    this.clear(cx);
                } else {
                    cx.propagate();
                }
            }))
            .on_action(cx.listener(|this, _: &AskTyped, _, cx| this.ask_typed(cx)))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .gap(E_5)
            .child(field)
            .child(region)
            .children(self.opened.as_ref().map(|(_, detail)| detail.clone()))
    }
}

// ---- The words of the card -------------------------------------------------

/// The name of a verdict in the selector that the tests read:
/// `ask-verdict-<slug>`.
fn verdict_slug(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Check => "check",
        Verdict::Owned => "owned",
        Verdict::WasHere => "was-here",
        Verdict::Borrow => "borrow",
        Verdict::OnLuna => "on-luna",
        Verdict::Wished => "wished",
        Verdict::NotFound { .. } => "not-found",
    }
}

/// The surface of the verdict, the colour of its word, and the colour of its
/// edge. No new token: the archive for "you own it", the accent for what
/// costs nothing, the backlog for "check" and "not found — yet", the sunken
/// surface for the rest. Each text on its surface is a pair of
/// `CONTRAST_PAIRS`; the accent of a verdict is its edge, which is not text,
/// because some included skins do not keep 4.5:1 for it on its surface.
fn verdict_colours(verdict: Verdict, colours: &crate::ui::theme::Colours) -> (Rgba, Rgba, Rgba) {
    match verdict {
        Verdict::Owned => (
            colours.archive_surface,
            colours.archive_accent_strong,
            colours.archive_accent,
        ),
        Verdict::Borrow | Verdict::OnLuna => (colours.surface_accent, colours.text, colours.accent),
        Verdict::Check | Verdict::NotFound { yet: true } => (
            colours.surface_backlog,
            colours.text,
            colours.status_backlog,
        ),
        Verdict::WasHere | Verdict::Wished | Verdict::NotFound { yet: false } => {
            (colours.surface_sunken, colours.text, colours.border_strong)
        }
    }
}

/// The word of the verdict.
pub(crate) fn verdict_word(found: &Answer) -> String {
    match found.verdict {
        Verdict::Check if found.check == Some(CheckReason::TwoGames) => {
            t!("ask-word-check-which-one")
        }
        Verdict::Check => t!("ask-word-check"),
        Verdict::Owned => t!("ask-word-owned"),
        Verdict::WasHere => t!("ask-word-was-here"),
        Verdict::Borrow => t!("ask-word-borrow"),
        Verdict::OnLuna => t!("ask-word-on-luna"),
        Verdict::Wished => t!("ask-word-wished"),
        Verdict::NotFound { yet: false } => t!("ask-word-not-found"),
        Verdict::NotFound { yet: true } => t!("ask-word-not-found-yet"),
    }
}

/// The line under the word.
pub(crate) fn headline(found: &Answer, sources: &Sources<'_>) -> String {
    match found.verdict {
        Verdict::Check => match found.check {
            Some(CheckReason::Unchecked) => t!("ask-headline-unchecked"),
            Some(CheckReason::OnlyClose) => t!("ask-headline-only-close"),
            Some(CheckReason::TwoGames) | None => t!("ask-headline-two-games"),
        },
        Verdict::Owned => match &owned_stores(found, sources)[..] {
            [] => t!("ask-headline-owned"),
            [one] => t!("ask-headline-owned-on", store = store_name(one)),
            [rest @ .., last] => t!(
                "ask-headline-owned-times",
                count = rest.len() + 1,
                stores = store_names(rest),
                last = store_name(last)
            ),
        },
        Verdict::WasHere => t!("ask-headline-was-here"),
        Verdict::Borrow => match found.family {
            Some(at) => t!("ask-headline-borrow", owners = owners(&sources.family[at])),
            None => t!("ask-headline-borrow-family"),
        },
        Verdict::OnLuna => t!("ask-headline-on-luna"),
        Verdict::Wished => t!("ask-headline-wished"),
        Verdict::NotFound { yet: false } => t!("ask-headline-not-found"),
        Verdict::NotFound { yet: true } => t!("ask-headline-not-found-yet"),
    }
}

/// The stores of the owned records and of the owned copies that wait in the
/// queue, with no repeats, in the order in which they come.
fn owned_stores(found: &Answer, sources: &Sources<'_>) -> Vec<String> {
    let mut stores: Vec<String> = Vec::new();
    let all = found
        .owned
        .iter()
        .flat_map(|&at| sources.rows[at].owned_stores.iter().cloned())
        .chain(
            found
                .unchecked_owned(sources)
                .map(|copy| sources.queue[copy.at].store.to_owned()),
        );
    for store in all {
        if !stores.contains(&store) {
            stores.push(store);
        }
    }
    stores
}

/// The names of the stores, joined with ", ".
fn store_names(stores: &[String]) -> String {
    stores
        .iter()
        .map(|s| store_name(s))
        .collect::<Vec<_>>()
        .join(", ")
}

/// One line for each record of the answer: its title, where it is, and the
/// hours. Only Steam publishes the hours.
pub(crate) fn evidence_lines(found: &Answer, sources: &Sources<'_>) -> Vec<String> {
    let mut lines = Vec::new();
    let mut seen = Vec::new();
    for &at in found.owned.iter().chain(&found.wished).chain(&found.gone) {
        if seen.contains(&at) {
            continue;
        }
        seen.push(at);
        let row = &sources.rows[at];
        let mut parts = vec![row.title.clone()];
        if let Some(year) = row.release_year {
            parts.push(year.to_string());
        }
        for store in &row.owned_stores {
            parts.push(if store == "steam" {
                t!("ask-evidence-steam", played = hours(row.playtime_minutes))
            } else {
                t!("ask-evidence-no-hours", store = store_name(store))
            });
        }
        if !row.wishlist_stores.is_empty() {
            parts.push(t!(
                "ask-evidence-wished-on",
                stores = store_names(&row.wishlist_stores)
            ));
        }
        if !row.manual_wishes.is_empty() {
            parts.push(t!("ask-evidence-by-hand"));
        }
        if found.gone.contains(&at) {
            parts.push(t!("ask-evidence-gone"));
        }
        lines.push(parts.join(" · "));
    }
    lines
}

/// The lines of "Also".
pub(crate) fn also_lines(found: &Answer, sources: &Sources<'_>) -> Vec<String> {
    found
        .also
        .iter()
        .map(|also| match *also {
            Also::Verdict(Verdict::Owned) => match &owned_stores(found, sources)[..] {
                [] => t!("ask-also-owned"),
                [one] => t!("ask-also-owned-on", store = store_name(one)),
                [rest @ .., last] => t!(
                    "ask-also-owned-on-many",
                    stores = store_names(rest),
                    last = store_name(last)
                ),
            },
            Also::Verdict(Verdict::WasHere) => t!("ask-also-was-here"),
            Also::Verdict(Verdict::Borrow) => match found.family {
                Some(at) => t!("ask-also-borrow", owners = owners(&sources.family[at])),
                None => t!("ask-also-borrow-family"),
            },
            Also::Verdict(Verdict::OnLuna) => t!("ask-also-on-luna"),
            Also::Verdict(Verdict::Wished) => t!("ask-also-wished"),
            Also::Verdict(Verdict::Check | Verdict::NotFound { .. }) => String::new(),
            Also::CloseRecord(at) => {
                let row = &sources.rows[at];
                if !row.owned_stores.is_empty() {
                    t!("ask-also-close-owned", title = &row.title)
                } else if !row.wishlist_stores.is_empty() || !row.manual_wishes.is_empty() {
                    t!("ask-also-close-wished", title = &row.title)
                } else {
                    t!("ask-also-close-was-here", title = &row.title)
                }
            }
            Also::CloseUnchecked(at) => {
                t!("ask-also-close-unchecked", title = &sources.queue[at].title)
            }
            Also::CloseFamily(at) => {
                let app = &sources.family[at];
                t!(
                    "ask-also-close-family",
                    owners = owners(app),
                    title = &app.title
                )
            }
            Also::CloseLuna(at) => t!("ask-also-close-luna", title = &sources.luna[at].title),
        })
        .filter(|line| !line.is_empty())
        .collect()
}

/// The price line: the kept price of a wish, or the price that ITAD gave now.
pub(crate) fn price_line(
    found: &Answer,
    sources: &Sources<'_>,
    itad: &Network<Option<PriceLookup>>,
    now: i64,
) -> Option<String> {
    if let Some(at) = found.kept_price {
        let price = &sources.prices[at];
        let verdict = price_verdict(price.amount, price.low_all_time, price.captured_at, now);
        let mut parts = vec![t!(
            "ask-price-kept-at",
            price = money(price.amount, &price.currency),
            shop = &price.shop,
            cut = price.cut
        )];
        if let Some(low) = price.low_all_time {
            parts.push(t!(
                "ask-price-lowest-ever",
                price = money(low, &price.currency)
            ));
        }
        parts.push(verdict_text(verdict, &price.currency));
        parts.push(t!(
            "ask-price-kept-age",
            age = age_label(Some(price.captured_at), now)
        ));
        return Some(parts.join(" · "));
    }
    match itad {
        Network::Done(Some(lookup)) => {
            let Some(prices) = &lookup.prices else {
                return Some(t!("ask-price-no-shop", title = &lookup.game.title));
            };
            let best = best_deal(prices)?;
            let currency = &best.deal.price.currency;
            let low = prices.low_all_time.as_ref().map(|low| low.cents);
            let verdict = price_verdict(best.deal.price.cents, low, now, now);
            let mut parts = vec![
                t!(
                    "ask-price-today-at",
                    price = money(best.deal.price.cents, currency),
                    shop = &best.deal.shop
                ),
                t!("ask-price-shops", count = best.shops),
            ];
            if let Some(low) = low {
                parts.push(t!("ask-price-lowest-ever", price = money(low, currency)));
            }
            parts.push(verdict_text(verdict, currency));
            parts.push(t!("ask-price-itad-names", title = &lookup.game.title));
            parts.push(t!("ask-price-asked-now"));
            Some(parts.join(" · "))
        }
        Network::Done(None) => Some(t!("ask-price-unknown")),
        _ => None,
    }
}

fn verdict_text(verdict: PriceVerdict, currency: &str) -> String {
    match verdict {
        PriceVerdict::Lowest => t!("ask-price-verdict-lowest"),
        PriceVerdict::Wait { was } => t!("ask-price-verdict-wait", price = money(was, currency)),
        PriceVerdict::OnlyPrice => t!("ask-price-verdict-no-history"),
        PriceVerdict::Old { .. } => t!("ask-price-verdict-old"),
    }
}

fn source_label(suggestion: &Suggestion, sources: &Sources<'_>) -> String {
    match suggestion.source {
        Source::Library => {
            let row = &sources.rows[suggestion.at];
            if row.owned_stores.is_empty() {
                t!("ask-source-gone")
            } else {
                t!(
                    "ask-source-library",
                    stores = store_names(&row.owned_stores)
                )
            }
        }
        Source::Unchecked => t!(
            "ask-source-unchecked",
            store = store_name(sources.queue[suggestion.at].store)
        ),
        Source::Wishlist => t!("ask-source-wishlist"),
        Source::Family => t!(
            "ask-source-family",
            owners = owners(&sources.family[suggestion.at])
        ),
        Source::Luna => t!("ask-source-luna"),
        Source::Network => String::new(),
    }
}

fn owners(app: &domain::FamilyApp) -> String {
    let names: Vec<&str> = app
        .owners
        .iter()
        .filter_map(|owner| owner.name.as_deref())
        .collect();
    if names.is_empty() {
        t!("ask-owners-a-member")
    } else {
        names.join(", ")
    }
}

fn pick_name(pick: &crate::view::answer::Pick) -> String {
    match pick.release_year {
        Some(year) => format!("{} ({year})", pick.name),
        None => pick.name.clone(),
    }
}

fn hours(minutes: i64) -> String {
    t!("ask-hours", hours = minutes / 60)
}

fn link_row(text: gpui::Div, label: String, url: String, id: &'static str) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(E_3)
        .child(text.flex_1().min_w(px(240.)))
        .child(Button::new(id, label).link().on_click(move |_, _, cx| {
            links::open(&url, cx);
        }))
        .into_any_element()
}

#[cfg(test)]
mod tests;
