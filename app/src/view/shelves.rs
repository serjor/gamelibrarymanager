//! The last five games played on Steam, including loans and copies that
//! still need review. A place on this shelf never creates a library record.

use std::collections::HashSet;

use domain::{EntryKind, FamilyApp};
use storage::repositories::LibraryRow;

use super::text::compare_titles;
use crate::commands::ReviewItem;

pub const LATELY: usize = 5;

/// A position in one of the three lists, as for the suggestions of the question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recent {
    Owned(usize),
    Review(usize),
    Family(usize),
}

/// Sort all three lists together before taking five. Use app IDs for
/// duplicates. A demo and the full game can have almost the same name.
pub fn lately_on_steam(
    rows: &[LibraryRow],
    queue: &[ReviewItem],
    family: &[FamilyApp],
) -> Vec<Recent> {
    let mut plays = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        if let Some(at) = row.last_played_at.filter(|&t| t > 0)
            && row.owned_stores.iter().any(|store| store == "steam")
        {
            plays.push((
                at,
                row.title.as_str(),
                row.steam_app_ids.as_slice(),
                Recent::Owned(i),
            ));
        }
    }
    for (i, item) in queue.iter().enumerate() {
        if item.store == "steam"
            && item.kind == EntryKind::Owned
            && let Some(at) = item.last_played_at.filter(|&t| t > 0)
        {
            plays.push((
                at,
                item.title.as_str(),
                std::slice::from_ref(&item.store_app_id),
                Recent::Review(i),
            ));
        }
    }
    for (i, app) in family.iter().enumerate() {
        if let Some(at) = app.last_played_at.filter(|&t| t > 0) {
            plays.push((
                at,
                app.title.as_str(),
                std::slice::from_ref(&app.app_id),
                Recent::Family(i),
            ));
        }
    }
    plays.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| compare_titles(a.1, b.1)));

    let mut seen = HashSet::new();
    plays
        .into_iter()
        .filter_map(|(_, _, ids, position)| {
            if ids.iter().any(|id| seen.contains(id)) {
                return None;
            }
            seen.extend(ids);
            Some(position)
        })
        .take(LATELY)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::fixtures::{family_app, queued, row, wished};

    fn played(title: &str, at: i64) -> LibraryRow {
        LibraryRow {
            last_played_at: Some(at),
            ..row(title)
        }
    }

    #[test]
    fn all_three_sources_compete_for_the_same_five_places() {
        let rows: Vec<_> = (1..=5).map(|i| played(&format!("Owned {i}"), i)).collect();
        let demo = ReviewItem {
            store_app_id: "10".to_owned(),
            last_played_at: Some(6),
            playtime_minutes: Some(165),
            ..queued("Demo", "steam", EntryKind::Owned)
        };
        let loan = FamilyApp {
            last_played_at: Some(7),
            playtime_minutes: Some(5052),
            ..family_app("20", "Loan", "Ana", None)
        };
        let shelf = lately_on_steam(&rows, &[demo], &[loan]);
        assert_eq!(
            shelf,
            [
                Recent::Family(0),
                Recent::Review(0),
                Recent::Owned(4),
                Recent::Owned(3),
                Recent::Owned(2)
            ]
        );
    }

    #[test]
    fn the_latest_play_of_an_app_counts_once_even_if_the_title_changed() {
        let game = LibraryRow {
            steam_app_ids: vec!["10".to_owned()],
            ..played("Game", 30)
        };
        let loan = FamilyApp {
            last_played_at: Some(10),
            ..family_app("10", "Old name", "Ana", None)
        };
        let other = FamilyApp {
            last_played_at: Some(20),
            ..family_app("20", "Game", "Luis", None)
        };
        let shelf = lately_on_steam(&[game], &[], &[loan, other]);
        assert_eq!(shelf, [Recent::Owned(0), Recent::Family(1)]);
    }

    #[test]
    fn a_wish_a_removed_copy_or_a_missing_play_date_cannot_enter_the_shelf() {
        let rows = [
            LibraryRow {
                last_played_at: Some(30),
                ..wished("Wished")
            },
            LibraryRow {
                owned_stores: Vec::new(),
                ..played("Gone", 20)
            },
            LibraryRow {
                owned_stores: vec!["gog".to_owned()],
                ..played("GOG", 30)
            },
            played("Never", 0),
        ];
        let queue = [
            ReviewItem {
                last_played_at: Some(40),
                ..queued("Wanted", "steam", EntryKind::Wishlist)
            },
            ReviewItem {
                last_played_at: Some(50),
                ..queued("Other", "epic", EntryKind::Owned)
            },
        ];
        assert!(
            lately_on_steam(&rows, &queue, &[family_app("1", "Unplayed", "Ana", None)]).is_empty()
        );
    }
}
