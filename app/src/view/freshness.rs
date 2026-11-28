//! How old the data is, said in words: the line under the field of the home,
//! the block "Data of" of the rail, and the foot of each answer.
//!
//! An answer is only as good as the last read. A synchronisation that fails
//! every day for a week gives a week-old answer, and the date line is the
//! defence: it is always there, also when the data is fresh, and it changes
//! colour only when the data is old or a source failed.
//!
//! The ages are relative ("3 h ago", "yesterday") and never a clock time: the
//! dates show in UTC (a known loss of plan 0011), and "today 08:12" in UTC is
//! false for half of the world near midnight. A relative age is true
//! everywhere.

use domain::ConnectorState;
use storage::repositories::{LunaSettings, PriceRow, SteamFamilySettings};

use crate::commands::AccountView;
use crate::view::luna::{LUNA_STALE_SECONDS, luna_is_stale};

const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

/// The library is old after one day, and an automatic synchronisation is
/// attempted at most once a day in one run of the application.
pub const AUTO_SYNC_AFTER: i64 = DAY;
/// The prices are old after twelve hours, and attempted at most once in
/// twelve hours.
pub const AUTO_PRICES_AFTER: i64 = 12 * HOUR;
/// How often the window asks again whether something is old.
pub const CHECK_EVERY: std::time::Duration = std::time::Duration::from_secs(3600);

/// How long ago `at` was, in words, or "not read yet" with no date. `now` and
/// `at` are seconds from the epoch.
pub fn age_label(at: Option<i64>, now: i64) -> String {
    let Some(at) = at else {
        return t!("common-age-not-read");
    };
    let age = (now - at).max(0);
    if age < MINUTE {
        t!("common-age-just-now")
    } else if age < HOUR {
        t!("common-age-minutes", minutes = age / MINUTE)
    } else if age < DAY {
        t!("common-age-hours", hours = age / HOUR)
    } else if age < 2 * DAY {
        t!("common-age-yesterday")
    } else {
        t!("common-age-days", days = age / DAY)
    }
}

/// A length of time in words, for "not read for 26 days".
pub fn duration_label(seconds: i64) -> String {
    let seconds = seconds.max(0);
    if seconds < HOUR {
        t!(
            "common-duration-minutes",
            minutes = (seconds / MINUTE).max(1)
        )
    } else if seconds < DAY {
        t!("common-duration-hours", hours = seconds / HOUR)
    } else {
        // Whole days: "1 day" until the second day, then "26 days".
        t!("common-duration-days", days = seconds / DAY)
    }
}

/// The age of one source of the answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Age {
    /// Read at this time, in seconds from the epoch.
    At(i64),
    /// Switched on, and never read.
    NotRead,
    /// Switched off, or with nothing to read: no store, no ITAD key.
    Off,
}

impl Age {
    fn of(at: Option<i64>) -> Self {
        at.map_or(Age::NotRead, Age::At)
    }

    /// The age in words.
    pub fn label(self, now: i64) -> String {
        match self {
            Age::At(at) => age_label(Some(at), now),
            Age::NotRead => t!("common-age-not-read"),
            Age::Off => t!("common-age-off"),
        }
    }

    /// Older than `limit` seconds, or never read.
    fn older_than(self, limit: i64, now: i64) -> bool {
        match self {
            Age::At(at) => now - at > limit,
            Age::NotRead => true,
            Age::Off => false,
        }
    }
}

/// The four ages of the data, and the stores that the last read could not
/// read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateLine {
    /// The oldest read of an account of a switched-on store.
    pub library: Age,
    /// The newest price that was captured.
    pub prices: Age,
    pub family: Age,
    pub luna: Age,
    /// One line for each store whose connector failed: "GOG not read for 26
    /// days · the last read failed".
    pub failed: Vec<String>,
    /// An age is older than its rule, or a store failed: the line takes the
    /// colour of a warning.
    pub old: bool,
}

impl DateLine {
    /// "Library 3 h ago · Prices 3 h ago · Family yesterday · Luna 12 min ago",
    /// and then the stores that failed.
    pub fn label(&self, now: i64) -> String {
        let mut parts = vec![
            t!("common-date-library", age = self.library.label(now)),
            t!("common-date-prices", age = self.prices.label(now)),
            t!("common-date-family", age = self.family.label(now)),
            t!("common-date-luna", age = self.luna.label(now)),
        ];
        parts.extend(self.failed.iter().cloned());
        parts.join(" · ")
    }
}

/// The date line from what the window holds.
///
/// `prices` is `None` with no ITAD key. A store that is switched off does not
/// make the library old: it is not read anyway, and its copies still count.
/// A store whose connector has an error is named with the time since its last
/// read, because a "you do not have it" must never hide that a store was not
/// read.
pub fn date_line(
    accounts: &[AccountView],
    connectors: &[ConnectorState],
    prices: Option<&[PriceRow]>,
    family: Option<&SteamFamilySettings>,
    luna: Option<&LunaSettings>,
    now: i64,
) -> DateLine {
    let connector = |store: &str| connectors.iter().find(|c| c.store.as_str() == store);
    let switched_on = |account: &&AccountView| connector(account.store).is_none_or(|c| c.enabled);

    let library = accounts
        .iter()
        .filter(switched_on)
        .map(|account| Age::of(account.last_sync_at))
        .min_by_key(|age| match age {
            Age::NotRead => i64::MIN,
            Age::At(at) => *at,
            Age::Off => i64::MAX,
        })
        .unwrap_or(Age::Off);

    let failed: Vec<String> = accounts
        .iter()
        .filter(switched_on)
        .filter(|account| connector(account.store).is_some_and(|c| c.last_error.is_some()))
        .map(|account| {
            let name = store_label(account.store);
            match account.last_sync_at {
                Some(at) => t!(
                    "common-date-store-failed",
                    store = name,
                    duration = duration_label(now - at)
                ),
                None => t!("common-date-store-never-read", store = name),
            }
        })
        .collect();

    let prices = match prices {
        None => Age::Off,
        Some(prices) => Age::of(prices.iter().map(|p| p.captured_at).max()),
    };
    let family = family.map_or(Age::Off, |settings| Age::of(settings.refreshed_at));
    let luna = luna.map_or(Age::Off, |settings| Age::of(settings.refreshed_at));

    let old = library.older_than(AUTO_SYNC_AFTER, now)
        || prices.older_than(AUTO_PRICES_AFTER, now)
        || family.older_than(AUTO_SYNC_AFTER, now)
        || luna.older_than(LUNA_STALE_SECONDS, now)
        || !failed.is_empty();

    DateLine {
        library,
        prices,
        family,
        luna,
        failed,
        old,
    }
}

/// What [`due`] reads.
#[derive(Debug, Clone, Copy)]
pub struct DueInput<'a> {
    /// The switch "Synchronise and update the prices when they are old". It
    /// covers the synchronisation and the prices, and not Luna.
    pub auto_sync: bool,
    pub accounts: &'a [AccountView],
    pub connectors: &'a [ConnectorState],
    pub has_itad: bool,
    /// One wish or more that a price of a PC store says something about.
    pub has_price_targets: bool,
    /// The newest `captured_at` of the kept prices.
    pub newest_price: Option<i64>,
    /// `None` when Luna is switched off.
    pub luna: Option<&'a LunaSettings>,
    /// A long operation runs: nothing starts.
    pub busy: bool,
    /// When the last automatic attempt of each one started, in this run of
    /// the application. They are kept in memory, not in a file.
    pub last_sync_attempt: Option<i64>,
    pub last_prices_attempt: Option<i64>,
    pub last_luna_attempt: Option<i64>,
}

/// What is old enough to start by itself now. One operation at a time: the
/// window starts the first one that is due, in the order synchronisation (and
/// its matching), prices, Luna, and asks again when it ends.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Due {
    pub sync: bool,
    pub prices: bool,
    pub luna: bool,
}

/// What is due at `now`.
///
/// A synchronisation is due when an account of a switched-on store was never
/// read or was read more than [`AUTO_SYNC_AFTER`] ago. A switched-off store does
/// not make the library old: it is not read anyway. At most one automatic
/// attempt each [`AUTO_SYNC_AFTER`], counted from the start of the last
/// attempt, also when it failed: the date of an account moves only on success,
/// and a store that fails each day would start a synchronisation each hour.
///
/// The prices are due with an ITAD key and a wish to price, when the newest
/// price is older than [`AUTO_PRICES_AFTER`] or there is none; at most one
/// attempt each [`AUTO_PRICES_AFTER`], because a wishlist that ITAD does not
/// know has no price and would look old forever. They wait for a
/// synchronisation that is due.
///
/// Luna is due with the rule of plan 0008 ([`LUNA_STALE_SECONDS`]), at most one
/// attempt each day, after the others. The switch does not cover it.
pub fn due(input: &DueInput<'_>, now: i64) -> Due {
    if input.busy {
        return Due::default();
    }
    let free = |last: Option<i64>, every: i64| last.is_none_or(|at| now - at >= every);
    let switched_on = |account: &&AccountView| {
        input
            .connectors
            .iter()
            .find(|c| c.store.as_str() == account.store)
            .is_none_or(|c| c.enabled)
    };

    let library_old = input.accounts.iter().filter(switched_on).any(|account| {
        account
            .last_sync_at
            .is_none_or(|at| now - at > AUTO_SYNC_AFTER)
    });
    let sync = input.auto_sync && library_old && free(input.last_sync_attempt, AUTO_SYNC_AFTER);

    let prices_old = input
        .newest_price
        .is_none_or(|at| now - at > AUTO_PRICES_AFTER);
    let prices = !sync
        && input.auto_sync
        && input.has_itad
        && input.has_price_targets
        && prices_old
        && free(input.last_prices_attempt, AUTO_PRICES_AFTER);

    let luna = !sync
        && !prices
        && luna_is_stale(input.luna, now)
        && free(input.last_luna_attempt, LUNA_STALE_SECONDS);

    Due { sync, prices, luna }
}

/// Why a synchronisation started by itself, for the strip: "the library was
/// 26 hours old", or "a store was never read".
pub fn why_old(accounts: &[AccountView], connectors: &[ConnectorState], now: i64) -> String {
    match date_line(accounts, connectors, None, None, None, now).library {
        Age::At(at) => {
            let seconds = now - at;
            let hours = seconds.max(0) / HOUR;
            if hours < 48 {
                t!("common-why-old-hours", hours = hours)
            } else {
                t!("common-why-old-days", days = seconds / DAY)
            }
        }
        Age::NotRead => t!("common-why-old-never-read"),
        Age::Off => t!("common-why-old"),
    }
}

/// The name of a store as the line writes it.
fn store_label(store: &str) -> String {
    match store {
        "steam" => "Steam",
        "gog" => "GOG",
        "epic" => "Epic",
        other => other,
    }
    .to_owned()
}

#[cfg(test)]
mod tests {
    use domain::StoreId;

    use super::*;
    use crate::view::fixtures::{price, row};

    const NOW: i64 = 1_800_000_000;

    #[test]
    fn an_age_reads_in_spanish_in_the_order_of_spanish() {
        crate::i18n::set("es-ES");
        let ages = [
            age_label(Some(NOW - 3 * HOUR), NOW),
            age_label(Some(NOW - 9 * DAY), NOW),
            duration_label(DAY + HOUR),
            why_old(&[account("steam", Some(NOW - 26 * HOUR))], &[], NOW),
        ];
        crate::i18n::set("en");
        assert_eq!(
            ages,
            [
                "hace 3 h",
                "hace 9 días",
                "1 día",
                "la biblioteca llevaba 26 horas sin sincronizarse",
            ]
        );
    }

    fn account(store: &'static str, last_sync_at: Option<i64>) -> AccountView {
        AccountView {
            store,
            account_ref: format!("{store}-account"),
            display_name: None,
            last_sync_at,
        }
    }

    #[test]
    fn an_age_is_relative_and_has_no_clock() {
        assert_eq!(age_label(None, NOW), "not read yet");
        assert_eq!(age_label(Some(NOW - 20), NOW), "just now");
        assert_eq!(age_label(Some(NOW - 12 * MINUTE), NOW), "12 min ago");
        assert_eq!(age_label(Some(NOW - 3 * HOUR - 5), NOW), "3 h ago");
        assert_eq!(age_label(Some(NOW - 30 * HOUR), NOW), "yesterday");
        assert_eq!(age_label(Some(NOW - 9 * DAY), NOW), "9 days ago");
        // No age has a time of the clock in it.
        for at in [NOW - 1, NOW - HOUR, NOW - DAY, NOW - 40 * DAY] {
            assert!(!age_label(Some(at), NOW).contains(':'));
        }
    }

    #[test]
    fn the_library_is_as_old_as_its_oldest_switched_on_store() {
        let accounts = [
            account("steam", Some(NOW - HOUR)),
            account("gog", Some(NOW - 3 * HOUR)),
            account("epic", Some(NOW - 9 * DAY)),
        ];
        let epic_off = [ConnectorState {
            store: StoreId::Epic,
            enabled: false,
            last_error: None,
        }];

        let line = date_line(&accounts, &epic_off, None, None, None, NOW);
        // Epic is switched off: it is not read, and it does not make the
        // library old.
        assert_eq!(line.library, Age::At(NOW - 3 * HOUR));
        assert!(!line.old);
        assert_eq!(
            line.label(NOW),
            "Library 3 h ago · Prices off · Family off · Luna off"
        );

        let line = date_line(&accounts, &[], None, None, None, NOW);
        assert_eq!(line.library, Age::At(NOW - 9 * DAY));
        assert!(line.old);

        let never = [account("steam", Some(NOW)), account("gog", None)];
        assert_eq!(
            date_line(&never, &[], None, None, None, NOW).library,
            Age::NotRead
        );
        assert_eq!(date_line(&[], &[], None, None, None, NOW).library, Age::Off);
    }

    #[test]
    fn a_failed_store_is_named() {
        let accounts = [
            account("steam", Some(NOW - HOUR)),
            account("gog", Some(NOW - 26 * DAY)),
        ];
        let gog_failed = [ConnectorState {
            store: StoreId::Gog,
            enabled: true,
            last_error: Some("the session expired".to_owned()),
        }];

        let line = date_line(&accounts, &gog_failed, None, None, None, NOW);

        assert_eq!(
            line.failed,
            ["GOG not read for 26 days · the last read failed"]
        );
        assert!(line.old);
        assert!(
            line.label(NOW)
                .ends_with("GOG not read for 26 days · the last read failed")
        );
    }

    #[test]
    fn the_prices_family_and_luna_have_their_own_age() {
        let game = row("A game");
        let prices = [
            PriceRow {
                captured_at: NOW - 3 * HOUR,
                ..price(&game)
            },
            PriceRow {
                captured_at: NOW - 30 * HOUR,
                ..price(&game)
            },
        ];
        let family = SteamFamilySettings {
            family_groupid: Some("1".to_owned()),
            refreshed_at: Some(NOW - 30 * HOUR),
            last_error: None,
            games: 3,
        };
        let luna = LunaSettings {
            country: "ES".to_owned(),
            site: "luna.amazon.es".to_owned(),
            territory: None,
            refreshed_at: None,
        };

        let line = date_line(
            &[account("steam", Some(NOW - 20))],
            &[],
            Some(&prices),
            Some(&family),
            Some(&luna),
            NOW,
        );

        assert_eq!(line.prices, Age::At(NOW - 3 * HOUR));
        assert_eq!(
            line.label(NOW),
            "Library just now · Prices 3 h ago · Family yesterday · Luna not read yet"
        );
        // A family read yesterday and a Luna never read are old.
        assert!(line.old);
        assert_eq!(
            date_line(&[], &[], Some(&[]), None, None, NOW).prices,
            Age::NotRead
        );
    }

    fn input<'a>(accounts: &'a [AccountView], connectors: &'a [ConnectorState]) -> DueInput<'a> {
        DueInput {
            auto_sync: true,
            accounts,
            connectors,
            has_itad: true,
            has_price_targets: true,
            newest_price: Some(NOW - HOUR),
            luna: None,
            busy: false,
            last_sync_attempt: None,
            last_prices_attempt: None,
            last_luna_attempt: None,
        }
    }

    #[test]
    fn an_old_library_is_due_and_a_new_one_is_not() {
        let old = [account("steam", Some(NOW - 26 * HOUR))];
        assert!(due(&input(&old, &[]), NOW).sync);
        let new = [account("steam", Some(NOW - 2 * HOUR))];
        assert_eq!(due(&input(&new, &[]), NOW), Due::default());
        assert_eq!(why_old(&old, &[], NOW), "the library was 26 hours old");
        // No account: nothing to synchronise.
        assert!(!due(&input(&[], &[]), NOW).sync);
    }

    #[test]
    fn an_account_never_read_is_due() {
        let accounts = [account("steam", Some(NOW)), account("gog", None)];
        assert!(due(&input(&accounts, &[]), NOW).sync);
        assert_eq!(why_old(&accounts, &[], NOW), "a store was never read");
    }

    #[test]
    fn a_switched_off_store_does_not_make_the_library_old() {
        let accounts = [
            account("steam", Some(NOW - HOUR)),
            account("epic", Some(NOW - 9 * DAY)),
        ];
        let off = [ConnectorState {
            store: StoreId::Epic,
            enabled: false,
            last_error: None,
        }];
        assert!(!due(&input(&accounts, &off), NOW).sync);
    }

    #[test]
    fn a_failed_attempt_is_not_repeated_for_a_day() {
        // The store failed: its date did not move, and the attempt did.
        let accounts = [account("gog", Some(NOW - 3 * DAY))];
        let tried = DueInput {
            last_sync_attempt: Some(NOW - 5 * HOUR),
            ..input(&accounts, &[])
        };
        assert!(!due(&tried, NOW).sync);
        let a_day_later = DueInput {
            last_sync_attempt: Some(NOW - DAY),
            ..input(&accounts, &[])
        };
        assert!(due(&a_day_later, NOW).sync);
    }

    #[test]
    fn prices_wait_for_the_synchronisation_and_its_matching() {
        let old = [account("steam", Some(NOW - 2 * DAY))];
        let both_old = DueInput {
            newest_price: Some(NOW - DAY),
            ..input(&old, &[])
        };
        assert_eq!(
            due(&both_old, NOW),
            Due {
                sync: true,
                prices: false,
                luna: false
            }
        );
        // The matching runs as a long operation: the prices wait for it too.
        let matching = DueInput {
            busy: true,
            last_sync_attempt: Some(NOW),
            ..both_old
        };
        assert_eq!(due(&matching, NOW), Due::default());
        // When it ended, the prices come.
        let ended = DueInput {
            busy: false,
            ..matching
        };
        assert!(due(&ended, NOW).prices);
    }

    #[test]
    fn prices_with_no_key_or_no_wish_are_never_due() {
        let fresh = [account("steam", Some(NOW))];
        let base = DueInput {
            newest_price: None,
            ..input(&fresh, &[])
        };
        assert!(due(&base, NOW).prices);
        assert!(
            !due(
                &DueInput {
                    has_itad: false,
                    ..base
                },
                NOW
            )
            .prices
        );
        assert!(
            !due(
                &DueInput {
                    has_price_targets: false,
                    ..base
                },
                NOW
            )
            .prices
        );
    }

    #[test]
    fn prices_with_no_captured_at_are_due_once() {
        let fresh = [account("steam", Some(NOW))];
        let unknown = DueInput {
            newest_price: None,
            ..input(&fresh, &[])
        };
        assert!(due(&unknown, NOW).prices);
        // ITAD knew none of the wishes: there is still no price, and the next
        // attempt waits twelve hours.
        let tried = DueInput {
            last_prices_attempt: Some(NOW - HOUR),
            ..unknown
        };
        assert!(!due(&tried, NOW).prices);
        let later = DueInput {
            last_prices_attempt: Some(NOW - AUTO_PRICES_AFTER),
            ..unknown
        };
        assert!(due(&later, NOW).prices);
    }

    #[test]
    fn the_switch_stops_the_synchronisation_and_the_prices_and_not_luna() {
        let luna = LunaSettings {
            country: "ES".to_owned(),
            site: "luna.amazon.es".to_owned(),
            territory: None,
            refreshed_at: Some(NOW - 2 * DAY),
        };
        let old = [account("steam", Some(NOW - 2 * DAY))];
        let off = DueInput {
            auto_sync: false,
            newest_price: None,
            luna: Some(&luna),
            ..input(&old, &[])
        };
        assert_eq!(
            due(&off, NOW),
            Due {
                sync: false,
                prices: false,
                luna: true
            }
        );
        // Luna has its own attempt of a day.
        let tried = DueInput {
            last_luna_attempt: Some(NOW - HOUR),
            ..off
        };
        assert!(!due(&tried, NOW).luna);
    }

    #[test]
    fn nothing_is_due_while_an_operation_runs() {
        let luna = LunaSettings {
            country: "ES".to_owned(),
            site: "luna.amazon.es".to_owned(),
            territory: None,
            refreshed_at: None,
        };
        let old = [account("steam", None)];
        let busy = DueInput {
            busy: true,
            newest_price: None,
            luna: Some(&luna),
            ..input(&old, &[])
        };
        assert_eq!(due(&busy, NOW), Due::default());
    }
}
