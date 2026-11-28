//! The answer to "Do I have it?", pure and with no window.
//!
//! The question is the moment before a purchase, thus the cost of each error
//! is not the same in the two directions. A false "you do not have it" costs
//! money: the user buys a second copy. A false "you have it" costs trust: the
//! user looks in a store and finds nothing, and the evidence rows repair it.
//! Thus, when the data cannot decide, each rule here errs towards "you have
//! it — check", and says why.
//!
//! The answer reads only what is on this computer: the rows of the library,
//! the copies that wait in the review queue, the list of the Steam family, the
//! Luna catalogue and the kept prices. The two questions to the network — which
//! game IGDB names, and what a game that is not wished costs — come after it,
//! and [`with_igdb`] adds the first one.
//!
//! The titles are compared with [`domain::matching::normalize`], the rule of
//! the matching, of Luna and of the family. Two equal keys are the same game:
//! an edition is the same game, because the packaging suffixes go. One word
//! more or one word less at the end is a **close name** — a remaster, a sequel
//! number, a subtitle — and a close name is shown beside the answer and is
//! never its verdict. There is no similarity with a threshold here: it would
//! say "you own it" for the remaster.
//!
//! As the rest of `view`, the answer holds positions in the slices that it
//! read, and not copies of the rows.

use domain::matching::{MatchDecision, decide_by_title, normalize};
use domain::{Candidate, EntryKind, FamilyApp, FamilyIndex, LunaIndex, LunaOffer};
use storage::repositories::{LibraryRow, PriceRow};

use super::filters::is_no_longer_in_store;
use super::freshness::{Age, age_label};
use super::prices::has_pc_price;
use super::prices::money;
use super::text::{fold, folded};
use super::time_to_beat::{durations, format_duration, submissions_label};
use super::wishlist::{SaleGroup, sale_groups};
use crate::commands::ReviewItem;

/// What the answer reads. Each field is a list that the window already holds.
#[derive(Debug, Clone, Copy)]
pub struct Sources<'a> {
    pub rows: &'a [LibraryRow],
    /// The copies with no record yet: the review queue.
    pub queue: &'a [ReviewItem],
    /// The games that the Steam family can lend.
    pub family: &'a [FamilyApp],
    /// The Luna catalogue that Prime includes.
    pub luna: &'a [LunaOffer],
    /// The domain of the Luna page, `None` when Luna is switched off.
    pub luna_site: Option<&'a str>,
    pub prices: &'a [PriceRow],
    /// A synchronisation, or the matching after it, runs now: the copies of
    /// the stores are being read.
    pub reading: bool,
}

/// How a title fits the question.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    /// The same normalised title: the same game, an edition included.
    Exact,
    /// One word more or one word less at the end: a remaster, a sequel, a
    /// subtitle. Never the verdict.
    Close,
}

/// How `title` fits a question whose normalised key is `question_key`.
///
/// A key that is empty fits nothing: a title of symbols only would otherwise
/// fit every other title of symbols only.
pub fn fit(question_key: &str, title: &str) -> Option<Fit> {
    fit_keys(question_key, &normalize(title))
}

fn fit_keys(question_key: &str, title_key: &str) -> Option<Fit> {
    if question_key.is_empty() || title_key.is_empty() {
        return None;
    }
    if question_key == title_key {
        return Some(Fit::Exact);
    }
    let one_word_more = |short: &str, long: &str| {
        long.strip_prefix(short)
            .and_then(|rest| rest.strip_prefix(' '))
            .is_some_and(|rest| !rest.is_empty() && !rest.contains(' '))
    };
    (one_word_more(question_key, title_key) || one_word_more(title_key, question_key))
        .then_some(Fit::Close)
}

/// How the title of a copy of the review queue fits the question.
///
/// The rule of [`fit`], and one more: a title that starts with all of the
/// words of a question of two words or more is a close name. A store writes
/// more words on a copy than the name of the game ("Starfall Drift Remastered
/// Edition"), and a copy with no record is the one case where the user can be
/// about to buy the game that they already have. The wider rule errs towards
/// "check".
pub fn queue_fit(question_key: &str, title: &str) -> Option<Fit> {
    queue_fit_keys(question_key, &normalize(title))
}

fn queue_fit_keys(question_key: &str, title_key: &str) -> Option<Fit> {
    fit_keys(question_key, title_key).or_else(|| {
        let two_words = question_key.contains(' ');
        let starts = title_key
            .strip_prefix(question_key)
            .is_some_and(|rest| rest.starts_with(' '));
        (two_words && starts).then_some(Fit::Close)
    })
}

/// The first line of the answer.
///
/// The variants are in the order in which they win: the first one that is
/// true is the verdict, and the others that are true go to [`Answer::also`].
/// Good news comes first, because the user is about to pay: what costs nothing
/// (you own it, you can borrow it, Prime gives it) goes before what costs
/// money (a wish that waits). "Check" goes above "you own it", because it is
/// the one case where a quick read of the first line can buy the wrong game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Verdict {
    /// The data cannot decide: see [`Answer::check`].
    Check,
    /// A live owned copy has the title, in a record or in the review queue.
    Owned,
    /// A record with the title left every store: "it was here", never "no".
    WasHere,
    /// A member of the Steam family can lend it.
    Borrow,
    /// It is in the Luna catalogue that Prime includes.
    OnLuna,
    /// It is in the wishlist, of a store or by hand.
    Wished,
    /// None of the lists has it. `yet` is true while the stores are being
    /// read: a game bought last night can be in the copies that come in.
    NotFound { yet: bool },
}

/// Why the answer says "check".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckReason {
    /// A copy of the review queue has a close name: it is not joined to a
    /// game yet, thus it can be the very game that the user is about to buy.
    Unchecked,
    /// The only owned matches are close names.
    OnlyClose,
    /// IGDB knows two games with this name, and one of them is owned.
    TwoGames,
}

/// A copy of the review queue that fits the question.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unchecked {
    /// The position in [`Sources::queue`].
    pub at: usize,
    pub fit: Fit,
}

/// What is also true, below the verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Also {
    /// A verdict that is true and lost to a better one.
    Verdict(Verdict),
    /// A record with a close name, as a position in [`Sources::rows`].
    CloseRecord(usize),
    /// A copy of the queue with a close name that does not make the verdict:
    /// a wish.
    CloseUnchecked(usize),
    /// A game of the family with a close name: someone else's game.
    CloseFamily(usize),
    /// A game of Luna with a close name.
    CloseLuna(usize),
}

/// Each list that the answer looked in, with its size. A "no" must say what
/// it is a "no" about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LookedIn {
    /// The records with a live owned copy.
    pub library: usize,
    /// The owned copies that wait in the review queue.
    pub unchecked: usize,
    /// The records with a live wish.
    pub wishes: usize,
    pub family: usize,
    /// The size of the catalogue, `None` when Luna is switched off.
    pub luna: Option<usize>,
}

impl LookedIn {
    /// "Your library (486 games, 3 unchecked copies) · your wishlist (38
    /// wishes) · your Steam family (212 games) · Luna (96 games)".
    pub fn label(&self) -> String {
        let library = match self.unchecked {
            0 => format!("Your library ({})", games(self.library)),
            1 => format!("Your library ({}, 1 unchecked copy)", games(self.library)),
            n => format!(
                "Your library ({}, {n} unchecked copies)",
                games(self.library)
            ),
        };
        let wishes = match self.wishes {
            1 => "your wishlist (1 wish)".to_owned(),
            n => format!("your wishlist ({n} wishes)"),
        };
        let family = format!("your Steam family ({})", games(self.family));
        let luna = self.luna.map_or_else(
            || "Luna (switched off)".to_owned(),
            |size| format!("Luna ({})", games(size)),
        );
        format!("{library} · {wishes} · {family} · {luna}")
    }
}

fn games(count: usize) -> String {
    match count {
        1 => "1 game".to_owned(),
        n => format!("{n} games"),
    }
}

/// What the price provider must be asked, when it must be asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriceQuestion {
    pub title: String,
    /// The Steam appid of a game of the family: the provider finds a game by
    /// it with no doubt about the title.
    pub steam_app_id: Option<String>,
}

/// The game that IGDB names, or the two that it cannot tell apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Named {
    /// One game.
    One(Pick),
    /// Two games whose names fit the question, side by side.
    Two([Pick; 2]),
}

/// One record of IGDB, and the record of the library that has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pick {
    pub igdb_id: i64,
    pub name: String,
    pub release_year: Option<i32>,
    /// The record of the library with this IGDB identity and a live owned
    /// copy, as a position in [`Sources::rows`].
    pub owned: Option<usize>,
}

/// The answer to one question. Each field holds positions in the lists of the
/// [`Sources`] that made it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    /// The question as the user typed it.
    pub question: String,
    pub verdict: Verdict,
    /// Why, when the verdict is [`Verdict::Check`].
    pub check: Option<CheckReason>,
    /// The records with the title and a live owned copy. Two records of one
    /// game that are not unified are both here: the answer joins by the
    /// question, not by the record.
    pub owned: Vec<usize>,
    /// The records with the title that left every store.
    pub gone: Vec<usize>,
    /// The records with the title and a live wish. A record can be in
    /// `owned` and here.
    pub wished: Vec<usize>,
    /// The records with a close name.
    pub close: Vec<usize>,
    /// The copies of the review queue that fit the question.
    pub unchecked: Vec<Unchecked>,
    /// The game of the family, as a position in [`Sources::family`].
    pub family: Option<usize>,
    /// The game of Luna, as a position in [`Sources::luna`].
    pub luna: Option<usize>,
    /// What is also true, in the order of the verdicts and then the close
    /// names.
    pub also: Vec<Also>,
    pub looked_in: LookedIn,
    /// The kept price of a wish, as a position in [`Sources::prices`].
    pub kept_price: Option<usize>,
    /// What ITAD must be asked. `None` for a game that the user owns and for a
    /// wish, whose price is kept.
    pub price: Option<PriceQuestion>,
    /// What IGDB said, after [`with_igdb`].
    pub named: Option<Named>,
    /// The stores were being read when the answer was made.
    pub reading: bool,
}

impl Answer {
    /// The copies of the queue that are owned, with their fit.
    pub fn unchecked_owned<'s>(
        &'s self,
        sources: &'s Sources<'_>,
    ) -> impl Iterator<Item = Unchecked> + 's {
        self.unchecked
            .iter()
            .copied()
            .filter(|copy| sources.queue[copy.at].kind == EntryKind::Owned)
    }
}

/// The answer to `question` from the local data, or `None` for a question
/// that normalises to nothing.
pub fn answer(question: &str, sources: &Sources<'_>) -> Option<Answer> {
    let key = normalize(question);
    if key.is_empty() {
        return None;
    }

    let mut owned = Vec::new();
    let mut gone = Vec::new();
    let mut wished = Vec::new();
    let mut close = Vec::new();
    for (at, row) in sources.rows.iter().enumerate() {
        match row_fit(&key, row) {
            Some(Fit::Exact) => {
                if !row.owned_stores.is_empty() {
                    owned.push(at);
                }
                if is_wished(row) {
                    wished.push(at);
                }
                if is_no_longer_in_store(row) {
                    gone.push(at);
                }
            }
            Some(Fit::Close) => close.push(at),
            None => {}
        }
    }

    let unchecked = sources
        .queue
        .iter()
        .enumerate()
        .filter_map(|(at, copy)| queue_fit(&key, &copy.title).map(|fit| Unchecked { at, fit }))
        .collect();

    let mut found = Answer {
        question: question.to_owned(),
        verdict: Verdict::NotFound {
            yet: sources.reading,
        },
        check: None,
        owned,
        gone,
        wished,
        close,
        unchecked,
        family: None,
        luna: None,
        also: Vec::new(),
        looked_in: looked_in(sources),
        kept_price: None,
        price: None,
        named: None,
        reading: sources.reading,
    };
    found.family = find_family(&found, question, None, sources);
    found.luna = find_luna(&found, question, sources);
    decide(&mut found, sources);
    Some(found)
}

/// The answer after IGDB named the game, or refused to name one.
///
/// `candidates` are the records that the IGDB search gave for the question.
/// [`decide_by_title`] decides as the matching does. An automatic decision
/// names the game: a record of the library with its identity joins the
/// answer, thus a game that the user owns under another title says "you own
/// it", and a game of the family with it says "borrow it". When IGDB refuses
/// to decide and two candidates fit the question, the answer shows the two
/// side by side; when one of them is owned, or an owned record fits, the
/// verdict is "check which one". The price question moves to the named game.
pub fn with_igdb(mut found: Answer, candidates: &[Candidate], sources: &Sources<'_>) -> Answer {
    let key = normalize(&found.question);
    match decide_by_title(&found.question, None, candidates) {
        MatchDecision::Auto { igdb_id, .. } => {
            let Some(candidate) = candidates.iter().find(|c| c.igdb_id == igdb_id) else {
                return found;
            };
            for (at, row) in sources.rows.iter().enumerate() {
                if row.igdb_id != Some(igdb_id) {
                    continue;
                }
                if !row.owned_stores.is_empty() && !found.owned.contains(&at) {
                    found.owned.push(at);
                }
                if is_wished(row) && !found.wished.contains(&at) {
                    found.wished.push(at);
                }
                if is_no_longer_in_store(row) && !found.gone.contains(&at) {
                    found.gone.push(at);
                }
                found.close.retain(|&close| close != at);
            }
            if found.family.is_none() {
                found.family = find_family(&found, &candidate.name, Some(igdb_id), sources);
            }
            if found.luna.is_none() {
                found.luna = find_luna(&found, &candidate.name, sources);
            }
            found.named = Some(Named::One(pick(candidate, sources)));
            found.check = None;
            decide(&mut found, sources);
            if let Some(price) = &mut found.price
                && price.steam_app_id.is_none()
            {
                price.title = candidate.name.clone();
            }
        }
        MatchDecision::Review { candidates: scored } => {
            let fitting: Vec<&Candidate> = scored
                .iter()
                .filter_map(|s| candidates.iter().find(|c| c.igdb_id == s.igdb_id))
                .filter(|c| fit(&key, &c.name).is_some())
                .take(2)
                .collect();
            let [first, second] = fitting[..] else {
                return found;
            };
            let pair = [pick(first, sources), pick(second, sources)];
            let owns_one = pair.iter().any(|p| p.owned.is_some())
                || !found.owned.is_empty()
                || found.close.iter().any(|&at| has_owned(&sources.rows[at]));
            found.named = Some(Named::Two(pair));
            if owns_one {
                found.check = Some(CheckReason::TwoGames);
                found.verdict = Verdict::Check;
                refresh_also(&mut found, sources);
            }
        }
    }
    found
}

fn pick(candidate: &Candidate, sources: &Sources<'_>) -> Pick {
    Pick {
        igdb_id: candidate.igdb_id,
        name: candidate.name.clone(),
        release_year: candidate.release_year,
        owned: sources
            .rows
            .iter()
            .position(|row| row.igdb_id == Some(candidate.igdb_id) && has_owned(row)),
    }
}

/// The verdict, the lines of "also", the kept price and the price question,
/// from the positions that the answer holds.
fn decide(found: &mut Answer, sources: &Sources<'_>) {
    let owned_unchecked: Vec<Unchecked> = found.unchecked_owned(sources).collect();
    let close_unchecked = owned_unchecked.iter().any(|copy| copy.fit == Fit::Close);
    let exact_owned =
        !found.owned.is_empty() || owned_unchecked.iter().any(|copy| copy.fit == Fit::Exact);
    let close_owned = found.close.iter().any(|&at| has_owned(&sources.rows[at]));
    let wished_unchecked = found
        .unchecked
        .iter()
        .any(|copy| sources.queue[copy.at].kind == EntryKind::Wishlist && copy.fit == Fit::Exact);

    found.check = if close_unchecked {
        Some(CheckReason::Unchecked)
    } else if close_owned && !exact_owned {
        Some(CheckReason::OnlyClose)
    } else {
        None
    };

    let mut true_ones = Vec::new();
    if found.check.is_some() {
        true_ones.push(Verdict::Check);
    }
    if exact_owned {
        true_ones.push(Verdict::Owned);
    }
    if !found.gone.is_empty() {
        true_ones.push(Verdict::WasHere);
    }
    if found.family.is_some() {
        true_ones.push(Verdict::Borrow);
    }
    if found.luna.is_some() {
        true_ones.push(Verdict::OnLuna);
    }
    if !found.wished.is_empty() || wished_unchecked {
        true_ones.push(Verdict::Wished);
    }
    found.verdict = true_ones.first().copied().unwrap_or(Verdict::NotFound {
        yet: sources.reading,
    });
    refresh_also(found, sources);

    found.kept_price = found.wished.iter().find_map(|&at| {
        let row = &sources.rows[at];
        has_pc_price(row)
            .then(|| {
                sources
                    .prices
                    .iter()
                    .position(|price| price.game_id == row.game_id)
            })
            .flatten()
    });

    // ITAD is asked only where a price helps a decision: not for a game that
    // the user owns, and not for a wish, whose price is kept.
    let asks = !exact_owned && found.wished.is_empty() && !wished_unchecked;
    found.price = asks.then(|| {
        let app = found.family.map(|at| &sources.family[at]);
        PriceQuestion {
            title: app.map_or_else(|| found.question.trim().to_owned(), |a| a.title.clone()),
            steam_app_id: app.map(|a| a.app_id.clone()),
        }
    });
}

/// The lines of "also": the verdicts that are true and lost, then the close
/// names of the library, of the queue, of the family and of Luna.
fn refresh_also(found: &mut Answer, sources: &Sources<'_>) {
    let key = normalize(&found.question);
    let mut also = Vec::new();
    let owned_unchecked = found
        .unchecked_owned(sources)
        .any(|copy| copy.fit == Fit::Exact);
    let wished_unchecked = found
        .unchecked
        .iter()
        .any(|copy| sources.queue[copy.at].kind == EntryKind::Wishlist && copy.fit == Fit::Exact);
    let candidates = [
        (Verdict::Owned, !found.owned.is_empty() || owned_unchecked),
        (Verdict::WasHere, !found.gone.is_empty()),
        (Verdict::Borrow, found.family.is_some()),
        (Verdict::OnLuna, found.luna.is_some()),
        (
            Verdict::Wished,
            !found.wished.is_empty() || wished_unchecked,
        ),
    ];
    for (verdict, true_now) in candidates {
        if true_now && verdict != found.verdict {
            also.push(Also::Verdict(verdict));
        }
    }
    also.extend(found.close.iter().map(|&at| Also::CloseRecord(at)));
    also.extend(
        found
            .unchecked
            .iter()
            .filter(|copy| copy.fit == Fit::Close)
            .filter(|copy| sources.queue[copy.at].kind == EntryKind::Wishlist)
            .map(|copy| Also::CloseUnchecked(copy.at)),
    );
    for (at, app) in sources.family.iter().enumerate() {
        if Some(at) != found.family && fit(&key, &app.title) == Some(Fit::Close) {
            also.push(Also::CloseFamily(at));
        }
    }
    for (at, offer) in sources.luna.iter().enumerate() {
        if Some(at) != found.luna && fit(&key, &offer.title) == Some(Fit::Close) {
            also.push(Also::CloseLuna(at));
        }
    }
    found.also = also;
}

/// The game of the family that is the question, or a record of the answer.
///
/// The rule of [`FamilyIndex::find`]: the Steam appid of a copy, then the
/// IGDB record, then the exact normalised title. The Steam list already
/// leaves out the games of the user and the games that their owner cannot
/// lend.
fn find_family(
    found: &Answer,
    title: &str,
    igdb_id: Option<i64>,
    sources: &Sources<'_>,
) -> Option<usize> {
    if sources.family.is_empty() {
        return None;
    }
    let index = FamilyIndex::new(sources.family);
    let records = || found.owned.iter().chain(&found.wished).chain(&found.gone);
    let app = records()
        .find_map(|&at| {
            let row = &sources.rows[at];
            index.find(
                row.steam_app_ids.iter().map(String::as_str),
                row.igdb_id,
                titles(row),
            )
        })
        .or_else(|| index.find([], igdb_id, [title]))?;
    sources
        .family
        .iter()
        .position(|candidate| std::ptr::eq(candidate, app))
}

/// The game of Luna that is the question, or a record of the answer. The
/// match is exact by normalised title, as [`LunaIndex::find`] does it.
fn find_luna(found: &Answer, title: &str, sources: &Sources<'_>) -> Option<usize> {
    if sources.luna_site.is_none() || sources.luna.is_empty() {
        return None;
    }
    let index = LunaIndex::new(sources.luna);
    let records = || found.owned.iter().chain(&found.wished).chain(&found.gone);
    let offer = index
        .find([title])
        .or_else(|| records().find_map(|&at| index.find(titles(&sources.rows[at]))))?;
    sources
        .luna
        .iter()
        .position(|candidate| std::ptr::eq(candidate, offer))
}

/// The title of the record and the titles of its live copies.
fn titles(row: &LibraryRow) -> impl Iterator<Item = &str> {
    std::iter::once(row.title.as_str()).chain(row.store_titles.iter().map(String::as_str))
}

/// The best fit of the title of a record and of the titles of its copies.
fn row_fit(key: &str, row: &LibraryRow) -> Option<Fit> {
    let mut best = None;
    for title in titles(row) {
        match fit(key, title) {
            Some(Fit::Exact) => return Some(Fit::Exact),
            Some(Fit::Close) => best = Some(Fit::Close),
            None => {}
        }
    }
    best
}

fn has_owned(row: &LibraryRow) -> bool {
    !row.owned_stores.is_empty()
}

fn is_wished(row: &LibraryRow) -> bool {
    !row.wishlist_stores.is_empty() || !row.manual_wishes.is_empty()
}

fn looked_in(sources: &Sources<'_>) -> LookedIn {
    LookedIn {
        library: sources.rows.iter().filter(|row| has_owned(row)).count(),
        unchecked: sources
            .queue
            .iter()
            .filter(|copy| copy.kind == EntryKind::Owned)
            .count(),
        wishes: sources.rows.iter().filter(|row| is_wished(row)).count(),
        family: sources.family.len(),
        luna: sources.luna_site.map(|_| sources.luna.len()),
    }
}

/// The verdict of one record, with the same rules as [`answer`]: the record
/// asks about its own title. It is the first line of the record of a game.
///
/// The record is always part of its answer, also when its title normalises
/// to nothing or when it fits its title only through a copy.
pub fn record_answer(at: usize, sources: &Sources<'_>) -> Answer {
    let row = &sources.rows[at];
    let mut found = answer(&row.title, sources).unwrap_or_else(|| Answer {
        question: row.title.clone(),
        verdict: Verdict::NotFound {
            yet: sources.reading,
        },
        check: None,
        owned: Vec::new(),
        gone: Vec::new(),
        wished: Vec::new(),
        close: Vec::new(),
        unchecked: Vec::new(),
        family: None,
        luna: None,
        also: Vec::new(),
        looked_in: looked_in(sources),
        kept_price: None,
        price: None,
        named: None,
        reading: sources.reading,
    });
    found.close.retain(|&close| close != at);
    if has_owned(row) && !found.owned.contains(&at) {
        found.owned.push(at);
    }
    if is_wished(row) && !found.wished.contains(&at) {
        found.wished.push(at);
    }
    if is_no_longer_in_store(row) && !found.gone.contains(&at) {
        found.gone.push(at);
    }
    if found.family.is_none() {
        found.family = find_family(&found, &row.title, row.igdb_id, sources);
    }
    if found.luna.is_none() {
        found.luna = find_luna(&found, &row.title, sources);
    }
    decide(&mut found, sources);
    found
}

/// One fact of the record: what it says, and where it comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fact {
    pub label: &'static str,
    pub value: String,
    /// Where the value comes from, and how old it is.
    pub source: String,
}

/// The ages that the facts of the family and of Luna say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FactAges {
    pub family: Age,
    pub luna: Age,
    pub now: i64,
}

/// The six facts of the record, from the stores, IGDB, the family, Luna and
/// the prices: played, last played, time to beat, Steam Family, Luna, and the
/// price. None of them needs data that the user writes.
pub fn record_facts(at: usize, sources: &Sources<'_>, ages: FactAges) -> Vec<Fact> {
    let row = &sources.rows[at];
    let found = record_answer(at, sources);
    let steam = row.owned_stores.iter().any(|store| store == "steam");
    let others: Vec<&str> = row
        .owned_stores
        .iter()
        .filter(|store| store.as_str() != "steam")
        .map(|store| store_label(store))
        .collect();
    let now = ages.now;

    let played = if steam {
        Fact {
            label: "Played",
            value: hours(row.playtime_minutes),
            source: match others.as_slice() {
                [] => "Steam".to_owned(),
                _ => format!("Steam only. {} publishes no hours.", others.join(", ")),
            },
        }
    } else {
        Fact {
            label: "Played",
            value: "No data".to_owned(),
            source: "Only Steam reports hours. \"No data\" is not \"never played\".".to_owned(),
        }
    };
    let last = Fact {
        label: "Last played",
        value: match row.last_played_at {
            Some(at) => age_label(Some(at), now),
            None => "No data".to_owned(),
        },
        source: if row.last_played_at.is_some() {
            "Steam".to_owned()
        } else {
            "Only Steam publishes the last time played".to_owned()
        },
    };
    let time = match &row.time_to_beat {
        Some(time) => Fact {
            label: "Time to beat",
            value: durations(time)
                .iter()
                .map(|(_, seconds)| format_duration(*seconds))
                .collect::<Vec<_>>()
                .join(" · "),
            source: format!("Main · extras · all. {}", submissions_label(time)),
        },
        None => Fact {
            label: "Time to beat",
            value: "Not known".to_owned(),
            source: if row.igdb_id.is_some() {
                "IGDB has no time for it".to_owned()
            } else {
                "The record has no IGDB identity".to_owned()
            },
        },
    };
    let family = Fact {
        label: "Steam Family",
        value: match (ages.family, found.family) {
            (Age::Off, _) => "Switched off".to_owned(),
            (_, Some(app)) => {
                let names: Vec<&str> = sources.family[app]
                    .owners
                    .iter()
                    .filter_map(|owner| owner.name.as_deref())
                    .collect();
                if names.is_empty() {
                    "A member can lend it".to_owned()
                } else {
                    format!("{} can lend it", names.join(", "))
                }
            }
            (_, None) => "No member owns it".to_owned(),
        },
        source: format!("Read {}", ages.family.label(now)),
    };
    let luna = Fact {
        label: "Luna",
        value: match (ages.luna, found.luna) {
            (Age::Off, _) => "Switched off".to_owned(),
            (_, Some(_)) => "In the catalogue".to_owned(),
            (_, None) => "Not in the catalogue".to_owned(),
        },
        source: format!("Read {}", ages.luna.label(now)),
    };
    let price = if has_owned(row) {
        Fact {
            label: "Price",
            value: "Not asked".to_owned(),
            source: "You own it: no price to watch".to_owned(),
        }
    } else if let Some(price) = found.kept_price.map(|at| &sources.prices[at]) {
        Fact {
            label: "Price",
            value: format!("{} at {}", money(price.amount, &price.currency), price.shop),
            source: format!(
                "IsThereAnyDeal, read {}",
                age_label(Some(price.captured_at), now)
            ),
        }
    } else if is_wished(row) {
        Fact {
            label: "Price",
            value: "None".to_owned(),
            source: "No kept price: a wish for a console only, or no ITAD answer".to_owned(),
        }
    } else {
        Fact {
            label: "Price",
            value: "Not asked".to_owned(),
            source: "Ask \"Do I have it?\" for the price of today".to_owned(),
        }
    };
    vec![played, last, time, family, luna, price]
}

fn hours(minutes: i64) -> String {
    match minutes {
        0 => "0 h".to_owned(),
        m if m < 60 => format!("{m} min"),
        m => format!("{} h", m / 60),
    }
}

fn store_label(store: &str) -> &str {
    match store {
        "steam" => "Steam",
        "gog" => "GOG",
        "epic" => "Epic",
        other => other,
    }
}

/// What the home reports by itself, under the field: only facts that the
/// application found, and no proposal of a game to play. Each list holds
/// positions in the rows, in the order of "On sale".
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Found {
    /// Wishes at their lowest price, with a price of today.
    pub lowest: Vec<usize>,
    /// Wishes that the Steam family or Luna gives.
    pub without_buying: Vec<usize>,
    /// Wishes of games that the user already owns.
    pub already_yours: Vec<usize>,
    /// Copies of the review queue: they count as owned until they are checked.
    pub to_check: usize,
}

impl Found {
    /// Nothing to report: the panel says "Nothing to do".
    pub fn is_empty(&self) -> bool {
        self.lowest.is_empty()
            && self.without_buying.is_empty()
            && self.already_yours.is_empty()
            && self.to_check == 0
    }
}

/// The four lines of the panel "Found by itself", from the groups of "On
/// sale" and the review queue. `now` is in seconds from the epoch.
pub fn found_by_itself(
    rows: &[LibraryRow],
    prices: &[PriceRow],
    queue: &[ReviewItem],
    now: i64,
) -> Found {
    let mut found = Found {
        to_check: queue.len(),
        ..Found::default()
    };
    for group in sale_groups(rows, prices, "", now) {
        let games = group.wishes.iter().map(|wish| wish.game);
        match group.group {
            SaleGroup::LowestNow => found.lowest.extend(games),
            SaleGroup::WithoutBuying => found.without_buying.extend(games),
            SaleGroup::AlreadyYours => found.already_yours.extend(games),
            SaleGroup::Discounted | SaleGroup::FullPrice | SaleGroup::NoPrice => {}
        }
    }
    found
}

/// How many rows the list under the field shows, at most. Eight fit above the
/// card in a window of 800 pixels.
pub const SUGGESTIONS: usize = 8;

/// Where a row of the list under the field comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source {
    /// A record with a live owned copy, or one that left every store.
    Library,
    /// A copy of the review queue.
    Unchecked,
    /// A record that is only wished.
    Wishlist,
    Family,
    Luna,
    /// The last row: "Search IGDB and the prices for …".
    Network,
}

/// One row of the list under the field. `at` is a position in the list of
/// its source: the rows, the queue, the family or Luna. It is 0 for
/// [`Source::Network`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Suggestion {
    pub source: Source,
    pub at: usize,
}

impl Suggestion {
    /// The title that the row shows, or `None` for the row of the network.
    pub fn title<'a>(&self, sources: &Sources<'a>) -> Option<&'a str> {
        Some(match self.source {
            Source::Library | Source::Wishlist => sources.rows[self.at].title.as_str(),
            Source::Unchecked => sources.queue[self.at].title.as_str(),
            Source::Family => sources.family[self.at].title.as_str(),
            Source::Luna => sources.luna[self.at].title.as_str(),
            Source::Network => return None,
        })
    }
}

/// How a title matches what the user typed, for the order of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Typed {
    Exact,
    Starts,
    Contains,
}

fn typed(title: &str, needle: &str) -> Option<Typed> {
    let folded_title = fold(title);
    let folded_title = folded_title.trim();
    if folded_title == needle {
        Some(Typed::Exact)
    } else if folded_title.starts_with(needle) {
        Some(Typed::Starts)
    } else if folded_title.contains(needle) {
        Some(Typed::Contains)
    } else {
        None
    }
}

/// The list under the field, for what the user has typed so far.
///
/// Only the local data: the network is asked on Enter, not at each key. Exact
/// titles first, then the titles that start with the text, then the titles
/// that contain it; inside each, the library, the review queue, the wishlist,
/// the family, then Luna — the order of the answer. With `network`, the last
/// row asks IGDB and the prices. At most [`SUGGESTIONS`] rows, the row of the
/// network included.
pub fn suggestions(typed_text: &str, sources: &Sources<'_>, network: bool) -> Vec<Suggestion> {
    let needle: String = folded(typed_text.trim()).collect();
    if needle.is_empty() {
        return Vec::new();
    }

    let mut found: Vec<(Typed, Source, usize)> = Vec::new();
    for (at, row) in sources.rows.iter().enumerate() {
        if let Some(how) = typed(&row.title, &needle) {
            let source = if has_owned(row) || is_no_longer_in_store(row) {
                Source::Library
            } else {
                Source::Wishlist
            };
            found.push((how, source, at));
        }
    }
    let lists: [(Source, Vec<&str>); 3] = [
        (
            Source::Unchecked,
            sources.queue.iter().map(|c| c.title.as_str()).collect(),
        ),
        (
            Source::Family,
            sources.family.iter().map(|a| a.title.as_str()).collect(),
        ),
        (
            Source::Luna,
            if sources.luna_site.is_some() {
                sources.luna.iter().map(|o| o.title.as_str()).collect()
            } else {
                Vec::new()
            },
        ),
    ];
    for (source, list) in lists {
        for (at, title) in list.into_iter().enumerate() {
            if let Some(how) = typed(title, &needle) {
                found.push((how, source, at));
            }
        }
    }
    // A stable sort: inside one source the order of its list stays.
    found.sort_by_key(|&(how, source, _)| (how, source));

    let room = if network {
        SUGGESTIONS - 1
    } else {
        SUGGESTIONS
    };
    let mut list: Vec<Suggestion> = found
        .into_iter()
        .take(room)
        .map(|(_, source, at)| Suggestion { source, at })
        .collect();
    if network {
        list.push(Suggestion {
            source: Source::Network,
            at: 0,
        });
    }
    list
}

#[cfg(test)]
mod tests {
    use domain::{EntryKind, PlatformFamily};

    use super::*;
    use crate::view::fixtures::{
        family_app, luna_offer, manual_wish, price, queued, row, titles, wished,
    };

    /// The lists of one test, owned, so that a test builds them in one line.
    #[derive(Default)]
    struct World {
        rows: Vec<LibraryRow>,
        queue: Vec<ReviewItem>,
        family: Vec<FamilyApp>,
        luna: Vec<LunaOffer>,
        prices: Vec<PriceRow>,
        reading: bool,
    }

    impl World {
        fn sources(&self) -> Sources<'_> {
            Sources {
                rows: &self.rows,
                queue: &self.queue,
                family: &self.family,
                luna: &self.luna,
                luna_site: Some("luna.amazon.es"),
                prices: &self.prices,
                reading: self.reading,
            }
        }

        fn ask(&self, question: &str) -> Answer {
            answer(question, &self.sources()).expect("the question has words")
        }
    }

    fn owned_in(title: &str, stores: &[&str]) -> LibraryRow {
        LibraryRow {
            owned_stores: stores.iter().map(|&s| s.to_owned()).collect(),
            ..row(title)
        }
    }

    fn gone(title: &str) -> LibraryRow {
        LibraryRow {
            owned_stores: Vec::new(),
            ..row(title)
        }
    }

    fn candidate(igdb_id: i64, name: &str, year: Option<i32>) -> Candidate {
        Candidate {
            igdb_id,
            name: name.to_owned(),
            alternative_names: Vec::new(),
            release_year: year,
            cover_url: None,
            slug: None,
        }
    }

    #[test]
    fn an_exact_title_of_an_owned_copy_says_you_own_it_with_each_store() {
        let world = World {
            rows: vec![owned_in("Hollow Crown", &["gog", "steam"]), row("Other")],
            ..World::default()
        };

        let found = world.ask("hollow crown");

        assert_eq!(found.verdict, Verdict::Owned);
        assert_eq!(titles(&world.rows, &found.owned), ["Hollow Crown"]);
        assert_eq!(world.rows[found.owned[0]].owned_stores, ["gog", "steam"]);
        assert!(found.also.is_empty());
    }

    #[test]
    fn an_edition_is_the_same_game() {
        let world = World {
            rows: vec![row("Brass Meridian")],
            ..World::default()
        };

        assert_eq!(world.ask("Brass Meridian GOTY").verdict, Verdict::Owned);
        assert_eq!(
            world.ask("Brass Meridian: Definitive Edition").verdict,
            Verdict::Owned
        );
    }

    #[test]
    fn a_remaster_is_a_close_name_and_never_the_verdict() {
        let world = World {
            rows: vec![row("Starfall Drift"), wished("Starfall Drift Remastered")],
            ..World::default()
        };

        // The question is the remaster. The user owns the original, which is a
        // different game: the answer never says "you own it", it says "check"
        // and shows the original beside the wish.
        let found = world.ask("Starfall Drift Remastered");
        assert_eq!(found.verdict, Verdict::Check);
        assert_eq!(found.check, Some(CheckReason::OnlyClose));
        assert!(found.also.contains(&Also::Verdict(Verdict::Wished)));
        assert_eq!(titles(&world.rows, &found.close), ["Starfall Drift"]);
        assert!(found.also.contains(&Also::CloseRecord(0)));
        assert!(found.owned.is_empty());

        assert_eq!(
            fit("starfall drift", "Starfall Drift Remastered"),
            Some(Fit::Close)
        );
        assert_eq!(fit("alan wake", "Alan Wake Remake"), Some(Fit::Close));
    }

    #[test]
    fn a_sequel_number_is_a_close_name() {
        assert_eq!(fit("hades", "Hades II"), Some(Fit::Close));
        assert_eq!(fit("hades 2", "Hades"), Some(Fit::Close));
        assert_eq!(fit("hades", "Hades"), Some(Fit::Exact));
        // Two words more is no longer close, and a word in the middle is not
        // at the end.
        assert_eq!(fit("hades", "Hades II Deluxe Pack"), None);
        assert_eq!(fit("crown", "Hollow Crown"), None);

        let world = World {
            rows: vec![row("Hades")],
            ..World::default()
        };
        let found = world.ask("Hades 2");
        assert_ne!(found.verdict, Verdict::Owned);
        assert_eq!(found.close, [0]);
    }

    #[test]
    fn only_a_close_owned_name_gives_check_and_not_no() {
        let world = World {
            rows: vec![row("Hades")],
            ..World::default()
        };

        let found = world.ask("Hades II");

        assert_eq!(found.verdict, Verdict::Check);
        assert_eq!(found.check, Some(CheckReason::OnlyClose));
        assert_eq!(found.close, [0]);
    }

    #[test]
    fn an_unchecked_owned_copy_counts_as_yours() {
        let world = World {
            queue: vec![queued("Riverlight", "epic", EntryKind::Owned)],
            ..World::default()
        };

        let found = world.ask("riverlight");

        assert_eq!(found.verdict, Verdict::Owned);
        assert!(found.owned.is_empty());
        assert_eq!(
            found.unchecked,
            [Unchecked {
                at: 0,
                fit: Fit::Exact
            }]
        );
        assert_eq!(found.price, None);
    }

    #[test]
    fn an_unchecked_copy_with_more_words_makes_the_answer_check() {
        let world = World {
            rows: vec![row("Starfall Drift")],
            queue: vec![queued(
                "Starfall Drift Remastered Edition",
                "epic",
                EntryKind::Owned,
            )],
            ..World::default()
        };

        let found = world.ask("starfall drift");

        // "Check" wins over "you own it": the copy can be the remaster.
        assert_eq!(found.verdict, Verdict::Check);
        assert_eq!(found.check, Some(CheckReason::Unchecked));
        assert!(found.also.contains(&Also::Verdict(Verdict::Owned)));
        assert_eq!(
            found.unchecked,
            [Unchecked {
                at: 0,
                fit: Fit::Close
            }]
        );
        // The prefix rule needs two words: one word is too short to say it.
        assert_eq!(
            queue_fit("starfall", "Starfall Drift Remastered Edition"),
            None
        );
    }

    #[test]
    fn an_unchecked_wish_counts_as_a_wish_and_not_as_yours() {
        let world = World {
            queue: vec![queued("Riverlight", "steam", EntryKind::Wishlist)],
            ..World::default()
        };

        let found = world.ask("Riverlight");

        assert_eq!(found.verdict, Verdict::Wished);
        assert_eq!(found.looked_in.unchecked, 0);
    }

    #[test]
    fn the_family_lends_a_game_that_is_not_in_the_library() {
        let world = World {
            family: vec![family_app("10", "Orchard Signal", "Ana", None)],
            ..World::default()
        };

        let found = world.ask("orchard signal");

        assert_eq!(found.verdict, Verdict::Borrow);
        assert_eq!(found.family, Some(0));
    }

    #[test]
    fn a_game_that_is_not_in_the_family_list_is_not_borrow() {
        // Steam leaves out of the list the games that their owner cannot lend:
        // what is not in the list is not lent, and a close name is someone
        // else's game, a line of "also" and not a "check".
        let world = World {
            family: vec![family_app("11", "Orchard Signal 2", "Ana", None)],
            ..World::default()
        };

        let found = world.ask("Orchard Signal");

        assert_eq!(found.verdict, Verdict::NotFound { yet: false });
        assert_eq!(found.family, None);
        assert_eq!(found.also, [Also::CloseFamily(0)]);
    }

    #[test]
    fn luna_answers_for_a_game_outside_the_library() {
        let world = World {
            luna: vec![luna_offer("Lanterns of Oru")],
            ..World::default()
        };

        let found = world.ask("lanterns of oru");
        assert_eq!(found.verdict, Verdict::OnLuna);
        assert_eq!(found.luna, Some(0));

        // With Luna switched off its catalogue says nothing.
        let off = Sources {
            luna_site: None,
            ..world.sources()
        };
        let found = answer("lanterns of oru", &off).expect("words");
        assert_eq!(found.verdict, Verdict::NotFound { yet: false });
        assert_eq!(found.looked_in.luna, None);
    }

    #[test]
    fn the_good_news_come_first_and_the_rest_goes_to_also() {
        let mut both = LibraryRow {
            wishlist_stores: vec!["epic".to_owned()],
            ..owned_in("Saltmarsh", &["gog"])
        };
        both.store_titles = vec!["Saltmarsh".to_owned()];
        let world = World {
            rows: vec![both],
            family: vec![family_app("12", "Saltmarsh", "Marco", None)],
            luna: vec![luna_offer("Saltmarsh")],
            ..World::default()
        };

        let found = world.ask("Saltmarsh");

        assert_eq!(found.verdict, Verdict::Owned);
        assert_eq!(
            found.also,
            [
                Also::Verdict(Verdict::Borrow),
                Also::Verdict(Verdict::OnLuna),
                Also::Verdict(Verdict::Wished),
            ]
        );
    }

    #[test]
    fn borrow_comes_before_luna_and_luna_before_the_wish() {
        let world = World {
            rows: vec![wished("Kestrel Point")],
            family: vec![family_app("13", "Kestrel Point", "Ana", None)],
            luna: vec![luna_offer("Kestrel Point")],
            ..World::default()
        };
        assert_eq!(world.ask("Kestrel Point").verdict, Verdict::Borrow);

        let no_family = World {
            family: Vec::new(),
            ..world
        };
        let found = no_family.ask("Kestrel Point");
        assert_eq!(found.verdict, Verdict::OnLuna);
        assert_eq!(found.also, [Also::Verdict(Verdict::Wished)]);
    }

    #[test]
    fn a_record_that_left_every_store_was_here_and_is_not_a_no() {
        let world = World {
            rows: vec![gone("Velvet Static")],
            ..World::default()
        };

        let found = world.ask("Velvet Static");

        assert_eq!(found.verdict, Verdict::WasHere);
        assert_eq!(found.gone, [0]);
    }

    #[test]
    fn a_switched_off_store_still_counts_its_copies() {
        // The switch does not touch the copies: a store that is off keeps its
        // live copies, and the row still says that it owns the game. The answer
        // has no list of the switches to read, on purpose.
        let world = World {
            rows: vec![owned_in("Ironwood Keep", &["epic"])],
            ..World::default()
        };

        let found = world.ask("Ironwood Keep");

        assert_eq!(found.verdict, Verdict::Owned);
        assert_eq!(found.looked_in.library, 1);
    }

    #[test]
    fn two_records_of_one_game_give_one_answer_with_both() {
        let mut steam = owned_in("Glasshouse", &["steam"]);
        steam.store_titles = vec!["Glasshouse".to_owned()];
        let mut epic = owned_in("GLASSHOUSE™", &["epic"]);
        epic.store_titles = vec!["GLASSHOUSE™".to_owned()];
        let world = World {
            rows: vec![steam, epic],
            ..World::default()
        };

        let found = world.ask("glasshouse");

        assert_eq!(found.verdict, Verdict::Owned);
        assert_eq!(found.owned, [0, 1]);
    }

    #[test]
    fn during_a_read_not_found_says_yet() {
        let reading = World {
            rows: vec![row("Hades")],
            reading: true,
            ..World::default()
        };
        let found = reading.ask("Riverlight 2");
        assert_eq!(found.verdict, Verdict::NotFound { yet: true });
        // Another verdict keeps its word, and the card says that a read runs.
        let found = reading.ask("Hades");
        assert_eq!(found.verdict, Verdict::Owned);
        assert!(found.reading);

        let quiet = World {
            reading: false,
            ..reading
        };
        assert_eq!(
            quiet.ask("Riverlight 2").verdict,
            Verdict::NotFound { yet: false }
        );
    }

    #[test]
    fn looked_in_names_each_list_with_its_size() {
        let world = World {
            rows: vec![row("A"), row("B"), wished("C"), gone("D")],
            queue: vec![
                queued("E", "epic", EntryKind::Owned),
                queued("F", "steam", EntryKind::Wishlist),
            ],
            family: vec![family_app("1", "G", "Ana", None)],
            luna: vec![luna_offer("H"), luna_offer("I")],
            ..World::default()
        };

        let found = world.ask("nothing like it");

        assert_eq!(
            found.looked_in,
            LookedIn {
                library: 2,
                unchecked: 1,
                wishes: 1,
                family: 1,
                luna: Some(2),
            }
        );
        assert_eq!(
            found.looked_in.label(),
            "Your library (2 games, 1 unchecked copy) · your wishlist (1 wish) · \
             your Steam family (1 game) · Luna (2 games)"
        );
    }

    #[test]
    fn a_question_that_normalises_to_nothing_has_no_answer() {
        let world = World {
            rows: vec![row("™")],
            ..World::default()
        };

        assert_eq!(answer("™ ®", &world.sources()), None);
        assert_eq!(answer("   ", &world.sources()), None);
        assert_eq!(fit("", "Hades"), None);
        assert_eq!(fit("hades", "™"), None);
    }

    #[test]
    fn a_title_inside_a_bundle_is_not_found_and_says_where_it_looked() {
        // The store lists the bundle by its own name: the games inside it are
        // not copies, and their titles are not in the data.
        let world = World {
            rows: vec![owned_in("Ember Rails Collection: Three Games", &["gog"])],
            ..World::default()
        };

        let found = world.ask("Ember Rails");

        assert_eq!(found.verdict, Verdict::NotFound { yet: false });
        assert!(found.owned.is_empty() && found.close.is_empty());
        assert_eq!(found.looked_in.library, 1);
        assert!(found.looked_in.label().starts_with("Your library (1 game)"));
    }

    #[test]
    fn a_wish_asks_no_price_and_an_owned_game_asks_no_price() {
        let wish = wished("Tidewater");
        let world = World {
            prices: vec![price(&wish)],
            rows: vec![wish, row("Hollow Crown")],
            ..World::default()
        };

        let found = world.ask("Tidewater");
        assert_eq!(found.verdict, Verdict::Wished);
        assert_eq!(found.price, None);
        assert_eq!(found.kept_price, Some(0));

        assert_eq!(world.ask("Hollow Crown").price, None);

        let nothing = world.ask("Gloam Atlas");
        assert_eq!(
            nothing.price,
            Some(PriceQuestion {
                title: "Gloam Atlas".to_owned(),
                steam_app_id: None,
            })
        );
    }

    #[test]
    fn a_gone_record_with_a_live_wish_is_a_wish() {
        // The owned copies left the stores and a wish by hand stays: the
        // record is wished only, and it is not "it was here".
        let mut record = gone("Copperhead Run");
        record.manual_wishes = vec![manual_wish(&record, PlatformFamily::Pc, "PC")];
        let world = World {
            rows: vec![record],
            ..World::default()
        };

        let found = world.ask("Copperhead Run");

        assert_eq!(found.verdict, Verdict::Wished);
        assert!(found.gone.is_empty());
    }

    #[test]
    fn a_family_game_asks_its_price_by_its_appid() {
        let world = World {
            family: vec![family_app("1145360", "Orchard Signal", "Ana", None)],
            ..World::default()
        };

        let found = world.ask("Orchard Signal");

        assert_eq!(found.verdict, Verdict::Borrow);
        assert_eq!(
            found.price,
            Some(PriceQuestion {
                title: "Orchard Signal".to_owned(),
                steam_app_id: Some("1145360".to_owned()),
            })
        );
    }

    #[test]
    fn igdb_names_a_game_that_the_user_owns_under_another_title() {
        let world = World {
            rows: vec![LibraryRow {
                igdb_id: Some(1942),
                ..owned_in("The Witcher 3: Wild Hunt", &["gog"])
            }],
            ..World::default()
        };

        let local = world.ask("Wiedzmin 3");
        assert_eq!(local.verdict, Verdict::NotFound { yet: false });

        let named = with_igdb(
            local,
            &[Candidate {
                alternative_names: vec!["Wiedzmin 3".to_owned()],
                ..candidate(1942, "The Witcher 3: Wild Hunt", Some(2015))
            }],
            &world.sources(),
        );

        assert_eq!(named.verdict, Verdict::Owned);
        assert_eq!(named.owned, [0]);
        assert_eq!(named.price, None);
        assert!(matches!(&named.named, Some(Named::One(pick)) if pick.owned == Some(0)));
    }

    #[test]
    fn two_games_with_one_name_give_check_which_one() {
        let world = World {
            rows: vec![LibraryRow {
                igdb_id: Some(1),
                ..row("Starfall Drift")
            }],
            ..World::default()
        };
        let local = world.ask("Starfall Drift");
        assert_eq!(local.verdict, Verdict::Owned);

        let named = with_igdb(
            local,
            &[
                candidate(1, "Starfall Drift", Some(2019)),
                candidate(2, "Starfall Drift", Some(2025)),
            ],
            &world.sources(),
        );

        assert_eq!(named.verdict, Verdict::Check);
        assert_eq!(named.check, Some(CheckReason::TwoGames));
        let Some(Named::Two([first, second])) = &named.named else {
            panic!("the two games are side by side: {:?}", named.named);
        };
        assert_eq!((first.release_year, first.owned), (Some(2019), Some(0)));
        assert_eq!((second.release_year, second.owned), (Some(2025), None));
        assert!(named.also.contains(&Also::Verdict(Verdict::Owned)));
    }

    #[test]
    fn an_igdb_record_of_the_family_makes_borrow() {
        let world = World {
            family: vec![family_app(
                "292030",
                "The Witcher 3: Wild Hunt",
                "Ana",
                Some(1942),
            )],
            ..World::default()
        };
        let local = world.ask("Wiedzmin 3");
        assert_eq!(local.verdict, Verdict::NotFound { yet: false });

        let named = with_igdb(
            local,
            &[Candidate {
                alternative_names: vec!["Wiedzmin 3".to_owned()],
                ..candidate(1942, "Wiedzmin 3: Dziki Gon", Some(2015))
            }],
            &world.sources(),
        );

        assert_eq!(named.verdict, Verdict::Borrow);
        assert_eq!(named.family, Some(0));
        assert_eq!(
            named.price.and_then(|p| p.steam_app_id),
            Some("292030".to_owned())
        );
    }

    #[test]
    fn the_name_of_igdb_takes_the_price_question() {
        let world = World::default();
        let named = with_igdb(
            world.ask("Glöam Atlas"),
            &[candidate(5, "Gloam Atlas", Some(2025))],
            &world.sources(),
        );
        assert_eq!(named.price.map(|p| p.title), Some("Gloam Atlas".to_owned()));
    }

    #[test]
    fn the_suggestions_say_their_source_and_stop_at_eight() {
        let mut rows: Vec<LibraryRow> = (0..6).map(|i| row(&format!("Hollow {i}"))).collect();
        rows.push(wished("Hollow"));
        rows.push(row("The Hollow Crown"));
        let world = World {
            rows,
            queue: vec![queued("Hollow Crown", "epic", EntryKind::Owned)],
            family: vec![family_app("1", "Hollow Crown: Ashfall", "Marco", None)],
            luna: vec![luna_offer("Hollow")],
            ..World::default()
        };
        let sources = world.sources();

        let list = suggestions("hollow", &sources, false);
        assert_eq!(list.len(), SUGGESTIONS);
        // The exact titles first, the wishlist before Luna; then the titles
        // that start with the text, the library before the queue.
        assert_eq!(
            list[..3],
            [
                Suggestion {
                    source: Source::Wishlist,
                    at: 6
                },
                Suggestion {
                    source: Source::Luna,
                    at: 0
                },
                Suggestion {
                    source: Source::Library,
                    at: 0
                },
            ]
        );
        assert_eq!(list[2].title(&sources), Some("Hollow 0"));

        let with_network = suggestions("hollow", &sources, true);
        assert_eq!(with_network.len(), SUGGESTIONS);
        assert_eq!(with_network.last().map(|s| s.source), Some(Source::Network));
        assert_eq!(with_network.last().and_then(|s| s.title(&sources)), None);

        // The order inside each kind of match: library, queue, wishlist,
        // family, Luna.
        let crown = suggestions("hollow cr", &sources, false);
        let order: Vec<Source> = crown.iter().map(|s| s.source).collect();
        assert_eq!(order, [Source::Unchecked, Source::Family, Source::Library]);
        assert!(suggestions("  ", &sources, true).is_empty());
    }

    /// A test asserts on the structure and not on a clock
    /// (`docs/testing/assert-on-the-structure.md`): at each key press the
    /// answer gives positions in the lists it read, and copies no row.
    #[test]
    fn holds_one_thousand_games_and_a_queue_at_each_key_press() {
        let world = World {
            rows: (0..1000).map(|i| row(&format!("Game {i}"))).collect(),
            queue: (0..50)
                .map(|i| queued(&format!("Queued {i}"), "epic", EntryKind::Owned))
                .collect(),
            family: (0..200)
                .map(|i| family_app(&i.to_string(), &format!("Family {i}"), "Ana", None))
                .collect(),
            luna: (0..100).map(|i| luna_offer(&format!("Luna {i}"))).collect(),
            ..World::default()
        };
        let sources = world.sources();

        let lengths: Vec<usize> = ["g", "ga", "gam", "game 9", "game 99"]
            .into_iter()
            .map(|text| suggestions(text, &sources, true).len())
            .collect();
        assert_eq!(lengths, [8, 8, 8, 8, 8]);

        let found = world.ask("Game 99");
        assert_eq!(found.verdict, Verdict::Owned);
        assert_eq!(found.owned, [99]);
        // "game 9" and "game 990" to "game 999" are one word away: "game 9" is
        // one word less, and the others are not one word more.
        assert_eq!(found.close.len(), 0);
        let found = world.ask("Game");
        assert_eq!(found.close.len(), 1000);
        assert_eq!(found.verdict, Verdict::Check);
    }

    #[test]
    fn found_by_itself_counts_the_four_lines() {
        let lowest = wished("Kestrel Point");
        let borrow = LibraryRow {
            steam_family: Some(domain::FamilyMark {
                app_id: "1".to_owned(),
                title: "Orchard Signal".to_owned(),
                owners: vec!["Ana".to_owned()],
                url: "https://store.steampowered.com/app/1".to_owned(),
            }),
            ..wished("Orchard Signal")
        };
        let yours = LibraryRow {
            owned_stores: vec!["gog".to_owned()],
            ..wished("Saltmarsh")
        };
        let full = wished("Full price");
        let now = 1_800_000_000;
        let prices = [
            PriceRow {
                amount: 749,
                low_all_time: Some(749),
                captured_at: now - 60,
                ..price(&lowest)
            },
            PriceRow {
                cut: 0,
                captured_at: now - 60,
                ..price(&full)
            },
        ];
        let rows = vec![lowest, borrow, yours, full, row("Owned only")];
        let queue = [
            queued("A", "epic", EntryKind::Owned),
            queued("B", "steam", EntryKind::Wishlist),
        ];

        let found = found_by_itself(&rows, &prices, &queue, now);

        assert_eq!(titles(&rows, &found.lowest), ["Kestrel Point"]);
        assert_eq!(titles(&rows, &found.without_buying), ["Orchard Signal"]);
        assert_eq!(titles(&rows, &found.already_yours), ["Saltmarsh"]);
        assert_eq!(found.to_check, 2);
        assert!(!found.is_empty());
    }

    #[test]
    fn nothing_found_is_nothing_to_do() {
        let rows = [row("Hades"), wished("At full price")];

        let found = found_by_itself(&rows, &[], &[], 1_800_000_000);

        assert_eq!(found, Found::default());
        assert!(found.is_empty());
    }

    #[test]
    fn the_record_starts_with_the_verdict_of_the_answer() {
        let world = World {
            rows: vec![row("Starfall Drift"), wished("Starfall Drift Remastered")],
            queue: vec![queued("Hollow Crown", "epic", EntryKind::Owned)],
            family: vec![family_app("1", "Orchard Signal", "Ana", None)],
            ..World::default()
        };
        let sources = world.sources();

        for (at, record) in world.rows.iter().enumerate() {
            let title = &record.title;
            let asked = answer(title, &sources).expect("a title");
            assert_eq!(
                record_answer(at, &sources).verdict,
                asked.verdict,
                "{title}"
            );
        }
        // The wished remaster sees the original that the user owns.
        assert_eq!(record_answer(1, &sources).verdict, Verdict::Check);

        // A record whose title normalises to nothing still has its verdict.
        let odd = World {
            rows: vec![row("™")],
            ..World::default()
        };
        let found = record_answer(0, &odd.sources());
        assert_eq!(found.verdict, Verdict::Owned);
        assert_eq!(found.owned, [0]);
    }

    #[test]
    fn an_owned_record_asks_no_price() {
        let world = World {
            rows: vec![LibraryRow {
                wishlist_stores: vec!["epic".to_owned()],
                ..row("Saltmarsh")
            }],
            ..World::default()
        };

        let found = record_answer(0, &world.sources());

        assert_eq!(found.verdict, Verdict::Owned);
        assert_eq!(found.price, None);
        let ages = FactAges {
            family: Age::Off,
            luna: Age::Off,
            now: 1_800_000_000,
        };
        let price = &record_facts(0, &world.sources(), ages)[5];
        assert_eq!(
            (price.value.as_str(), price.source.as_str()),
            ("Not asked", "You own it: no price to watch")
        );
    }

    #[test]
    fn the_facts_say_where_each_one_comes_from() {
        let now = 1_800_000_000;
        let record = LibraryRow {
            owned_stores: vec!["gog".to_owned(), "steam".to_owned()],
            playtime_minutes: 720,
            last_played_at: Some(now - 3 * 86_400),
            ..row("Hollow Crown")
        };
        let wish = wished("Kestrel Point");
        let world = World {
            prices: vec![PriceRow {
                amount: 749,
                captured_at: now - 3 * 3600,
                ..price(&wish)
            }],
            rows: vec![
                record,
                wish,
                LibraryRow {
                    owned_stores: vec!["gog".to_owned()],
                    ..row("Only GOG")
                },
            ],
            family: vec![family_app("1", "Hollow Crown", "Marco", None)],
            ..World::default()
        };
        let ages = FactAges {
            family: Age::At(now - 86_400 - 60),
            luna: Age::Off,
            now,
        };

        let facts = record_facts(0, &world.sources(), ages);
        let labels: Vec<&str> = facts.iter().map(|f| f.label).collect();
        assert_eq!(
            labels,
            [
                "Played",
                "Last played",
                "Time to beat",
                "Steam Family",
                "Luna",
                "Price"
            ]
        );
        assert_eq!(facts[0].value, "12 h");
        assert_eq!(facts[0].source, "Steam only. GOG publishes no hours.");
        assert_eq!(facts[1].value, "3 days ago");
        assert_eq!(facts[1].source, "Steam");
        assert_eq!(facts[2].value, "Not known");
        assert_eq!(facts[3].value, "Marco can lend it");
        assert_eq!(facts[3].source, "Read yesterday");
        assert_eq!(facts[4].value, "Switched off");

        let wish = record_facts(1, &world.sources(), ages);
        assert_eq!(wish[5].value, "€7.49 at GOG");
        assert_eq!(wish[5].source, "IsThereAnyDeal, read 3 h ago");

        let gog = record_facts(2, &world.sources(), ages);
        assert_eq!(gog[0].value, "No data");
        assert!(gog[0].source.starts_with("Only Steam reports hours."));
    }
}
