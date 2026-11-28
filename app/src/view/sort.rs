//! The sort of the library, pure and out of the interface, as the filter is.

use std::borrow::Cow;
use std::cmp::Ordering;

use storage::repositories::LibraryRow;

use super::status::status_order;
use super::text::compare_titles;

/// The columns that the library can sort by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SortField {
    Title,
    Year,
    Genre,
    Stores,
    Hours,
    Last,
    Status,
    Rating,
}

/// A column and a direction. The default is by title, from A to Z.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sort {
    pub field: SortField,
    pub desc: bool,
}

impl Default for Sort {
    fn default() -> Self {
        Self {
            field: SortField::Title,
            desc: false,
        }
    }
}

/// What a sort compares: text or a number. The wishlist uses it too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SortKey<'a> {
    Text(Cow<'a, str>),
    Number(i64),
}

impl SortKey<'_> {
    fn compare(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Text(a), Self::Text(b)) => compare_titles(a, b),
            (Self::Number(a), Self::Number(b)) => a.cmp(b),
            // One field gives one type of key, thus this does not occur.
            (Self::Number(_), Self::Text(_)) => Ordering::Less,
            (Self::Text(_), Self::Number(_)) => Ordering::Greater,
        }
    }
}

/// The comparison that the library and the wishlist share.
///
/// The rows with no data go last **in the two directions**, and the tie break
/// does not change with the direction, so that the order stays.
pub(crate) fn compare_keys(
    a: Option<SortKey<'_>>,
    b: Option<SortKey<'_>>,
    desc: bool,
    tie_break: impl FnOnce() -> Ordering,
) -> Ordering {
    match (a, b) {
        (None, None) => tie_break(),
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(a), Some(b)) => match a.compare(&b) {
            Ordering::Equal => tie_break(),
            compared if desc => compared.reverse(),
            compared => compared,
        },
    }
}

/// What the sort compares in each row, or `None` when there is no data.
///
/// Zero hours and "never played" count as absent data, and that is deliberate.
/// It is the same as what the query does with the `rtime_last_played: 0` of
/// Steam: a user who sorts by hours wants to see first the games that they
/// have played, not a wall of zeros.
fn value(row: &LibraryRow, field: SortField) -> Option<SortKey<'_>> {
    match field {
        SortField::Title => Some(SortKey::Text(Cow::Borrowed(&row.sort_title))),
        SortField::Year => row.release_year.map(|year| SortKey::Number(year.into())),
        SortField::Genre => row
            .genres
            .first()
            .map(|genre| SortKey::Text(Cow::Borrowed(genre.as_str()))),
        SortField::Stores => match row.owned_stores.as_slice() {
            [] => None,
            [only] => Some(SortKey::Text(Cow::Borrowed(only.as_str()))),
            stores => Some(SortKey::Text(Cow::Owned(stores.join(" ")))),
        },
        SortField::Hours => {
            (row.playtime_minutes != 0).then_some(SortKey::Number(row.playtime_minutes))
        }
        SortField::Last => row.last_played_at.map(SortKey::Number),
        SortField::Status => row
            .status
            .map(|status| SortKey::Number(status_order(status) as i64)),
        SortField::Rating => row.rating.map(|rating| SortKey::Number(rating.into())),
    }
}

/// The title always decides when two rows are equal, so that the order stays.
fn tie_break(a: &LibraryRow, b: &LibraryRow) -> Ordering {
    compare_titles(&a.sort_title, &b.sort_title)
}

/// Which of two rows goes first with this sort.
///
/// The rows with no data go last **in the two directions**. To invert the
/// order to see the games with the fewest hours must not fill the first screen
/// with the games that you have never opened: that is not "few hours", it is
/// "no data", and they are two different questions.
pub fn compare_rows(a: &LibraryRow, b: &LibraryRow, sort: Sort) -> Ordering {
    compare_keys(
        value(a, sort.field),
        value(b, sort.field),
        sort.desc,
        || tie_break(a, b),
    )
}

/// Sorts positions in `rows`, in place. Use it after `apply_filters`: the
/// filter gives the positions and this puts them in order.
///
/// The sort is stable: two rows that are equal in everything keep the order
/// that they had.
pub fn sort_positions(rows: &[LibraryRow], positions: &mut [usize], sort: Sort) {
    positions.sort_by(|&a, &b| compare_rows(&rows[a], &rows[b], sort));
}

/// All of `rows` in order, as positions in `rows`. The rows do not move.
pub fn apply_sort(rows: &[LibraryRow], sort: Sort) -> Vec<usize> {
    let mut positions: Vec<usize> = (0..rows.len()).collect();
    sort_positions(rows, &mut positions, sort);
    positions
}

#[cfg(test)]
mod tests {
    use domain::PlayStatus;

    use super::*;
    use crate::view::fixtures::{row, titles};

    fn sorted(library: &[LibraryRow], field: SortField, desc: bool) -> Vec<&str> {
        titles(library, &apply_sort(library, Sort { field, desc }))
    }

    fn played(title: &str, minutes: i64) -> LibraryRow {
        LibraryRow {
            playtime_minutes: minutes,
            ..row(title)
        }
    }

    fn by_hours() -> Vec<LibraryRow> {
        vec![
            played("Never opened", 0),
            played("Many", 3000),
            played("Few", 120),
        ]
    }

    #[test]
    fn by_hours_from_most_to_least_puts_the_games_not_played_last() {
        assert_eq!(
            sorted(&by_hours(), SortField::Hours, true),
            ["Many", "Few", "Never opened"]
        );
    }

    /// It is the rule that is hardest to believe and the most useful: to
    /// invert the order to see the games that you have played least must not
    /// fill the screen with the games that you have never opened.
    #[test]
    fn and_from_least_to_most_too_because_no_data_is_not_few_hours() {
        assert_eq!(
            sorted(&by_hours(), SortField::Hours, false),
            ["Few", "Many", "Never opened"]
        );
    }

    /// A game that is only in GOG has no last game played even if you played
    /// it: the store does not publish it. It is not "a long time ago", it is
    /// "no data".
    #[test]
    fn by_the_last_game_played_puts_last_what_no_store_knows() {
        let last = |title: &str, at: Option<i64>| LibraryRow {
            last_played_at: at,
            ..row(title)
        };
        let library = [
            last("Only in GOG", None),
            last("Recent", Some(1_750_000_000)),
            last("Old", Some(1_400_000_000)),
        ];

        assert_eq!(
            sorted(&library, SortField::Last, true),
            ["Recent", "Old", "Only in GOG"]
        );
    }

    #[test]
    fn the_title_breaks_the_tie_so_that_the_order_stays_between_two_starts() {
        let year = |title: &str| LibraryRow {
            release_year: Some(2017),
            ..row(title)
        };
        let library = [year("Zelda"), year("Alba")];

        assert_eq!(sorted(&library, SortField::Year, false), ["Alba", "Zelda"]);
        assert_eq!(sorted(&library, SortField::Year, true), ["Alba", "Zelda"]);
    }

    #[test]
    fn by_status_it_follows_the_path_of_a_game_not_the_alphabet() {
        let status = |title: &str, status: Option<PlayStatus>| LibraryRow {
            status,
            ..row(title)
        };
        let library = [
            status("D", Some(PlayStatus::Abandoned)),
            status("A", Some(PlayStatus::Backlog)),
            status("C", Some(PlayStatus::Finished)),
            status("B", Some(PlayStatus::Playing)),
            status("E", None),
        ];

        assert_eq!(
            sorted(&library, SortField::Status, false),
            ["A", "B", "C", "D", "E"]
        );
    }

    /// In TypeScript the test looked at the list after the sort. Here the
    /// type says it: the rows come in as `&[LibraryRow]`. What stays to assert
    /// is that the positions are positions in the list as it was given.
    #[test]
    fn sorts_and_does_not_touch_the_list_that_it_receives() {
        let library = [row("B"), row("A")];
        let positions = apply_sort(&library, Sort::default());

        assert_eq!(positions, [1, 0]);
        assert_eq!(titles(&library, &[0, 1]), ["B", "A"]);
    }

    #[test]
    fn sorts_only_the_positions_that_the_filter_gave() {
        let library = [row("C"), row("B"), row("A")];
        let mut positions = vec![0, 2];
        sort_positions(&library, &mut positions, Sort::default());
        assert_eq!(positions, [2, 0]);
    }

    #[test]
    fn by_stores_and_by_genre_put_last_the_rows_with_none() {
        let with = |title: &str, stores: &[&str], genres: &[&str]| LibraryRow {
            owned_stores: stores.iter().map(|&store| store.to_owned()).collect(),
            genres: genres.iter().map(|&genre| genre.to_owned()).collect(),
            ..row(title)
        };
        let library = [
            with("None", &[], &[]),
            with("Steam", &["steam"], &["Shooter"]),
            with("Both", &["gog", "steam"], &["RPG"]),
        ];

        assert_eq!(
            sorted(&library, SortField::Stores, false),
            ["Both", "Steam", "None"]
        );
        assert_eq!(
            sorted(&library, SortField::Stores, true),
            ["Steam", "Both", "None"]
        );
        assert_eq!(
            sorted(&library, SortField::Genre, false),
            ["Both", "Steam", "None"]
        );
    }
}
