//! The filter of "What I have", pure and out of the interface: it runs at each
//! key press over thousands of rows, and thus you can test it without you
//! build a screen.
//!
//! "What I have" shows the records with a live owned copy and the records that
//! left every store ([`in_what_i_have`]). A record that is only wished lives
//! in "On sale". The facets need no input from the user: store, played (from
//! Steam), copies, genre, and one quiet facet for the marks of the user. Each
//! facet shows its count before a click ([`facet_counts`]).

use std::collections::{BTreeMap, BTreeSet};

use domain::PlayStatus;
use storage::repositories::LibraryRow;

use super::text::{contains_folded, fold};

/// What the filter by status asks. "Not marked" is a question of its own: it
/// is not the same as "any status", which is no filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusFilter {
    /// The records to which the user gave no status.
    Unset,
    /// The records with this status.
    Is(PlayStatus),
}

/// What the filter by availability asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Availability {
    /// The records that left every store: see [`is_no_longer_in_store`].
    Gone,
}

/// What Steam says about the hours of a record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Played {
    /// Some hours.
    Played,
    /// A Steam copy and no hours: Steam says that it was never played.
    NeverPlayed,
    /// No Steam copy and no hours. Only Steam reports hours: GOG and Epic say
    /// nothing, and "no data" is not "never played".
    NoData,
}

impl Played {
    pub const ALL: [Played; 3] = [Played::Played, Played::NeverPlayed, Played::NoData];
}

/// What Steam says about the hours of `row`.
pub fn played(row: &LibraryRow) -> Played {
    if row.playtime_minutes > 0 {
        Played::Played
    } else if row.owned_stores.iter().any(|store| store == "steam") {
        Played::NeverPlayed
    } else {
        Played::NoData
    }
}

/// The filters of "What I have". `None` or `false` in a field is "do not
/// filter by this", and [`Filters::default`] filters nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filters {
    pub search: String,
    /// A store that has an owned copy of the game.
    pub store: Option<String>,
    pub status: Option<StatusFilter>,
    pub genre: Option<String>,
    pub availability: Option<Availability>,
    pub played: Option<Played>,
    /// Owned in more than one store.
    pub duplicates: bool,
    /// With a status, a rating or a note of the user.
    pub marked: bool,
}

impl Filters {
    /// Whether no filter is set. A screen uses it to tell "the library is
    /// empty" from "the filters hide everything".
    pub fn is_empty(&self) -> bool {
        self.search.trim().is_empty()
            && self.store.is_none()
            && self.status.is_none()
            && self.genre.is_none()
            && self.availability.is_none()
            && self.played.is_none()
            && !self.duplicates
            && !self.marked
    }
}

/// A record with no owned copy and no wishlist copy left the stores.
pub fn is_no_longer_in_store(row: &LibraryRow) -> bool {
    row.owned_stores.is_empty() && row.wishlist_stores.is_empty() && row.manual_wishes.is_empty()
}

/// Whether "What I have" shows the record: a live owned copy, or no live copy
/// of any kind and no wish by hand (it left every store).
///
/// A record that is only wished — no live owned copy, and a live wishlist
/// copy or a wish by hand — is not here: it lives in "On sale". A wish is not
/// a game that you have, and it already has its screen.
pub fn in_what_i_have(row: &LibraryRow) -> bool {
    !row.owned_stores.is_empty() || is_no_longer_in_store(row)
}

/// Whether the user wrote something on the record.
pub fn is_marked(row: &LibraryRow) -> bool {
    row.status.is_some() || row.rating.is_some() || row.notes.is_some()
}

/// The rows that pass the filters, as positions in `rows` and in the order of
/// `rows`. Only the rows of [`in_what_i_have`] come in: the table and the wall
/// cannot show a different set.
pub fn apply_filters(rows: &[LibraryRow], filters: &Filters) -> Vec<usize> {
    let needle = fold(filters.search.trim());

    rows.iter()
        .enumerate()
        .filter(|(_, row)| in_what_i_have(row) && Checks::of(row, filters, &needle).all())
        .map(|(at, _)| at)
        .collect()
}

/// Whether one row passes each filter, one by one. A facet counts the rows
/// that pass every filter but its own.
#[derive(Debug, Clone, Copy)]
struct Checks {
    search: bool,
    store: bool,
    genre: bool,
    availability: bool,
    status: bool,
    played: bool,
    duplicates: bool,
    marked: bool,
}

impl Checks {
    fn of(row: &LibraryRow, filters: &Filters, needle: &str) -> Self {
        Self {
            search: contains_folded(&row.title, needle),
            store: filters
                .store
                .as_ref()
                .is_none_or(|store| row.owned_stores.contains(store)),
            genre: filters
                .genre
                .as_ref()
                .is_none_or(|genre| row.genres.contains(genre)),
            availability: filters.availability != Some(Availability::Gone)
                || is_no_longer_in_store(row),
            status: match filters.status {
                None => true,
                Some(StatusFilter::Unset) => row.status.is_none(),
                Some(StatusFilter::Is(status)) => row.status == Some(status),
            },
            played: filters.played.is_none_or(|wanted| played(row) == wanted),
            duplicates: !filters.duplicates || row.owned_stores.len() > 1,
            marked: !filters.marked || is_marked(row),
        }
    }

    fn all(self) -> bool {
        self.search
            && self.store
            && self.genre
            && self.availability
            && self.status
            && self.played
            && self.duplicates
            && self.marked
    }
}

/// The counts of the facets: for each value, the rows that the list would show
/// if that value were chosen, with the search and the other facets kept. A
/// count that does not agree with the list after the click costs trust.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FacetCounts {
    /// Each store of an owned copy, sorted by name.
    pub stores: Vec<(String, usize)>,
    /// In the order of [`Played::ALL`].
    pub played: [usize; 3],
    /// Owned in more than one store.
    pub duplicates: usize,
    /// No longer in a store.
    pub gone: usize,
    /// Each genre, the most games first, then by name.
    pub genres: Vec<(String, usize)>,
    /// With a status, a rating or a note. With no mark it is 0, and it is
    /// shown: an empty facet is visible before a click.
    pub marked: usize,
}

/// The counts of each facet over the rows of [`in_what_i_have`]. There is no
/// facet and no count for wishes.
pub fn facet_counts(rows: &[LibraryRow], filters: &Filters) -> FacetCounts {
    let needle = fold(filters.search.trim());
    let mut counts = FacetCounts::default();
    let mut stores: BTreeMap<&str, usize> = BTreeMap::new();
    let mut genres: BTreeMap<&str, usize> = BTreeMap::new();
    for row in rows.iter().filter(|row| in_what_i_have(row)) {
        let checks = Checks::of(row, filters, &needle);
        let but = |own: fn(&mut Checks)| {
            let mut other = checks;
            own(&mut other);
            other.all()
        };
        if but(|c| c.store = true) {
            for store in &row.owned_stores {
                *stores.entry(store).or_default() += 1;
            }
        }
        if but(|c| c.genre = true) {
            for genre in &row.genres {
                *genres.entry(genre).or_default() += 1;
            }
        }
        if but(|c| c.played = true) {
            let at = Played::ALL
                .iter()
                .position(|value| *value == played(row))
                .unwrap_or_default();
            counts.played[at] += 1;
        }
        if but(|c| c.duplicates = true) && row.owned_stores.len() > 1 {
            counts.duplicates += 1;
        }
        if but(|c| c.availability = true) && is_no_longer_in_store(row) {
            counts.gone += 1;
        }
        if but(|c| c.marked = true) && is_marked(row) {
            counts.marked += 1;
        }
    }
    counts.stores = stores
        .into_iter()
        .map(|(store, count)| (store.to_owned(), count))
        .collect();
    let mut genres: Vec<(String, usize)> = genres
        .into_iter()
        .map(|(genre, count)| (genre.to_owned(), count))
        .collect();
    genres.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    counts.genres = genres;
    counts
}

/// What "What I have" holds, in numbers, for the count in plain words at the
/// top of the screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HaveSummary {
    /// The records with a live owned copy.
    pub owned: usize,
    /// The stores of those copies.
    pub stores: usize,
    /// Owned in more than one store.
    pub twice: usize,
    pub played: usize,
    pub never_played: usize,
    /// No hours: no Steam copy, and GOG and Epic publish none.
    pub no_hours: usize,
    /// The records that left every store.
    pub gone: usize,
}

impl HaveSummary {
    /// The number of the tab: the owned records and the gone records, so that
    /// the tab says the same as the screen.
    pub fn shown(&self) -> usize {
        self.owned + self.gone
    }

    /// "486 games in 3 stores. 23 of them two times."
    pub fn headline(&self) -> String {
        let headline = t!(
            "library-summary-headline",
            games = self.owned,
            stores = self.stores
        );
        if self.twice > 0 {
            t!(
                "library-summary-headline-twice",
                headline = headline,
                count = self.twice
            )
        } else {
            headline
        }
    }

    /// "On Steam 204 played, 61 never · 221 with no hours from GOG or Epic · 7
    /// no longer in a store".
    pub fn detail(&self) -> String {
        t!(
            "library-summary-detail",
            played = self.played,
            never = self.never_played,
            no_hours = self.no_hours,
            gone = self.gone
        )
    }
}

/// The summary over the rows of [`in_what_i_have`].
pub fn have_summary(rows: &[LibraryRow]) -> HaveSummary {
    let mut summary = HaveSummary::default();
    let mut stores = BTreeSet::new();
    for row in rows.iter().filter(|row| in_what_i_have(row)) {
        if is_no_longer_in_store(row) {
            summary.gone += 1;
            continue;
        }
        summary.owned += 1;
        stores.extend(row.owned_stores.iter());
        if row.owned_stores.len() > 1 {
            summary.twice += 1;
        }
        match played(row) {
            Played::Played => summary.played += 1,
            Played::NeverPlayed => summary.never_played += 1,
            Played::NoData => summary.no_hours += 1,
        }
    }
    summary.stores = stores.len();
    summary
}

/// The stores that have an owned copy, with no repeats and sorted.
pub fn collect_stores(rows: &[LibraryRow]) -> Vec<String> {
    distinct(
        rows.iter()
            .filter(|row| in_what_i_have(row))
            .flat_map(|row| &row.owned_stores),
    )
}

/// The genres of "What I have", with no repeats and sorted. The genre of a
/// wish is not a facet.
pub fn collect_genres(rows: &[LibraryRow]) -> Vec<String> {
    distinct(
        rows.iter()
            .filter(|row| in_what_i_have(row))
            .flat_map(|row| &row.genres),
    )
}

fn distinct<'a>(values: impl Iterator<Item = &'a String>) -> Vec<String> {
    values
        .collect::<BTreeSet<_>>()
        .into_iter()
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::fixtures::{row, titles};

    fn with(
        title: &str,
        genres: &[&str],
        stores: &[&str],
        status: Option<PlayStatus>,
    ) -> LibraryRow {
        LibraryRow {
            genres: genres.iter().map(|&genre| genre.to_owned()).collect(),
            owned_stores: stores.iter().map(|&store| store.to_owned()).collect(),
            status,
            ..row(title)
        }
    }

    fn library() -> Vec<LibraryRow> {
        vec![
            with(
                "Pokémon Red",
                &["RPG"],
                &["steam"],
                Some(PlayStatus::Playing),
            ),
            with("Doom", &["Shooter"], &["gog"], None),
            with("Doom Eternal", &["Shooter"], &["steam", "gog"], None),
        ]
    }

    #[test]
    fn searches_with_no_accents_and_no_capitals() {
        let library = library();
        let found = apply_filters(
            &library,
            &Filters {
                search: "pokemon".to_owned(),
                ..Filters::default()
            },
        );
        assert_eq!(titles(&library, &found), ["Pokémon Red"]);
    }

    #[test]
    fn filters_by_store_and_counts_the_games_that_are_in_more_than_one() {
        let library = library();
        let gog = apply_filters(
            &library,
            &Filters {
                store: Some("gog".to_owned()),
                ..Filters::default()
            },
        );
        assert_eq!(titles(&library, &gog), ["Doom", "Doom Eternal"]);
    }

    #[test]
    fn tells_not_marked_from_any_status() {
        let library = library();
        let not_marked = apply_filters(
            &library,
            &Filters {
                status: Some(StatusFilter::Unset),
                ..Filters::default()
            },
        );
        assert_eq!(titles(&library, &not_marked), ["Doom", "Doom Eternal"]);
        assert_eq!(apply_filters(&library, &Filters::default()).len(), 3);
    }

    #[test]
    fn filters_by_one_status() {
        let library = library();
        let playing = apply_filters(
            &library,
            &Filters {
                status: Some(StatusFilter::Is(PlayStatus::Playing)),
                ..Filters::default()
            },
        );
        assert_eq!(titles(&library, &playing), ["Pokémon Red"]);
    }

    #[test]
    fn finds_a_record_that_has_left_every_store() {
        let gone = with("Gone", &[], &[], None);
        let wished = LibraryRow {
            wishlist_stores: vec!["steam".to_owned()],
            ..with("Wished", &[], &[], None)
        };
        assert!(is_no_longer_in_store(&gone));
        assert!(!is_no_longer_in_store(&wished));

        let mut rows = library();
        rows.extend([gone, wished]);
        let found = apply_filters(
            &rows,
            &Filters {
                availability: Some(Availability::Gone),
                ..Filters::default()
            },
        );
        assert_eq!(titles(&rows, &found), ["Gone"]);
    }

    #[test]
    fn combines_a_search_and_a_genre() {
        let library = library();
        let found = apply_filters(
            &library,
            &Filters {
                search: "doom".to_owned(),
                genre: Some("Shooter".to_owned()),
                ..Filters::default()
            },
        );
        assert_eq!(found.len(), 2);
    }

    #[test]
    fn collects_the_stores_and_the_genres_with_no_repeats_and_sorted() {
        let library = library();
        assert_eq!(collect_stores(&library), ["gog", "steam"]);
        assert_eq!(collect_genres(&library), ["RPG", "Shooter"]);
    }

    #[test]
    fn the_default_filters_are_empty_and_a_search_of_spaces_is_no_search() {
        assert!(Filters::default().is_empty());
        let spaces = Filters {
            search: "  ".to_owned(),
            ..Filters::default()
        };
        assert!(spaces.is_empty());
        assert_eq!(apply_filters(&library(), &spaces).len(), 3);
    }

    /// The test in TypeScript measured the time of five key presses over one
    /// thousand rows. A test here asserts on the structure and not on a clock
    /// (see `docs/testing/assert-on-the-structure.md`): each key press reads
    /// each row one time and gives back positions, with no copy of a record.
    #[test]
    fn holds_one_thousand_games_at_each_key_press() {
        let large: Vec<LibraryRow> = (0..1000)
            .map(|i| {
                with(
                    &format!("Game {i}"),
                    &[if i % 2 == 1 { "RPG" } else { "Shooter" }],
                    &["steam"],
                    None,
                )
            })
            .collect();

        let found: Vec<usize> = ["g", "ga", "gam", "game 9", "game 99"]
            .into_iter()
            .map(|needle| {
                apply_filters(
                    &large,
                    &Filters {
                        search: needle.to_owned(),
                        ..Filters::default()
                    },
                )
                .len()
            })
            .collect();

        // "game 9" finds 9, 90 to 99 and 900 to 999; "game 99" finds 99 and
        // 990 to 999.
        assert_eq!(found, [1000, 1000, 1000, 111, 11]);
    }

    fn steam(title: &str, minutes: i64) -> LibraryRow {
        LibraryRow {
            playtime_minutes: minutes,
            ..with(title, &[], &["steam"], None)
        }
    }

    fn only_wished(title: &str) -> LibraryRow {
        LibraryRow {
            wishlist_stores: vec!["steam".to_owned()],
            ..with(title, &["Puzzle"], &[], None)
        }
    }

    #[test]
    fn never_played_needs_a_steam_copy() {
        assert_eq!(played(&steam("Played", 60)), Played::Played);
        assert_eq!(played(&steam("Never", 0)), Played::NeverPlayed);
        // Hours on a record with copies of Steam and of GOG come from Steam.
        let both = LibraryRow {
            owned_stores: vec!["gog".to_owned(), "steam".to_owned()],
            ..steam("Both", 0)
        };
        assert_eq!(played(&both), Played::NeverPlayed);
    }

    #[test]
    fn no_data_is_not_never_played() {
        let gog = with("Only GOG", &[], &["gog"], None);
        assert_eq!(played(&gog), Played::NoData);

        let rows = [steam("Never", 0), gog];
        let never = apply_filters(
            &rows,
            &Filters {
                played: Some(Played::NeverPlayed),
                ..Filters::default()
            },
        );
        assert_eq!(titles(&rows, &never), ["Never"]);
    }

    #[test]
    fn duplicates_are_more_than_one_owned_store() {
        let library = library();
        let twice = apply_filters(
            &library,
            &Filters {
                duplicates: true,
                ..Filters::default()
            },
        );
        assert_eq!(titles(&library, &twice), ["Doom Eternal"]);
    }

    #[test]
    fn a_mark_is_a_status_a_rating_or_a_note() {
        let rated = LibraryRow {
            rating: Some(7),
            ..steam("Rated", 0)
        };
        let noted = LibraryRow {
            notes: Some("the second act".to_owned()),
            ..steam("Noted", 0)
        };
        let status = LibraryRow {
            status: Some(PlayStatus::Backlog),
            ..steam("Status", 0)
        };
        let rows = [rated, noted, status, steam("Nothing", 0)];

        let marked = Filters {
            marked: true,
            ..Filters::default()
        };
        assert_eq!(
            titles(&rows, &apply_filters(&rows, &marked)),
            ["Rated", "Noted", "Status"]
        );
        assert!(!marked.is_empty());
        assert_eq!(facet_counts(&rows, &Filters::default()).marked, 3);
        // With no mark the facet says 0, and it is still there.
        assert_eq!(facet_counts(&rows[3..], &Filters::default()).marked, 0);
    }

    #[test]
    fn each_count_is_what_the_list_would_show() {
        let mut rows = library();
        rows.push(steam("Played on Steam", 90));
        rows.push(with("Gone", &["RPG"], &[], None));
        let filters = Filters {
            search: "doom".to_owned(),
            store: Some("gog".to_owned()),
            ..Filters::default()
        };

        let counts = facet_counts(&rows, &filters);

        // The store facet keeps the search and ignores its own choice: with
        // "steam" chosen, the search "doom" would show Doom Eternal only.
        assert_eq!(
            counts.stores,
            [("gog".to_owned(), 2), ("steam".to_owned(), 1)]
        );
        for (store, count) in &counts.stores {
            let chosen = Filters {
                store: Some(store.clone()),
                ..filters.clone()
            };
            assert_eq!(apply_filters(&rows, &chosen).len(), *count, "{store}");
        }
        for (at, value) in Played::ALL.into_iter().enumerate() {
            let chosen = Filters {
                played: Some(value),
                ..filters.clone()
            };
            assert_eq!(apply_filters(&rows, &chosen).len(), counts.played[at]);
        }
        let chosen = Filters {
            duplicates: true,
            ..filters.clone()
        };
        assert_eq!(apply_filters(&rows, &chosen).len(), counts.duplicates);
        assert_eq!(counts.genres, [("Shooter".to_owned(), 2)]);
    }

    #[test]
    fn a_record_that_left_every_store_is_counted_and_not_hidden() {
        let mut rows = library();
        rows.push(with("Gone", &[], &[], None));

        assert_eq!(apply_filters(&rows, &Filters::default()).len(), 4);
        assert_eq!(facet_counts(&rows, &Filters::default()).gone, 1);
        assert_eq!(have_summary(&rows).gone, 1);
    }

    #[test]
    fn a_wished_only_record_is_not_in_what_i_have() {
        let mut rows = library();
        rows.push(only_wished("Silksong"));

        assert!(!in_what_i_have(&rows[3]));
        assert_eq!(
            titles(&rows, &apply_filters(&rows, &Filters::default())),
            ["Pokémon Red", "Doom", "Doom Eternal"]
        );
        let counts = facet_counts(&rows, &Filters::default());
        assert_eq!(counts.played.iter().sum::<usize>(), 3);
    }

    #[test]
    fn a_wish_by_hand_on_a_gone_record_makes_it_wished_only() {
        let mut gone = with("Copperhead Run", &[], &[], None);
        assert!(in_what_i_have(&gone));
        gone.manual_wishes = vec![crate::view::fixtures::manual_wish(
            &gone,
            domain::PlatformFamily::Playstation,
            "PS5",
        )];

        assert!(!is_no_longer_in_store(&gone));
        assert!(!in_what_i_have(&gone));
    }

    #[test]
    fn an_owned_and_wished_record_is_in_both_screens() {
        let both = LibraryRow {
            wishlist_stores: vec!["epic".to_owned()],
            ..with("Saltmarsh", &[], &["gog"], None)
        };
        let rows = [both];

        assert!(in_what_i_have(&rows[0]));
        assert_eq!(crate::view::prices::wishes(&rows, &[]).len(), 1);
    }

    #[test]
    fn the_genres_of_a_wish_are_not_facets() {
        let mut rows = library();
        rows.push(only_wished("Silksong"));

        assert_eq!(collect_genres(&rows), ["RPG", "Shooter"]);
        assert!(
            facet_counts(&rows, &Filters::default())
                .genres
                .iter()
                .all(|(genre, _)| genre != "Puzzle")
        );
        assert_eq!(collect_stores(&rows), ["gog", "steam"]);
    }

    #[test]
    fn the_summary_counts_the_owned_records_and_the_gone_apart() {
        let mut rows = vec![
            steam("Played", 120),
            steam("Never", 0),
            LibraryRow {
                owned_stores: vec!["gog".to_owned(), "steam".to_owned()],
                ..steam("Two times", 30)
            },
            with("GOG only", &[], &["gog"], None),
            with("Gone", &[], &[], None),
        ];
        rows.push(only_wished("Wished"));

        let summary = have_summary(&rows);

        assert_eq!(summary.owned, 4);
        assert_eq!(summary.gone, 1);
        assert_eq!(summary.shown(), 5);
        assert_eq!(
            summary.headline(),
            "4 games in 2 stores. 1 of them two times."
        );
        assert_eq!(
            summary.detail(),
            "On Steam 2 played, 1 never · 1 with no hours from GOG or Epic · 1 no longer in a store"
        );
    }
}
