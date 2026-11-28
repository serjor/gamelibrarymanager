//! The shelf "Lately on Steam" of the home, pure and out of the interface.
//!
//! It is the one shelf that plan 0012 kept of the screen that proposed what to
//! play: five covers from the last time played that Steam publishes, with no
//! status in the rule. The home must not depend on data that the user writes.

use std::cmp::Ordering;

use storage::repositories::LibraryRow;

use super::text::compare_titles;

/// A live owned copy is necessary: a wished-for or removed record is not
/// playable.
fn has_live_copy(row: &LibraryRow) -> bool {
    !row.owned_stores.is_empty()
}

fn by_title(a: &LibraryRow, b: &LibraryRow) -> Ordering {
    compare_titles(&a.sort_title, &b.sort_title)
}

/// The most recent first, and the games that publish no date last.
///
/// Only Steam publishes the last time played, thus a GOG game comes here with
/// no date even if you played it yesterday. It goes last, which is what you
/// can declare; to hold it as "never played" would be to invent data.
fn by_last_played(a: &LibraryRow, b: &LibraryRow) -> Ordering {
    match (a.last_played_at, b.last_played_at) {
        (None, None) => by_title(a, b),
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(a), Some(b)) => b.cmp(&a),
    }
}

/// How many covers the shelf "Lately on Steam" of the home shows.
pub const LATELY: usize = 5;

/// The shelf "Lately on Steam" of the home: the records with a live owned copy
/// and a last time played, the most recent first, [`LATELY`] at most.
///
/// No status is in the rule: the home must not depend on data that the user
/// writes. Only Steam publishes the last time played, thus a game of GOG or of
/// Epic is not on it, and a record with no live copy is not on it either (see
/// `docs/ui/record-with-no-live-copy.md`).
pub fn lately_on_steam(rows: &[LibraryRow]) -> Vec<usize> {
    let mut found = select(rows, |row| row.last_played_at.is_some(), by_last_played);
    found.truncate(LATELY);
    found
}

/// The positions of the owned rows that pass `keep`, in the order of `order`.
fn select(
    rows: &[LibraryRow],
    keep: impl Fn(&LibraryRow) -> bool,
    order: impl Fn(&LibraryRow, &LibraryRow) -> Ordering,
) -> Vec<usize> {
    let mut found: Vec<usize> = rows
        .iter()
        .enumerate()
        .filter(|(_, row)| has_live_copy(row) && keep(row))
        .map(|(at, _)| at)
        .collect();
    found.sort_by(|&a, &b| order(&rows[a], &rows[b]));
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::fixtures::{row, titles, wished};

    #[test]
    fn lately_on_steam_puts_the_most_recent_first_and_leaves_out_gog() {
        let played = |title: &str, at: i64| LibraryRow {
            last_played_at: Some(at),
            ..row(title)
        };
        let gog = LibraryRow {
            owned_stores: vec!["gog".to_owned()],
            ..row("Only on GOG")
        };
        let mut rows = vec![gog, played("Old", 10), played("New", 30)];
        rows.extend((0..5).map(|i| played(&format!("Middle {i}"), 20 - i)));

        let shelf = lately_on_steam(&rows);

        assert_eq!(shelf.len(), LATELY);
        assert_eq!(
            titles(&rows, &shelf),
            ["New", "Middle 0", "Middle 1", "Middle 2", "Middle 3"]
        );
    }

    #[test]
    fn a_wished_or_gone_record_is_not_on_lately() {
        let wished_one = LibraryRow {
            last_played_at: Some(30),
            ..wished("Wished")
        };
        let gone = LibraryRow {
            owned_stores: Vec::new(),
            last_played_at: Some(20),
            ..row("Gone")
        };
        let rows = [wished_one, gone];

        assert!(lately_on_steam(&rows).is_empty());
    }
}
