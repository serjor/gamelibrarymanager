//! When the wishlist asks for the Luna catalogue, and the text about it.

use storage::repositories::LunaSettings;

use super::format::date_time;

/// How old the Luna catalogue can be before the wishlist asks for it again.
///
/// Luna rotates its catalogue each month, thus one day is far more often than
/// it changes. The point is the other direction: a user who opens the wishlist
/// every day never sees a catalogue older than a day, with no button to press.
pub const LUNA_STALE_SECONDS: i64 = 24 * 60 * 60;

/// Whether the wishlist must ask for the catalogue when it opens.
///
/// With Luna off there is nothing to ask. With no refresh yet, it asks: that
/// is a country kept by a refresh that failed after it, which the next attempt
/// can repair.
pub fn luna_is_stale(settings: Option<&LunaSettings>, now_seconds: i64) -> bool {
    match settings {
        None => false,
        Some(settings) => settings
            .refreshed_at
            .is_none_or(|refreshed_at| now_seconds - refreshed_at >= LUNA_STALE_SECONDS),
    }
}

/// The line that says which catalogue the marks come from.
///
/// Amazon selects the catalogue from the connection and not from the country
/// that the user selected. When the two differ, the line says so: otherwise a
/// user in Germany with a Spanish connection would read "DE" over a Spanish
/// catalogue.
pub fn luna_catalogue_label(settings: &LunaSettings) -> String {
    let Some(refreshed_at) = settings.refreshed_at else {
        return "Luna catalogue not read yet".to_owned();
    };
    let when = date_time(refreshed_at);
    let country = &settings.country;
    match &settings.territory {
        Some(territory) if territory != country => format!(
            "Luna catalogue of {territory}, read on {when} (Amazon gave the catalogue of \
             {territory}, not of {country}: it decides from your connection)"
        ),
        Some(territory) => format!("Luna catalogue of {territory}, read on {when}"),
        None => format!("Luna catalogue of {country}, read on {when}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> LunaSettings {
        LunaSettings {
            country: "ES".to_owned(),
            site: "luna.amazon.es".to_owned(),
            territory: Some("ES".to_owned()),
            refreshed_at: Some(1_000_000),
        }
    }

    #[test]
    fn never_asks_with_luna_off() {
        assert!(!luna_is_stale(None, 9_999_999));
    }

    #[test]
    fn asks_when_no_refresh_succeeded_yet() {
        let never = LunaSettings {
            refreshed_at: None,
            ..settings()
        };
        assert!(luna_is_stale(Some(&never), 1));
    }

    #[test]
    fn asks_again_after_one_day_and_not_before() {
        let read = settings();
        assert!(!luna_is_stale(
            Some(&read),
            1_000_000 + LUNA_STALE_SECONDS - 1
        ));
        assert!(luna_is_stale(Some(&read), 1_000_000 + LUNA_STALE_SECONDS));
    }

    #[test]
    fn names_the_territory_of_the_catalogue() {
        assert_eq!(
            luna_catalogue_label(&settings()),
            "Luna catalogue of ES, read on 1970-01-12 13:46"
        );
    }

    #[test]
    fn names_the_country_when_amazon_gave_no_territory() {
        let unknown = LunaSettings {
            territory: None,
            ..settings()
        };
        assert!(luna_catalogue_label(&unknown).starts_with("Luna catalogue of ES, read on "));
    }

    #[test]
    fn says_so_when_amazon_gave_a_different_country() {
        let other = LunaSettings {
            country: "DE".to_owned(),
            ..settings()
        };
        let label = luna_catalogue_label(&other);
        assert!(label.contains("catalogue of ES"));
        assert!(label.contains("not of DE"));
    }

    #[test]
    fn says_when_nothing_was_read_yet() {
        let never = LunaSettings {
            refreshed_at: None,
            ..settings()
        };
        assert_eq!(luna_catalogue_label(&never), "Luna catalogue not read yet");
    }
}
