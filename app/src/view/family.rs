//! The text about the Steam family.

use storage::repositories::SteamFamilySettings;

use super::format::date_time;

/// The line that says what the family marks come from.
///
/// The family is read in the synchronisation, thus the date is the date of
/// the last synchronisation that read it, and an error says why a later one
/// did not: the marks are the marks of that date, and the user must know it.
pub fn family_label(settings: &SteamFamilySettings) -> String {
    let Some(refreshed_at) = settings.refreshed_at else {
        return "Steam Family not read yet".to_owned();
    };
    let when = date_time(refreshed_at);
    let read = if settings.family_groupid.is_none() {
        format!("Steam says that you are in no family (read on {when})")
    } else {
        let games = if settings.games == 1 { "game" } else { "games" };
        format!(
            "{} {games} that your family can lend, read on {when}",
            settings.games
        )
    };
    match &settings.last_error {
        None => read,
        Some(error) => format!("{read}. The last synchronisation did not read it: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> SteamFamilySettings {
        SteamFamilySettings {
            family_groupid: Some("1234567890123456789".to_owned()),
            refreshed_at: Some(1_000_000),
            last_error: None,
            games: 42,
        }
    }

    #[test]
    fn says_how_many_games_the_family_can_lend_and_when() {
        assert_eq!(
            family_label(&settings()),
            "42 games that your family can lend, read on 1970-01-12 13:46"
        );
        let one = SteamFamilySettings {
            games: 1,
            ..settings()
        };
        assert!(family_label(&one).starts_with("1 game that "));
    }

    #[test]
    fn says_when_steam_knows_no_family_and_that_is_not_an_error() {
        let none = SteamFamilySettings {
            family_groupid: None,
            games: 0,
            ..settings()
        };
        assert!(family_label(&none).starts_with("Steam says that you are in no family"));
    }

    #[test]
    fn keeps_the_date_of_the_marks_and_says_why_the_last_read_failed() {
        let failed = SteamFamilySettings {
            last_error: Some("the Steam sign in was closed".to_owned()),
            ..settings()
        };
        let label = family_label(&failed);
        assert!(label.contains("read on "));
        assert!(
            label.ends_with(
                "The last synchronisation did not read it: the Steam sign in was closed"
            )
        );
    }

    #[test]
    fn before_the_first_read_it_says_so() {
        let never = SteamFamilySettings {
            refreshed_at: None,
            ..settings()
        };
        assert_eq!(family_label(&never), "Steam Family not read yet");
    }
}
