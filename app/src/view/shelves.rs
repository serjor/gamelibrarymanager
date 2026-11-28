//! The rules of "Today", pure and out of the interface, as the filter and the
//! sort of the library are.
//!
//! `now` comes in as a parameter and the clock is not read here: a rule that
//! looks at the time alone is not testable without you go through time, and
//! one half of the shelves depends on how long ago the last game was.

use std::cmp::Ordering;

use domain::PlayStatus;
use storage::repositories::LibraryRow;

use super::text::compare_titles;

const DAY: i64 = 86_400;
const SIX_MONTHS: i64 = 182 * DAY;

/// How many games go on a shelf. More than that, and the proposal is a list.
pub const PER_SHELF: usize = 12;

/// The shelves of "Today", in the order in which they are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShelfId {
    HalfDone,
    NotTouched,
    NeverStarted,
    TwoTimes,
}

impl ShelfId {
    /// A stable name, for the identifier of an element of the interface.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::HalfDone => "half-done",
            Self::NotTouched => "not-touched",
            Self::NeverStarted => "never-started",
            Self::TwoTimes => "two-times",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shelf {
    pub id: ShelfId,
    pub title: &'static str,
    /// Why these games are there. A shelf with no reason is a list.
    pub reason: &'static str,
    /// The games, as positions in the rows that `shelves` received.
    pub games: Vec<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Featured {
    /// The game, as a position in the rows that `featured` received.
    pub game: usize,
    pub reason: &'static str,
}

/// A live owned copy is necessary: a wished-for or removed record is not
/// playable.
fn has_live_copy(row: &LibraryRow) -> bool {
    !row.owned_stores.is_empty()
}

/// Finished or abandoned is a decision already made, and "Today" does not
/// open it again.
fn pending(row: &LibraryRow) -> bool {
    !matches!(
        row.status,
        Some(PlayStatus::Finished | PlayStatus::Abandoned)
    )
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

/// The shelves that have something in them, in the order in which they are
/// shown. The games of a shelf are positions in `rows`, and a shelf has
/// [`PER_SHELF`] of them at most.
///
/// An empty shelf is not given back. To show "you have not touched it for a
/// long time" with no game below it tells you nothing and turns the screen
/// into a list of headings, which is the opposite of a proposal.
///
/// `now` is seconds from the epoch.
pub fn shelves(rows: &[LibraryRow], now: i64) -> Vec<Shelf> {
    let candidates = [
        Shelf {
            id: ShelfId::HalfDone,
            title: "You stopped in the middle",
            reason: "Marked as \"playing\"",
            games: select(
                rows,
                |row| row.status == Some(PlayStatus::Playing),
                by_last_played,
            ),
        },
        Shelf {
            id: ShelfId::NotTouched,
            title: "You have not touched it for a long time",
            reason: "More than six months since the last game that the store publishes",
            games: select(
                rows,
                |row| {
                    pending(row)
                        && row
                            .last_played_at
                            .is_some_and(|last| now - last > SIX_MONTHS)
                },
                // The opposite of the others: the game that has waited the
                // longest first.
                |a, b| a.last_played_at.cmp(&b.last_played_at),
            ),
        },
        Shelf {
            id: ShelfId::NeverStarted,
            title: "Never started",
            reason: "In your library and with no game played",
            games: select(
                rows,
                |row| pending(row) && row.playtime_minutes == 0 && row.last_played_at.is_none(),
                by_title,
            ),
        },
        Shelf {
            id: ShelfId::TwoTimes,
            title: "You have it two times",
            reason: "The same record with a copy in more than one store",
            games: select(rows, |row| row.owned_stores.len() > 1, by_title),
        },
    ];

    candidates
        .into_iter()
        .filter(|shelf| !shelf.games.is_empty())
        .map(|mut shelf| {
            shelf.games.truncate(PER_SHELF);
            shelf
        })
        .collect()
}

/// The game proposed today, with the reason for the proposal. The game is a
/// position in `rows`.
///
/// The order of preference is the order of what is easiest to start again:
/// the game that you were playing always wins, because a proposal to start
/// something else while you have a game half done is exactly what makes the
/// pile grow.
///
/// When nothing is started, the selection changes with the day. The division
/// uses `now`, thus in the same day the result is always the same game — a
/// proposal that changes each time that the screen is shown is a slot machine
/// — and on the next day the result is a different game.
///
/// `now` is seconds from the epoch.
pub fn featured(rows: &[LibraryRow], now: i64) -> Option<Featured> {
    let playing = select(
        rows,
        |row| row.status == Some(PlayStatus::Playing),
        by_last_played,
    );
    if let Some(&game) = playing.first() {
        return Some(Featured {
            game,
            reason: "You have it half done",
        });
    }

    let never_started = select(
        rows,
        |row| pending(row) && row.playtime_minutes == 0,
        by_title,
    );
    if let Some(game) = of_the_day(&never_started, now) {
        return Some(Featured {
            game,
            reason: "You have never started it",
        });
    }

    let rest = select(rows, pending, by_title);
    of_the_day(&rest, now).map(|game| Featured {
        game,
        reason: "From the games that you have pending",
    })
}

fn of_the_day(games: &[usize], now: i64) -> Option<usize> {
    let count = i64::try_from(games.len()).ok().filter(|&count| count > 0)?;
    let at = now.div_euclid(DAY).rem_euclid(count);
    games.get(usize::try_from(at).ok()?).copied()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::view::fixtures::{row, titles, wished};

    /// A fixed moment: the rules divide at "six months ago".
    const NOW: i64 = 1_760_000_000;

    fn ids(rows: &[LibraryRow]) -> Vec<&'static str> {
        shelves(rows, NOW)
            .iter()
            .map(|shelf| shelf.id.as_str())
            .collect()
    }

    fn shelf(rows: &[LibraryRow], id: ShelfId) -> Vec<&str> {
        shelves(rows, NOW)
            .into_iter()
            .find(|shelf| shelf.id == id)
            .map(|shelf| titles(rows, &shelf.games))
            .unwrap_or_default()
    }

    fn played(title: &str, minutes: i64, last: Option<i64>) -> LibraryRow {
        LibraryRow {
            playtime_minutes: minutes,
            last_played_at: last,
            ..row(title)
        }
    }

    fn stores(stores: &[&str]) -> Vec<String> {
        stores.iter().map(|&store| store.to_owned()).collect()
    }

    fn featured_title(rows: &[LibraryRow], now: i64) -> Option<&str> {
        featured(rows, now).map(|found| rows[found.game].title.as_str())
    }

    /// That is not the same as empty shelves: the screen shows what there is,
    /// and a list of headings with nothing below them tells you nothing.
    #[test]
    fn an_empty_library_gives_back_no_shelf() {
        assert_eq!(shelves(&[], NOW), []);
        assert_eq!(featured(&[], NOW), None);
    }

    #[test]
    fn a_wished_for_game_is_not_proposed_you_cannot_play_it_today() {
        let wished = [LibraryRow {
            owned_stores: Vec::new(),
            wishlist_stores: stores(&["steam"]),
            ..row("Wished")
        }];
        assert_eq!(shelves(&wished, NOW), []);
        assert_eq!(featured(&wished, NOW), None);
    }

    #[test]
    fn a_record_that_left_every_store_is_not_proposed() {
        let gone = [LibraryRow {
            owned_stores: Vec::new(),
            status: Some(PlayStatus::Playing),
            ..played("Gone", 240, Some(NOW - DAY))
        }];
        assert_eq!(shelves(&gone, NOW), []);
        assert_eq!(featured(&gone, NOW), None);
    }

    /// Nothing started and nothing in two stores: those two do not appear.
    #[test]
    fn it_gives_back_only_the_shelves_that_have_something_in_them() {
        let library = [
            row("Never opened"),
            played("Left", 600, Some(NOW - 400 * DAY)),
        ];
        assert_eq!(ids(&library), ["not-touched", "never-started"]);
    }

    #[test]
    fn you_have_not_touched_it_for_a_long_time_starts_with_the_oldest() {
        let library = [
            played("One year ago", 600, Some(NOW - 370 * DAY)),
            played("Three years ago", 600, Some(NOW - 1100 * DAY)),
            // Below the limit: it does not come in.
            played("One month ago", 600, Some(NOW - 30 * DAY)),
        ];
        assert_eq!(
            shelf(&library, ShelfId::NotTouched),
            ["Three years ago", "One year ago"]
        );
    }

    /// It is a decision already made, and "Today" does not open it again. It
    /// does still count for "you have it two times", which is not a proposal
    /// but data about the copy.
    #[test]
    fn the_finished_and_abandoned_games_are_not_proposed_again() {
        let library = [
            LibraryRow {
                status: Some(PlayStatus::Finished),
                ..played("Finished", 600, Some(NOW - 400 * DAY))
            },
            LibraryRow {
                status: Some(PlayStatus::Abandoned),
                owned_stores: stores(&["steam", "gog"]),
                ..row("Abandoned")
            },
        ];
        assert_eq!(ids(&library), ["two-times"]);
    }

    /// GOG does not publish the last game played, thus it comes with no date.
    /// What you can declare is the hours: with hours played, it is started.
    #[test]
    fn a_game_only_in_gog_does_not_count_as_never_started_if_you_played_it() {
        let library = [
            LibraryRow {
                owned_stores: stores(&["gog"]),
                ..played("From GOG played", 240, None)
            },
            LibraryRow {
                owned_stores: stores(&["gog"]),
                ..row("From GOG never opened")
            },
        ];
        assert_eq!(
            shelf(&library, ShelfId::NeverStarted),
            ["From GOG never opened"]
        );
    }

    #[test]
    fn a_shelf_holds_twelve_games_at_most() {
        let library: Vec<LibraryRow> = (0..30).map(|i| row(&format!("Game {i:02}"))).collect();
        let found = shelves(&library, NOW);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].games.len(), PER_SHELF);
        assert_eq!(found[0].games, (0..PER_SHELF).collect::<Vec<_>>());
    }

    /// To propose something new while you have a game half done is what makes
    /// the pile grow, which is exactly what this screen tries to undo.
    #[test]
    fn the_game_that_you_were_playing_wins_against_anything_to_start() {
        let library = [
            row("Never started"),
            LibraryRow {
                status: Some(PlayStatus::Playing),
                ..played("Half done", 300, None)
            },
        ];
        let found = featured(&library, NOW).expect("a proposal");
        assert_eq!(library[found.game].title, "Half done");
        assert_eq!(found.reason, "You have it half done");
    }

    #[test]
    fn between_several_started_games_the_one_with_the_most_recent_game() {
        let playing = |title: &str, last: Option<i64>| LibraryRow {
            status: Some(PlayStatus::Playing),
            ..played(title, 0, last)
        };
        let library = [
            playing("Old", Some(NOW - 100 * DAY)),
            playing("Recent", Some(NOW - 2 * DAY)),
            playing("With no date", None),
        ];
        assert_eq!(featured_title(&library, NOW), Some("Recent"));
    }

    /// A proposal that changes each time that the screen is shown is a slot
    /// machine, not a proposal.
    #[test]
    fn with_nothing_started_the_selection_changes_with_the_day_and_not_in_the_day() {
        let library = [row("One"), row("Two"), row("Three")];

        let today = featured_title(&library, NOW);
        assert!(today.is_some());
        assert_eq!(featured_title(&library, NOW + 3600), today);

        let seen: HashSet<_> = (0..=3)
            .map(|days| featured_title(&library, NOW + days * DAY))
            .collect();
        assert_eq!(seen.len(), 3);
    }

    #[test]
    fn the_reason_says_which_rule_proposed_the_game() {
        assert_eq!(
            featured(&[row("New")], NOW).map(|found| found.reason),
            Some("You have never started it")
        );
        assert_eq!(
            featured(&[played("Started", 90, None)], NOW).map(|found| found.reason),
            Some("From the games that you have pending")
        );
    }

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
