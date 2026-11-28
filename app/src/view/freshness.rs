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
use crate::view::luna::LUNA_STALE_SECONDS;

const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

/// The library is old after one day.
pub const AUTO_SYNC_AFTER: i64 = DAY;
/// The prices are old after twelve hours.
pub const AUTO_PRICES_AFTER: i64 = 12 * HOUR;

/// How long ago `at` was, in words, or "not read yet" with no date. `now` and
/// `at` are seconds from the epoch.
pub fn age_label(at: Option<i64>, now: i64) -> String {
    let Some(at) = at else {
        return "not read yet".to_owned();
    };
    let age = (now - at).max(0);
    if age < MINUTE {
        "just now".to_owned()
    } else if age < HOUR {
        format!("{} min ago", age / MINUTE)
    } else if age < DAY {
        format!("{} h ago", age / HOUR)
    } else if age < 2 * DAY {
        "yesterday".to_owned()
    } else {
        format!("{} days ago", age / DAY)
    }
}

/// A length of time in words, for "not read for 26 days".
pub fn duration_label(seconds: i64) -> String {
    let seconds = seconds.max(0);
    if seconds < HOUR {
        format!("{} min", (seconds / MINUTE).max(1))
    } else if seconds < DAY {
        format!("{} h", seconds / HOUR)
    } else if seconds < 2 * DAY {
        "1 day".to_owned()
    } else {
        format!("{} days", seconds / DAY)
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
            Age::NotRead => "not read yet".to_owned(),
            Age::Off => "off".to_owned(),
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
            format!("Library {}", self.library.label(now)),
            format!("Prices {}", self.prices.label(now)),
            format!("Family {}", self.family.label(now)),
            format!("Luna {}", self.luna.label(now)),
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
                Some(at) => format!(
                    "{name} not read for {} · the last read failed",
                    duration_label(now - at)
                ),
                None => format!("{name} never read · the last read failed"),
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
}
