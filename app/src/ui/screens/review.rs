//! What the automatic matching did not decide.
//!
//! That this queue exists is the central design decision of the product: a
//! duplicate that you see is a nuisance, but two different games merged make
//! the user lose the status and the notes of one of the two, and with no
//! message. When there is doubt, the application asks.
//!
//! What almost always comes here is not doubt between different games: it is
//! equal scores between records that **are the same game** — IGDB has
//! duplicate entries, and the editions normalise to the same title. Thus they
//! come in groups and you can resolve them together: the threshold does not
//! change, because it is correct when it refuses if two different games share
//! a name; what is corrected is the work to examine them.
//!
//! That is the reason for the table. A vertical list makes you read entry by
//! entry even if one hundred and forty of the one hundred and fifty are clear;
//! in columns, you examine one column — "will match with" — and you go to the
//! detail only where something is not correct.
//!
//! The queue can be long, thus the table is a virtual list. The rows do not
//! have one height — the column of the other candidates grows with them — thus
//! it is the list that measures each row, and not a list of equal rows.

use std::collections::HashMap;

use domain::ScoredCandidate;
use gpui::{
    AnyElement, App, Context, Div, Entity, FontWeight, HighlightStyle, ListAlignment, ListState,
    ObjectFit, SharedString, StyledText, Subscription, Window, div, img, list, prelude::*, px,
    relative,
};

use crate::commands::{self, ReviewItem};
use crate::ui::artwork::{Art, art};
use crate::ui::backend;
use crate::ui::data::Data;
use crate::ui::kit::{self, Button};
use crate::ui::links;
use crate::ui::theme::{E_1, E_2, E_3, E_4, E_7, T_L, T_M, T_XS, theme};

/// The base of the public IGDB records. The slug is added to it, and the
/// address goes through the allow-list of `links` as every other link does.
const IGDB_GAME_URL: &str = "https://www.igdb.com/games/";

/// The widths of the fixed columns, in the order of the table. The first
/// column, the store entry, takes what stays.
const STORE_COLUMN: f32 = 88.;
const CHOSEN_COLUMN: f32 = 272.;
const YEAR_COLUMN: f32 = 64.;
const SIMILARITY_COLUMN: f32 = 88.;
const OTHERS_COLUMN: f32 = 320.;
/// The table starts at the sum of the five fixed columns plus the minimum that
/// the store entry needs to show a cover and a title. Below that it scrolls in
/// its box and does not move the screen.
const TABLE_MIN: f32 = 1040.;
/// The table gains nothing at 1920 px: the rows only become longer to read.
const TABLE_MAX: f32 = 1536.;
/// The guidance is text to read: a line wider than this is difficult.
const GUIDANCE_MAX: f32 = 1040.;

/// The two sizes of a cover. The covers of the stores are wide and with
/// different ratios: they are cut to the same box, so that the title of each
/// row always starts at the same height.
const SOURCE_COVER: (f32, f32) = (96., 45.);
const CANDIDATE_COVER: (f32, f32) = (45., 60.);

/// The two groups of the queue, in the order in which they show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Group {
    /// The best candidates have the same score.
    Ties,
    /// One candidate wins clearly.
    Singles,
}

/// One item of the list: the head of a group, or an entry of the queue by its
/// position in `data.queue`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Group(Group),
    Entry(usize),
}

/// The items of the list: the equal scores first, each group with its head,
/// and a group with no entries is not shown.
fn layout(queue: &[ReviewItem]) -> Vec<Item> {
    let mut items = Vec::with_capacity(queue.len() + 2);
    for (group, tie) in [(Group::Ties, true), (Group::Singles, false)] {
        let mut entries = queue
            .iter()
            .enumerate()
            .filter(|(_, item)| item.tie == tie)
            .map(|(at, _)| Item::Entry(at))
            .peekable();
        if entries.peek().is_some() {
            items.push(Item::Group(group));
            items.extend(entries);
        }
    }
    items
}

/// What the list depends on: the entries, the group of each one and their
/// candidates. A save of a game record changes the revision of the data but
/// not this, and then the list keeps its measures and its place.
fn shape(queue: &[ReviewItem]) -> Vec<(String, bool, Vec<i64>)> {
    queue
        .iter()
        .map(|item| {
            (
                item.store_entry_id.clone(),
                item.tie,
                item.candidates.iter().map(|c| c.igdb_id).collect(),
            )
        })
        .collect()
}

/// The entries that are not equal come with the best candidate already
/// selected; the entries that are equal come with nothing.
///
/// That difference is all of the queue. When a candidate wins clearly, what
/// stays to do is to look whether it is the correct one and say yes, and a
/// click to repeat what the screen already says is work that nobody needs.
/// When two are equal, a selection made for the user would be exactly what the
/// threshold refused to do, and the reason that this screen exists.
fn preselection(item: &ReviewItem) -> Option<i64> {
    if item.tie {
        return None;
    }
    item.candidates.first().map(|candidate| candidate.igdb_id)
}

/// What the user has touched: entry -> record, or `None` if they removed the
/// record that came selected. An entry that is not here is an entry that they
/// have not touched, and then the preselection applies. To keep only the
/// differences means that a queue that loads again needs no copy of the
/// preselection.
type Touched = HashMap<String, Option<i64>>;

/// The record that an entry will match with, if there is one.
///
/// A record that is no longer among the candidates of the entry — the queue
/// loaded again — is not a choice: the column would show "not chosen" and the
/// batch must not write what the column does not show.
fn chosen(item: &ReviewItem, touched: &Touched) -> Option<i64> {
    let id = match touched.get(&item.store_entry_id) {
        Some(value) => *value,
        None => preselection(item),
    }?;
    item.candidates
        .iter()
        .any(|candidate| candidate.igdb_id == id)
        .then_some(id)
}

/// A click on the candidate that is already selected removes it: it is the
/// only way to say "not this one" without you say at the same time which one,
/// and it is necessary to leave an entry out of the batch and not resolve it.
fn toggled(current: Option<i64>, igdb_id: i64) -> Option<i64> {
    if current == Some(igdb_id) {
        None
    } else {
        Some(igdb_id)
    }
}

/// What the batch button writes: each entry with the record that its column
/// shows.
fn decisions(queue: &[ReviewItem], touched: &Touched) -> Vec<(String, i64)> {
    queue
        .iter()
        .filter_map(|item| Some((item.store_entry_id.clone(), chosen(item, touched)?)))
        .collect()
}

/// The words of the batch button.
fn confirm_label(count: usize, confirming: bool) -> String {
    if confirming {
        "Confirming…".to_owned()
    } else {
        format!(
            "Confirm {count} match{}",
            if count == 1 { "" } else { "es" }
        )
    }
}

/// A similarity as the table shows it.
fn percent(score: f64) -> String {
    format!("{}%", (score * 100.).round() as i64)
}

/// The text of a candidate. In the chosen column the year and the similarity
/// have their own columns, and to repeat them there is noise. The second value
/// is where the detail starts, which shows weaker than the name.
fn candidate_text(candidate: &ScoredCandidate, short: bool) -> (String, usize) {
    let mut text = candidate.name.clone();
    let start = text.len();
    if !short {
        if let Some(year) = candidate.release_year {
            text.push_str(&format!(" · {year}"));
        }
        text.push_str(&format!(" · {}", percent(candidate.score)));
    }
    (text, start)
}

/// What runs now. One resolution at a time: a second click while the first
/// writes would resolve against a queue that is about to change.
/// What Review shows: one copy at a time, or the batch of all of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// One question in front: the copy of the store, the best IGDB record,
    /// and four answers. An unchecked copy already counts as owned in each
    /// answer, thus "Later" costs nothing and writes nothing.
    OneAtATime,
    /// The review of 0.15.0, with its preselection and its batch confirm, for
    /// a long queue after the first synchronisation.
    All,
}

/// The copy that "One at a time" asks about: the copy that "Check it now"
/// named, if it is still in the queue, or else the first copy that was not
/// put for later.
fn current(queue: &[ReviewItem], focused: Option<&str>, skipped: &[String]) -> Option<usize> {
    focused
        .and_then(|id| queue.iter().position(|item| item.store_entry_id == id))
        .or_else(|| {
            queue
                .iter()
                .position(|item| !skipped.contains(&item.store_entry_id))
        })
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Busy {
    Batch,
    Entry(String),
}

pub struct ReviewScreen {
    data: Entity<Data>,
    /// The revision of the data that `items` was made from.
    revision: u64,
    shape: Vec<(String, bool, Vec<i64>)>,
    items: Vec<Item>,
    touched: Touched,
    busy: Option<Busy>,
    error: Option<String>,
    list: ListState,
    pub(crate) mode: Mode,
    /// The copies put for later in this visit of the screen. They are kept in
    /// memory only: they come back when the screen is opened again.
    pub(crate) skipped: Vec<String>,
    /// The copy that "Check it now" of the home named.
    pub(crate) focused: Option<String>,
    _data_subscription: Subscription,
}

impl ReviewScreen {
    pub fn new(data: Entity<Data>, _window: &mut Window, cx: &mut Context<Self>) -> Self {
        let subscription = cx.observe(&data, |this, _, cx| {
            this.sync(cx);
            cx.notify();
        });
        let mut this = Self {
            data,
            revision: u64::MAX,
            shape: Vec::new(),
            items: Vec::new(),
            touched: Touched::new(),
            busy: None,
            error: None,
            list: ListState::new(0, ListAlignment::Top, px(480.)),
            mode: Mode::OneAtATime,
            skipped: Vec::new(),
            focused: None,
            _data_subscription: subscription,
        };
        this.sync(cx);
        this
    }

    /// Makes the items again when the queue changed. The place in the list
    /// stays: after one entry is resolved, the user continues where they were
    /// and not at the top of the queue.
    fn sync(&mut self, cx: &mut Context<Self>) {
        let data = self.data.read(cx);
        if data.revision == self.revision {
            return;
        }
        self.revision = data.revision;
        let shape = shape(&data.queue);
        if shape == self.shape {
            return;
        }
        self.shape = shape;
        self.items = layout(&data.queue);
        let top = self.list.logical_scroll_top();
        self.list
            .splice(0..self.list.item_count(), self.items.len());
        self.list.scroll_to(top);
    }

    pub(crate) fn set_mode(&mut self, mode: Mode, cx: &mut Context<Self>) {
        self.mode = mode;
        cx.notify();
    }

    /// "Check it now" of the home: "One at a time" at that copy.
    pub fn focus_entry(&mut self, store_entry_id: &str, cx: &mut Context<Self>) {
        self.mode = Mode::OneAtATime;
        self.skipped.retain(|id| id != store_entry_id);
        self.focused = (!store_entry_id.is_empty()).then(|| store_entry_id.to_owned());
        cx.notify();
    }

    /// The screen opens again: the copies put for later come back.
    pub fn reopened(&mut self, cx: &mut Context<Self>) {
        self.skipped.clear();
        self.focused = None;
        cx.notify();
    }

    /// The copy that "One at a time" shows now, as a position in the queue.
    pub(crate) fn current(&self, cx: &App) -> Option<usize> {
        current(
            &self.data.read(cx).queue,
            self.focused.as_deref(),
            &self.skipped,
        )
    }

    /// "Later": nothing is written, and the next copy comes.
    pub(crate) fn later(&mut self, cx: &mut Context<Self>) {
        let Some(at) = self.current(cx) else {
            return;
        };
        let id = self.data.read(cx).queue[at].store_entry_id.clone();
        if self.focused.as_deref() == Some(id.as_str()) {
            self.focused = None;
        }
        self.skipped.push(id);
        cx.notify();
    }

    /// "Yes, the same" and "It is the other one": a manual link to `igdb_id`.
    fn confirm_one(&mut self, store_entry_id: String, igdb_id: i64, cx: &mut Context<Self>) {
        let id = store_entry_id.clone();
        self.act(
            Busy::Entry(store_entry_id),
            move |state| async move {
                commands::review_confirm(&state, id, igdb_id)
                    .await
                    .map_err(|error| error.to_string())
            },
            cx,
        );
    }

    fn choose(&mut self, entry: usize, igdb_id: i64, cx: &mut Context<Self>) {
        let Some(item) = self.data.read(cx).queue.get(entry) else {
            return;
        };
        let value = toggled(chosen(item, &self.touched), igdb_id);
        let key = item.store_entry_id.clone();
        self.touched.insert(key, value);
        cx.notify();
    }

    /// "clear selection": every entry says "not chosen", also the entries
    /// that came selected.
    fn clear_selection(&mut self, cx: &mut Context<Self>) {
        self.touched = self
            .data
            .read(cx)
            .queue
            .iter()
            .map(|item| (item.store_entry_id.clone(), None))
            .collect();
        // The rows out of view keep the height that they had: the list
        // measures them again.
        let top = self.list.logical_scroll_top();
        self.list
            .splice(0..self.list.item_count(), self.items.len());
        self.list.scroll_to(top);
        cx.notify();
    }

    /// Runs one resolution. When it ends, the application reads everything
    /// again: the queue, the summary and the library all change.
    fn act<Fut>(
        &mut self,
        busy: Busy,
        work: impl FnOnce(std::sync::Arc<crate::state::AppState>) -> Fut,
        cx: &mut Context<Self>,
    ) where
        Fut: std::future::Future<Output = Result<(), String>> + Send + 'static,
    {
        if self.busy.is_some() {
            return;
        }
        self.busy = Some(busy);
        self.error = None;
        cx.notify();
        backend::run(cx, work, |this, result: Result<(), String>, cx| {
            let batch = this.busy.take() == Some(Busy::Batch);
            match result {
                Ok(()) => {
                    if batch {
                        this.touched.clear();
                    }
                    this.data.update(cx, |data, cx| data.load(cx));
                }
                Err(error) => this.error = Some(error),
            }
            cx.notify();
        });
    }

    fn confirm_batch(&mut self, cx: &mut Context<Self>) {
        let decisions = decisions(&self.data.read(cx).queue, &self.touched);
        if decisions.is_empty() {
            return;
        }
        self.act(
            Busy::Batch,
            |state| async move {
                commands::review_confirm_many(&state, decisions)
                    .await
                    .map(|_| ())
                    .map_err(|error| error.to_string())
            },
            cx,
        );
    }

    fn without_metadata(&mut self, store_entry_id: String, cx: &mut Context<Self>) {
        let id = store_entry_id.clone();
        self.act(
            Busy::Entry(store_entry_id),
            |state| async move {
                commands::review_without_metadata(&state, id)
                    .await
                    .map_err(|error| error.to_string())
            },
            cx,
        );
    }

    fn open(&mut self, url: &str, cx: &mut Context<Self>) {
        if !links::open(url, cx) {
            self.error = Some(format!(
                "Could not open {url}: it is not a page that the application opens"
            ));
            cx.notify();
        }
    }

    fn render_item(&mut self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        match self.items.get(index).copied() {
            Some(Item::Group(group)) => self.render_group(group, cx),
            Some(Item::Entry(entry)) => self.render_row(entry, cx),
            // The items are made again before each draw. An item that is not
            // there draws nothing and does not stop the application.
            None => div().into_any_element(),
        }
    }

    /// The head of a group: its title, what to do with it, and the names of
    /// the columns.
    fn render_group(&self, group: Group, cx: &mut Context<Self>) -> AnyElement {
        let queue = &self.data.read(cx).queue;
        let ties = queue.iter().filter(|item| item.tie).count();
        let singles = queue.len() - ties;
        let (title, guidance) = match group {
            Group::Ties => (
                Some(format!("Equal scores ({ties})")),
                "The best candidates have the same score. Almost always they are the same \
                 record repeated in IGDB or editions of the same game, but not always: two \
                 different games can have the same name, and thus the application does not \
                 decide alone. The cover and the year tell them apart.",
            ),
            // Say what will occur at a click on the batch button. A
            // preselection with no words is the way to let somebody confirm
            // one hundred and fifty matches while they think that they confirm
            // only the matches that they touched.
            Group::Singles => (
                (ties > 0).then(|| format!("The remainder ({singles})")),
                "Here one candidate wins clearly, thus it comes already selected. Examine \
                 the \"will match with\" column and change what is not correct: nothing is \
                 written until you confirm.",
            ),
        };
        let selector = match group {
            Group::Ties => "review-group-ties",
            Group::Singles => "review-group-singles",
        };
        div()
            .debug_selector(move || selector.to_owned())
            .flex()
            .flex_col()
            .w_full()
            .gap(E_3)
            .when(group == Group::Singles && ties > 0, |head| head.pt(E_7))
            .children(title.map(|title| kit::heading(title, cx)))
            .child(
                kit::hint(guidance, cx)
                    .max_w(px(GUIDANCE_MAX))
                    .text_size(T_M)
                    .line_height(relative(1.5))
                    .mb(E_2),
            )
            .child(column_header(cx))
            .into_any_element()
    }

    fn render_row(&self, entry: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some(item) = self.data.read(cx).queue.get(entry).cloned() else {
            return div().into_any_element();
        };
        let theme = theme(cx).clone();
        let colours = &theme.colours;
        let id = chosen(&item, &self.touched);
        let selected = item
            .candidates
            .iter()
            .find(|candidate| Some(candidate.igdb_id) == id)
            .cloned();
        let others: Vec<ScoredCandidate> = item
            .candidates
            .iter()
            .filter(|candidate| Some(candidate.igdb_id) != id)
            .cloned()
            .collect();
        let busy = self.busy.is_some();

        // What the store says, which is what you must compare against.
        let source = cell().flex_1().min_w_0().child(
            div()
                .flex()
                .items_center()
                .gap(E_3)
                .child(cover(item.cover_url.as_deref(), SOURCE_COVER, cx))
                .child(
                    // A long store title breaks where it must and does
                    // not take the width of the other columns.
                    div()
                        .flex_1()
                        .min_w_0()
                        .font_weight(FontWeight::BOLD)
                        .child(item.title.clone()),
                ),
        );

        let store = cell().w(px(STORE_COLUMN)).child(
            div()
                .flex()
                .items_center()
                .gap(E_1)
                .child(
                    div()
                        .flex_none()
                        .min_w_0()
                        .px(E_1)
                        .rounded(theme.radius_s)
                        .border_1()
                        .border_color(colours.border)
                        .text_size(T_XS)
                        .text_color(colours.text_muted)
                        .truncate()
                        .child(item.store),
                )
                .children(item.store_url.clone().map(|url| {
                    Button::new("store-link", "↗")
                        .link()
                        .on_click(cx.listener(move |this, _, _, cx| this.open(&url, cx)))
                })),
        );

        let will_match = cell().w(px(CHOSEN_COLUMN)).child(match &selected {
            Some(candidate) => self.render_candidate(entry, candidate, true, true, 0, cx),
            None => kit::hint("not chosen", cx)
                .text_size(T_M)
                .debug_selector(move || format!("review-not-chosen-{entry}"))
                .into_any_element(),
        });

        let dash = || "—".to_owned();
        let year = number_cell(YEAR_COLUMN, &theme).child(
            selected
                .as_ref()
                .and_then(|candidate| candidate.release_year)
                .map_or_else(dash, |year| year.to_string()),
        );
        let similarity = number_cell(SIMILARITY_COLUMN, &theme).child(
            selected
                .as_ref()
                .map_or_else(dash, |candidate| percent(candidate.score)),
        );

        let mut other_cell = cell().w(px(OTHERS_COLUMN)).gap(E_2);
        if item.candidates.is_empty() {
            other_cell =
                other_cell.child(kit::hint("IGDB does not know this game.", cx).text_size(T_M));
        } else {
            // One below the other and not in a row: two do not fit beside
            // each other in this column, and in a column the covers align,
            // which is what makes two records with the same name comparable.
            for (at, candidate) in others.iter().enumerate() {
                other_cell = other_cell.child(self.render_candidate(
                    entry,
                    candidate,
                    false,
                    false,
                    at + 1,
                    cx,
                ));
            }
        }
        let entry_id = item.store_entry_id.clone();
        other_cell = other_cell.child(
            div().flex().child(
                Button::new(
                    "without-metadata",
                    "None: make a record with the title of the store",
                )
                .link()
                .disabled(busy)
                .on_click(
                    cx.listener(move |this, _, _, cx| this.without_metadata(entry_id.clone(), cx)),
                ),
            ),
        );

        let hover = colours.surface_accent;
        div()
            .id(("review-row", entry))
            .debug_selector(move || format!("review-row-{entry}"))
            .flex()
            // At the top and not in the centre: a row is the height of its
            // highest column, and with the cells in the centre the store entry
            // would go to the middle height, far from what it is compared
            // against.
            .items_start()
            .w_full()
            .border_b_1()
            .border_color(colours.border)
            // What stays to decide, marked: the equal scores and the entries
            // removed by hand, the only rows that the batch will not take.
            .bg(if selected.is_none() {
                colours.surface_backlog
            } else {
                colours.surface_raised
            })
            .hover(move |style| style.bg(hover))
            .text_size(T_M)
            .text_color(colours.text)
            .child(source)
            .child(store)
            .child(will_match)
            .child(year)
            .child(similarity)
            .child(other_cell)
            .into_any_element()
    }

    /// A candidate with what is necessary to recognise it in the application.
    ///
    /// The cover and the year are the only difference between two candidates
    /// with the same score, thus a candidate is a card and not a line of text.
    fn render_candidate(
        &self,
        entry: usize,
        candidate: &ScoredCandidate,
        is_chosen: bool,
        short: bool,
        at: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = theme(cx).clone();
        let colours = &theme.colours;
        let igdb_id = candidate.igdb_id;
        let (text, detail_start) = candidate_text(candidate, short);
        let detail_end = text.len();
        let highlights = (detail_start < detail_end)
            .then(|| {
                (
                    detail_start..detail_end,
                    HighlightStyle {
                        color: Some(colours.text_muted.into()),
                        ..Default::default()
                    },
                )
            })
            .into_iter();
        let accent = colours.accent;
        let hover_bg = colours.surface_accent;

        let card = div()
            .id(("candidate", at))
            .debug_selector(move || format!("review-candidate-{entry}-{igdb_id}"))
            .flex()
            .items_center()
            .gap(E_3)
            .w_full()
            .min_h(px(56.))
            .px(E_3)
            .py(E_2)
            .rounded(theme.radius_m)
            .cursor_pointer()
            .text_color(colours.text)
            .when(is_chosen, |card| {
                // The chosen card has the strong edge of the outline that it
                // had: two pixels inside its box.
                card.border_2()
                    .border_color(accent)
                    .bg(colours.surface_accent)
            })
            .when(!is_chosen, |card| {
                card.border_1()
                    .border_color(colours.border_strong)
                    .bg(colours.surface)
                    .hover(move |style| style.border_color(accent).bg(hover_bg))
            })
            .child(cover(candidate.cover_url.as_deref(), CANDIDATE_COVER, cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(StyledText::new(SharedString::from(text)).with_highlights(highlights)),
            )
            .on_click(cx.listener(move |this, _, _, cx| this.choose(entry, igdb_id, cx)));

        // A separate control and not a link inside the card: the card is the
        // choice, and the link only opens the record in IGDB. Absent when IGDB
        // published no slug: without it there is no page to go to.
        let look = candidate.slug.clone().map(|slug| {
            let url = format!("{IGDB_GAME_URL}{slug}");
            div().flex().child(
                Button::new(("igdb-link", at), "IGDB ↗")
                    .link()
                    .on_click(cx.listener(move |this, _, _, cx| this.open(&url, cx))),
            )
        });

        // The card and its link one below the other: beside each other they
        // do not fit in the column of the chosen candidate.
        div()
            .flex()
            .flex_col()
            .items_start()
            .w_full()
            .gap(E_1)
            .child(card)
            .children(look)
            .into_any_element()
    }

    /// "One at a time": one question, with the copy of the store at the left
    /// and the best IGDB record at the right.
    fn render_one(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = theme(cx).clone();
        let colours = &theme.colours;
        let (item, position, total) = {
            let queue = &self.data.read(cx).queue;
            match self.current(cx) {
                Some(at) => (Some(queue[at].clone()), at + 1, queue.len()),
                None => (None, 0, queue.len()),
            }
        };
        let Some(item) = item else {
            return div()
                .debug_selector(|| "review-all-later".into())
                .flex()
                .flex_col()
                .gap(E_3)
                .child(kit::heading("Every copy is for later", cx))
                .child(kit::hint(
                    "They count as yours in every answer until you check them. They come back \
                     when you open Review again.",
                    cx,
                ))
                .child(
                    div().flex().child(
                        Button::new("review-start-again", "Start again")
                            .link()
                            .on_click(cx.listener(|this, _, _, cx| this.reopened(cx))),
                    ),
                )
                .into_any_element();
        };
        let busy = self.busy.is_some();
        let best = item.candidates.first().cloned();
        let second = item.candidates.get(1).cloned();
        let id = item.store_entry_id.clone();

        let mut side = |kicker: String, title: String, detail: String, url: Option<String>| {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w(px(240.))
                .gap(E_2)
                .p(E_4)
                .rounded(theme.radius_m)
                .border_1()
                .border_color(colours.border)
                .bg(colours.surface_raised)
                .child(cover(url.as_deref(), CANDIDATE_COVER, cx))
                .child(kit::hint(kicker, cx))
                .child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .text_color(colours.text)
                        .child(title),
                )
                .child(kit::hint(detail, cx))
        };
        let store_side = side(
            format!("Your {} library", crate::ui::data::store_name(item.store)),
            item.title.clone(),
            format!("Copy on {}", crate::ui::data::store_name(item.store)),
            item.cover_url.clone(),
        );
        let igdb_side = match &best {
            Some(best) => side(
                format!("IGDB · best of {}", item.candidates.len()),
                best.name.clone(),
                {
                    let mut detail = best
                        .release_year
                        .map_or_else(|| "year unknown".to_owned(), |year| year.to_string());
                    if let Some(second) = &second {
                        detail.push_str(&format!(
                            " · the other candidate is {}{}",
                            second.name,
                            second
                                .release_year
                                .map(|year| format!(" ({year})"))
                                .unwrap_or_default()
                        ));
                    }
                    detail
                },
                best.cover_url.clone(),
            ),
            None => side(
                "IGDB".to_owned(),
                "IGDB does not know this game".to_owned(),
                "\"Neither\" makes a record with the title of the store.".to_owned(),
                None,
            ),
        };

        let mut answers = kit::row().flex_wrap();
        if let Some(best) = &best {
            let (entry, igdb) = (id.clone(), best.igdb_id);
            answers =
                answers.child(
                    Button::new("review-one-yes", "Yes, the same")
                        .primary()
                        .disabled(busy)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.confirm_one(entry.clone(), igdb, cx)
                        })),
                );
        }
        if let Some(second) = &second {
            let (entry, igdb) = (id.clone(), second.igdb_id);
            answers =
                answers.child(
                    Button::new("review-one-other", "It is the other one")
                        .disabled(busy)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.confirm_one(entry.clone(), igdb, cx)
                        })),
                );
        }
        let entry = id.clone();
        answers = answers
            .child(
                Button::new("review-one-neither", "Neither")
                    .disabled(busy)
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.without_metadata(entry.clone(), cx)),
                    ),
            )
            .child(
                Button::new("review-one-later", "Later — it still counts as yours")
                    .link()
                    .disabled(busy)
                    .on_click(cx.listener(|this, _, _, cx| this.later(cx))),
            );

        div()
            .debug_selector(|| "review-one".into())
            .flex()
            .flex_col()
            .flex_none()
            .gap(E_4)
            .max_w(px(GUIDANCE_MAX))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(kit::heading("Is this the same game?", cx))
                    .child(kit::hint(format!("{position} of {total}"), cx)),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(E_4)
                    .child(store_side)
                    .child(
                        div()
                            .text_size(T_L)
                            .text_color(colours.text_muted)
                            .child("=?"),
                    )
                    .child(igdb_side),
            )
            .child(answers)
            .child(kit::hint(
                "The two first buttons write a link, as the review does now. \"Neither\" \
                 makes a record with the title of the store. \"Later\" writes nothing.",
                cx,
            ))
            .into_any_element()
    }

    /// The two modes, as two buttons.
    fn render_modes(&self, cx: &mut Context<Self>) -> Div {
        kit::row()
            .child(
                Button::new("review-mode-one", "One at a time")
                    .toggle(self.mode == Mode::OneAtATime)
                    .on_click(cx.listener(|this, _, _, cx| this.set_mode(Mode::OneAtATime, cx))),
            )
            .child(
                Button::new("review-mode-all", "All")
                    .toggle(self.mode == Mode::All)
                    .on_click(cx.listener(|this, _, _, cx| this.set_mode(Mode::All, cx))),
            )
    }

    fn render_empty(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = theme(cx);
        div()
            .debug_selector(|| "review-empty".into())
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
                    .child("Review queue is clear"),
            )
            .child(
                div()
                    .text_size(T_M)
                    .line_height(relative(1.5))
                    .text_color(theme.colours.text_muted)
                    .child(
                        "There is nothing to review. Synchronise a store or run Match when you \
                         have new records.",
                    ),
            )
            .into_any_element()
    }

    /// The bar of the batch. It is out of the list, thus it stays in view while
    /// you go through a queue of more than one screen.
    fn render_command_bar(&self, count: usize, cx: &mut Context<Self>) -> Div {
        let theme = theme(cx);
        div()
            .debug_selector(|| "review-command-bar".into())
            .flex()
            .flex_none()
            .flex_wrap()
            .items_center()
            .gap(E_4)
            .px(E_4)
            .py(E_3)
            .rounded(theme.radius_m)
            .border_1()
            .border_color(theme.colours.border)
            .bg(theme.colours.surface_raised)
            .child(
                Button::new(
                    "review-confirm",
                    confirm_label(count, self.busy == Some(Busy::Batch)),
                )
                .primary()
                .disabled(self.busy.is_some())
                .on_click(cx.listener(|this, _, _, cx| this.confirm_batch(cx))),
            )
            .child(
                Button::new("review-clear", "clear selection")
                    .link()
                    .on_click(cx.listener(|this, _, _, cx| this.clear_selection(cx))),
            )
    }
}

impl Render for ReviewScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The data can change between the notice and the draw.
        self.sync(cx);
        let (count, decisions) = {
            let queue = &self.data.read(cx).queue;
            (queue.len(), decisions(queue, &self.touched).len())
        };

        let root = div()
            .key_context("Review")
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .gap(E_4);
        if count == 0 {
            return root.child(self.render_empty(cx));
        }

        let mut root = root
            .child(kit::title(format!("To review ({count})"), cx).flex_none())
            .child(kit::hint(
                format!(
                    "{count} {} not joined to a game. They count as yours in every answer \
                     until you check them.",
                    if count == 1 { "copy is" } else { "copies are" }
                ),
                cx,
            ))
            .child(self.render_modes(cx).flex_none());
        if let Some(error) = self.error.clone() {
            root = root.child(
                kit::error_text(error, cx)
                    .flex_none()
                    .debug_selector(|| "review-error".into()),
            );
        }
        if self.mode == Mode::OneAtATime {
            return root.child(self.render_one(cx));
        }
        if decisions > 0 {
            root = root.child(self.render_command_bar(decisions, cx));
        }

        // The names of the columns stay in view while the rows of a group go
        // under them, as a sticky header did. The head of a group has its own
        // names, thus they show here only when a row is at the top.
        let top = self.list.logical_scroll_top().item_ix;
        let sticky = matches!(self.items.get(top), Some(Item::Entry(_)));

        // The table is wider than a narrow window: then it scrolls in its box
        // to the side, and the list inside it is the one region that scrolls
        // down.
        let mut viewport = div()
            .id("review-viewport")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_x_scroll();
        viewport.style().restrict_scroll_to_axis = Some(true);

        root.child(
            viewport.child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .min_w(px(TABLE_MIN))
                    .max_w(px(TABLE_MAX))
                    .child(
                        list(
                            self.list.clone(),
                            cx.processor(|this, index: usize, _, cx| this.render_item(index, cx)),
                        )
                        .flex_1()
                        .min_h_0()
                        .w_full(),
                    )
                    .when(sticky, |table| {
                        table.child(
                            div()
                                .debug_selector(|| "review-sticky-header".into())
                                .absolute()
                                .top_0()
                                .left_0()
                                .w_full()
                                .child(column_header(cx)),
                        )
                    }),
            ),
        )
    }
}

/// The names of the columns. Both groups have the same columns, thus one
/// header serves the two.
fn column_header(cx: &App) -> Div {
    let theme = theme(cx);
    let colours = &theme.colours;
    let name = |label: &str| {
        div()
            .px(E_3)
            .py(E_2)
            .whitespace_nowrap()
            .overflow_hidden()
            .child(label.to_uppercase())
    };
    div()
        .debug_selector(|| "review-header".into())
        .flex()
        .w_full()
        .bg(colours.surface_sunken)
        .border_b_2()
        .border_color(colours.border_strong)
        .text_size(T_XS)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(colours.text_muted)
        .child(name("In the store").flex_1().min_w_0())
        .child(name("Store").flex_none().w(px(STORE_COLUMN)))
        .child(name("Will match with").flex_none().w(px(CHOSEN_COLUMN)))
        .child(
            name("Year")
                .flex()
                .justify_end()
                .flex_none()
                .w(px(YEAR_COLUMN)),
        )
        .child(
            name("Similarity")
                .flex()
                .justify_end()
                .flex_none()
                .w(px(SIMILARITY_COLUMN)),
        )
        .child(name("Other IGDB records").flex_none().w(px(OTHERS_COLUMN)))
}

/// A cell of a row, at the top of the row.
fn cell() -> Div {
    div().flex().flex_col().flex_none().p(E_3)
}

/// A cell of numbers: at the right and with digits of the same width, because
/// you compare numbers vertically.
fn number_cell(width: f32, theme: &crate::ui::theme::Theme) -> Div {
    cell()
        .w(px(width))
        .items_end()
        .whitespace_nowrap()
        .font_family(theme.font_mono.clone())
}

/// A cover, or the space of a cover that does not exist.
///
/// IGDB has records with no cover, and several of them are exactly the
/// duplicates that you must tell apart. Without a space of the same size, a
/// candidate with no cover stays as a low pill beside a high card and you can
/// no longer read the row quickly, which is exactly what the covers are for.
fn cover(url: Option<&str>, (width, height): (f32, f32), cx: &mut App) -> AnyElement {
    let theme = theme(cx).clone();
    let colours = &theme.colours;
    let frame = div()
        .flex_none()
        .w(px(width))
        .h(px(height))
        .rounded(theme.radius_s)
        .overflow_hidden()
        .border_1()
        .border_color(colours.border);
    match url.map(|url| art(url, cx)) {
        Some(Art::Ready(image)) => frame
            .child(img(image).size_full().object_fit(ObjectFit::Cover))
            .into_any_element(),
        Some(Art::Loading) => frame.bg(colours.placeholder).into_any_element(),
        Some(Art::Failed) | None => frame
            .border_dashed()
            .bg(colours.placeholder)
            .into_any_element(),
    }
}

#[cfg(test)]
mod tests {
    use domain::EntryKind;
    use gpui::{TestAppContext, VisualTestContext};

    use super::*;
    use crate::ui::testing::{draw, init, wait_until};

    fn candidate(igdb_id: i64, name: &str, score: f64, year: Option<i32>) -> ScoredCandidate {
        ScoredCandidate {
            igdb_id,
            name: name.to_owned(),
            score,
            release_year: year,
            cover_url: None,
            slug: None,
        }
    }

    /// Two records with the same score: the most common reason to come to the
    /// queue.
    fn tie() -> ReviewItem {
        ReviewItem {
            store_entry_id: "11111111-1111-7111-8111-111111111111".to_owned(),
            store: "steam",
            title: "LIMBO".to_owned(),
            cover_url: None,
            store_url: None,
            kind: EntryKind::Owned,
            tie: true,
            candidates: vec![
                ScoredCandidate {
                    slug: Some("limbo".to_owned()),
                    ..candidate(1, "Limbo", 1., Some(2010))
                },
                candidate(2, "Limbo", 1., Some(2011)),
            ],
        }
    }

    /// An entry in which one candidate wins clearly: it comes already
    /// selected.
    fn clear() -> ReviewItem {
        ReviewItem {
            store_entry_id: "22222222-2222-7222-8222-222222222222".to_owned(),
            store: "gog",
            title: "Another game".to_owned(),
            cover_url: None,
            store_url: None,
            kind: EntryKind::Owned,
            tie: false,
            candidates: vec![
                candidate(3, "Another game", 0.95, Some(2015)),
                candidate(4, "Another game, but of 2009", 0.72, Some(2009)),
            ],
        }
    }

    #[test]
    fn what_wins_clearly_comes_already_selected_and_what_is_equal_does_not() {
        let touched = Touched::new();
        assert_eq!(chosen(&tie(), &touched), None);
        assert_eq!(chosen(&clear(), &touched), Some(3));
        // And the batch takes only the entry that comes selected.
        assert_eq!(
            decisions(&[tie(), clear()], &touched),
            [(clear().store_entry_id, 3)]
        );
    }

    #[test]
    fn the_batch_writes_what_the_column_shows_not_what_was_touched() {
        let mut touched = Touched::new();
        let item = clear();
        touched.insert(
            item.store_entry_id.clone(),
            toggled(chosen(&item, &touched), 4),
        );
        assert_eq!(chosen(&item, &touched), Some(4));
        assert_eq!(
            decisions(std::slice::from_ref(&item), &touched),
            [(item.store_entry_id, 4)]
        );
    }

    /// It is the only way to say "not this one" without you say which one,
    /// and it is necessary to leave one entry unresolved while the others are
    /// confirmed.
    #[test]
    fn to_remove_the_record_that_came_selected_leaves_the_entry_out_of_the_batch() {
        let mut touched = Touched::new();
        let item = clear();
        touched.insert(
            item.store_entry_id.clone(),
            toggled(chosen(&item, &touched), 3),
        );
        assert_eq!(chosen(&item, &touched), None);
        assert!(decisions(&[item], &touched).is_empty());
    }

    #[test]
    fn a_record_that_is_no_longer_a_candidate_is_not_a_choice() {
        let mut touched = Touched::new();
        let item = clear();
        touched.insert(item.store_entry_id.clone(), Some(99));
        assert_eq!(chosen(&item, &touched), None);
    }

    #[test]
    fn the_equal_scores_come_in_a_group_before_the_others() {
        let queue = [clear(), tie()];
        assert_eq!(
            layout(&queue),
            [
                Item::Group(Group::Ties),
                Item::Entry(1),
                Item::Group(Group::Singles),
                Item::Entry(0),
            ]
        );
        assert_eq!(
            layout(&[clear()]),
            [Item::Group(Group::Singles), Item::Entry(0)]
        );
        assert_eq!(layout(&[]), []);
    }

    #[test]
    fn the_words_of_the_batch_and_of_a_candidate() {
        assert_eq!(confirm_label(1, false), "Confirm 1 match");
        assert_eq!(confirm_label(2, false), "Confirm 2 matches");
        assert_eq!(confirm_label(2, true), "Confirming…");
        assert_eq!(percent(0.954), "95%");
        assert_eq!(percent(0.955), "96%");

        // The chosen column has the year and the similarity in their own
        // columns, thus the card says only the name.
        let limbo = candidate(1, "Limbo", 1., Some(2010));
        assert_eq!(candidate_text(&limbo, true), ("Limbo".to_owned(), 5));
        assert_eq!(
            candidate_text(&limbo, false),
            ("Limbo · 2010 · 100%".to_owned(), 5)
        );
        let no_year = candidate(2, "Limbo", 0.5, None);
        assert_eq!(candidate_text(&no_year, false).0, "Limbo · 50%");
    }

    fn open_screen(
        queue: Vec<ReviewItem>,
        cx: &mut TestAppContext,
    ) -> (
        gpui::WindowHandle<ReviewScreen>,
        Entity<ReviewScreen>,
        Entity<Data>,
    ) {
        let data = cx.new(|_| {
            let mut data = Data::default();
            data.queue = queue;
            data.revision = 1;
            data
        });
        let for_screen = data.clone();
        let window = cx.add_window(|window, cx| ReviewScreen::new(for_screen, window, cx));
        let screen = window.root(cx).expect("the screen");
        (window, screen, data)
    }

    /// The batch of today: the tests of the table start there, because the
    /// screen opens at "One at a time".
    fn screen_with(
        queue: Vec<ReviewItem>,
        cx: &mut TestAppContext,
    ) -> (
        gpui::WindowHandle<ReviewScreen>,
        Entity<ReviewScreen>,
        Entity<Data>,
    ) {
        let (window, screen, data) = open_screen(queue, cx);
        screen.update(cx, |screen, cx| screen.set_mode(Mode::All, cx));
        (window, screen, data)
    }

    #[gpui::test]
    fn an_empty_queue_shows_the_empty_message(cx: &mut TestAppContext) {
        let _dir = init(cx);
        let (window, _, _) = screen_with(Vec::new(), cx);
        draw(cx, window.into());
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        assert!(cx.debug_bounds("review-empty").is_some());
        assert!(cx.debug_bounds("review-header").is_none());
    }

    #[gpui::test]
    fn the_queue_draws_its_groups_and_a_batch_of_what_is_selected(cx: &mut TestAppContext) {
        let _dir = init(cx);
        let (window, screen, _) = screen_with(vec![tie(), clear()], cx);
        draw(cx, window.into());
        screen.read_with(cx, |screen, _| {
            // Two heads and two rows.
            assert_eq!(screen.list.item_count(), 4);
        });
        let mut vcx = VisualTestContext::from_window(window.into(), cx);
        assert!(vcx.debug_bounds("review-group-ties").is_some());
        assert!(vcx.debug_bounds("review-group-singles").is_some());
        // The tie says "not chosen", the clear entry shows its record.
        assert!(vcx.debug_bounds("review-not-chosen-0").is_some());
        assert!(vcx.debug_bounds("review-not-chosen-1").is_none());
        assert!(vcx.debug_bounds("review-candidate-1-3").is_some());
        assert!(vcx.debug_bounds("review-command-bar").is_some());
        // The rows are as wide as the table, at least: they do not shrink to
        // a narrow window.
        let row = vcx.debug_bounds("review-row-0").expect("a row");
        assert!(row.size.width >= px(TABLE_MIN), "{:?}", row.size);

        // A click on the chosen record removes it, and nothing stays to
        // confirm. The bounds of a frame stay in the test context after the
        // frame, thus what goes away is asserted on the state and not on the
        // bounds.
        let decided = |cx: &mut TestAppContext| {
            screen.read_with(cx, |screen, cx| {
                decisions(&screen.data.read(cx).queue, &screen.touched)
            })
        };
        window
            .update(cx, |screen, _, cx| screen.choose(1, 3, cx))
            .expect("the window");
        draw(cx, window.into());
        let mut vcx = VisualTestContext::from_window(window.into(), cx);
        assert!(vcx.debug_bounds("review-not-chosen-1").is_some());
        assert_eq!(decided(cx), []);

        // A choice in the tie offers the batch again.
        window
            .update(cx, |screen, _, cx| screen.choose(0, 1, cx))
            .expect("the window");
        draw(cx, window.into());
        assert_eq!(decided(cx), [(tie().store_entry_id, 1)]);

        // "clear selection" leaves every entry not chosen, also the entries
        // that came selected.
        window
            .update(cx, |screen, _, cx| screen.clear_selection(cx))
            .expect("the window");
        draw(cx, window.into());
        assert_eq!(decided(cx), []);
        screen.read_with(cx, |screen, cx| {
            for item in &screen.data.read(cx).queue {
                assert_eq!(chosen(item, &screen.touched), None);
            }
        });
    }

    /// A narrow window does not compress the columns: the table keeps its
    /// minimum and scrolls to the side in its box. And when a row is at the
    /// top, the names of the columns stay above it.
    #[gpui::test]
    fn a_narrow_window_keeps_the_table_and_the_names_of_the_columns(cx: &mut TestAppContext) {
        let _dir = init(cx);
        let (window, screen, _) = screen_with(vec![tie(), clear()], cx);
        VisualTestContext::from_window(window.into(), cx)
            .simulate_resize(gpui::size(px(720.), px(480.)));
        draw(cx, window.into());
        let mut vcx = VisualTestContext::from_window(window.into(), cx);
        let row = vcx.debug_bounds("review-row-0").expect("a row");
        assert!(row.size.width >= px(TABLE_MIN), "{:?}", row.size);
        assert!(vcx.debug_bounds("review-sticky-header").is_none());

        screen.read_with(cx, |screen, _| {
            screen.list.scroll_to(gpui::ListOffset {
                item_ix: 1,
                offset_in_item: px(0.),
            });
        });
        draw(cx, window.into());
        let mut vcx = VisualTestContext::from_window(window.into(), cx);
        let header = vcx.debug_bounds("review-sticky-header").expect("the names");
        let row = vcx.debug_bounds("review-row-0").expect("a row");
        assert_eq!(header.origin.y, row.origin.y, "{header:?} {row:?}");
    }

    #[gpui::test]
    fn a_queue_that_changes_makes_the_list_again(cx: &mut TestAppContext) {
        let _dir = init(cx);
        let (window, screen, data) = screen_with(vec![clear()], cx);
        draw(cx, window.into());
        screen.read_with(cx, |screen, _| assert_eq!(screen.list.item_count(), 2));
        data.update(cx, |data, cx| {
            data.queue.push(tie());
            data.revision += 1;
            cx.notify();
        });
        cx.run_until_parked();
        screen.read_with(cx, |screen, _| assert_eq!(screen.list.item_count(), 4));
        draw(cx, window.into());
    }

    /// The entry is not in the library of the test, thus the use case
    /// refuses it before it asks the network for anything.
    #[gpui::test]
    fn an_error_of_a_resolution_shows_and_the_queue_is_ready_again(cx: &mut TestAppContext) {
        let _dir = init(cx);
        let (window, screen, _) = screen_with(vec![clear()], cx);
        screen.update(cx, |screen, cx| {
            screen.without_metadata(clear().store_entry_id, cx);
            assert_eq!(screen.busy, Some(Busy::Entry(clear().store_entry_id)));
            // One resolution at a time.
            screen.confirm_batch(cx);
            assert_eq!(screen.busy, Some(Busy::Entry(clear().store_entry_id)));
        });
        wait_until(cx, |cx| {
            screen.read_with(cx, |screen, _| screen.busy.is_none())
        });
        screen.read_with(cx, |screen, _| {
            assert!(
                screen
                    .error
                    .as_deref()
                    .is_some_and(|error| error.contains("no longer exists")),
                "{:?}",
                screen.error
            );
        });
        draw(cx, window.into());
        let mut vcx = VisualTestContext::from_window(window.into(), cx);
        assert!(vcx.debug_bounds("review-error").is_some());
    }

    #[gpui::test]
    fn one_at_a_time_later_writes_nothing_and_shows_the_next(cx: &mut TestAppContext) {
        let _dir = init(cx);
        let (window, screen, data) = open_screen(vec![tie(), clear()], cx);
        draw(cx, window.into());
        screen.read_with(cx, |screen, cx| {
            assert_eq!(screen.mode, Mode::OneAtATime);
            assert_eq!(screen.current(cx), Some(0));
        });
        let before = data.read_with(cx, |data, _| (data.revision, data.queue.len()));

        screen.update(cx, |screen, cx| screen.later(cx));
        draw(cx, window.into());

        screen.read_with(cx, |screen, cx| {
            assert_eq!(screen.current(cx), Some(1));
            assert!(screen.busy.is_none(), "nothing was sent");
        });
        assert_eq!(
            data.read_with(cx, |data, _| (data.revision, data.queue.len())),
            before
        );

        // The last one for later: the screen says so, and the copies come
        // back when the screen is opened again.
        screen.update(cx, |screen, cx| screen.later(cx));
        draw(cx, window.into());
        screen.read_with(cx, |screen, cx| assert_eq!(screen.current(cx), None));
        let mut vcx = VisualTestContext::from_window(window.into(), cx);
        assert!(vcx.debug_bounds("review-all-later").is_some());
        screen.update(&mut vcx, |screen, cx| screen.reopened(cx));
        screen.read_with(&vcx, |screen, cx| assert_eq!(screen.current(cx), Some(0)));
    }

    #[gpui::test]
    fn check_it_now_opens_the_question_of_that_copy(cx: &mut TestAppContext) {
        let _dir = init(cx);
        let (window, screen, _) = screen_with(vec![tie(), clear()], cx);
        let id = clear().store_entry_id;

        screen.update(cx, |screen, cx| screen.focus_entry(&id, cx));
        draw(cx, window.into());

        screen.read_with(cx, |screen, cx| {
            assert_eq!(screen.mode, Mode::OneAtATime);
            assert_eq!(screen.current(cx), Some(1));
        });
        let mut vcx = VisualTestContext::from_window(window.into(), cx);
        assert!(vcx.debug_bounds("review-one").is_some());
    }

    #[gpui::test]
    fn all_is_the_batch_of_today(cx: &mut TestAppContext) {
        let _dir = init(cx);
        let (window, screen, _) = open_screen(vec![tie(), clear()], cx);
        screen.update(cx, |screen, cx| screen.set_mode(Mode::All, cx));
        draw(cx, window.into());

        let mut vcx = VisualTestContext::from_window(window.into(), cx);
        assert!(vcx.debug_bounds("review-group-ties").is_some());
        assert!(vcx.debug_bounds("review-command-bar").is_some());
        // The first frame drew "One at a time", and gpui 0.2.2 keeps its
        // bounds: the absence is asserted on the state.
        screen.read_with(&vcx, |screen, _| assert_eq!(screen.mode, Mode::All));
    }
}
