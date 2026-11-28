//! The filter of the library, pure and out of the interface: it runs at each
//! key press over thousands of rows, and thus you can test it without you
//! build a screen.

use std::collections::BTreeSet;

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

/// The filters of the library. `None` in a field is "do not filter by this",
/// and [`Filters::default`] filters nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filters {
    pub search: String,
    /// A store that has an owned copy of the game.
    pub store: Option<String>,
    pub status: Option<StatusFilter>,
    pub genre: Option<String>,
    pub availability: Option<Availability>,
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
    }
}

/// A record with no owned copy and no wishlist copy left the stores.
pub fn is_no_longer_in_store(row: &LibraryRow) -> bool {
    row.owned_stores.is_empty() && row.wishlist_stores.is_empty() && row.manual_wishes.is_empty()
}

/// The rows that pass the filters, as positions in `rows` and in the order of
/// `rows`.
pub fn apply_filters(rows: &[LibraryRow], filters: &Filters) -> Vec<usize> {
    let needle = fold(filters.search.trim());

    rows.iter()
        .enumerate()
        .filter(|(_, row)| matches(row, filters, &needle))
        .map(|(at, _)| at)
        .collect()
}

/// Whether one row passes the filters. `needle` is the search, already folded.
fn matches(row: &LibraryRow, filters: &Filters, needle: &str) -> bool {
    if !contains_folded(&row.title, needle) {
        return false;
    }
    if let Some(store) = &filters.store
        && !row.owned_stores.contains(store)
    {
        return false;
    }
    if let Some(genre) = &filters.genre
        && !row.genres.contains(genre)
    {
        return false;
    }
    if filters.availability == Some(Availability::Gone) && !is_no_longer_in_store(row) {
        return false;
    }
    match filters.status {
        None => true,
        Some(StatusFilter::Unset) => row.status.is_none(),
        Some(StatusFilter::Is(status)) => row.status == Some(status),
    }
}

/// The stores that have an owned copy, with no repeats and sorted.
pub fn collect_stores(rows: &[LibraryRow]) -> Vec<String> {
    distinct(rows.iter().flat_map(|row| &row.owned_stores))
}

/// The genres of the library, with no repeats and sorted.
pub fn collect_genres(rows: &[LibraryRow]) -> Vec<String> {
    distinct(rows.iter().flat_map(|row| &row.genres))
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
}
