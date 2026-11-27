//! How long a game takes, as text.

use domain::TimeToBeat;

use super::format::grouped;

/// The names of the three durations, in the order in which a player reads
/// them, with the names that HowLongToBeat made common. IGDB calls them
/// `hastily`, `normally` and `completely`, which says less to a person who
/// wants to know whether a game fits in a weekend.
pub const DURATION_LABELS: [&str; 3] = ["Main story", "Main + extras", "Completionist"];

/// The three durations of a game with their names, in the order of
/// [`DURATION_LABELS`]. A duration is in seconds, and `None` when no player
/// reported it.
pub fn durations(time: &TimeToBeat) -> [(&'static str, Option<i64>); 3] {
    let [hastily, normally, completely] = DURATION_LABELS;
    [
        (hastily, time.hastily),
        (normally, time.normally),
        (completely, time.completely),
    ]
}

/// Seconds to text, to the nearest half hour.
///
/// A player estimate has no minutes of precision: "31 h 47 min" says more
/// than the data knows. Under one hour the minutes stay, because "0 h" is
/// false.
pub fn format_duration(seconds: Option<i64>) -> String {
    let Some(seconds) = seconds.filter(|&seconds| seconds > 0) else {
        return "—".to_owned();
    };
    // To the nearest unit, and the half goes up.
    let minutes = seconds.saturating_add(30) / 60;
    if minutes < 60 {
        return format!("{} min", minutes.max(1));
    }
    let halves = (minutes + 15) / 30;
    let whole = halves / 2;
    if halves % 2 == 0 {
        format!("{whole} h")
    } else {
        format!("{whole}½ h")
    }
}

/// "1 player" and not "1 players": the count can be small, and then it
/// matters.
pub fn submissions_label(time: &TimeToBeat) -> String {
    if time.submissions <= 0 {
        return "Estimate from IGDB".to_owned();
    }
    let players = if time.submissions == 1 {
        "player"
    } else {
        "players"
    };
    format!(
        "Estimate from IGDB · {} {players}",
        grouped(time.submissions)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_to_the_nearest_half_hour() {
        assert_eq!(format_duration(Some(79_200)), "22 h");
        assert_eq!(format_duration(Some(22 * 3600 + 20 * 60)), "22½ h");
        assert_eq!(format_duration(Some(22 * 3600 + 50 * 60)), "23 h");
    }

    #[test]
    fn keeps_the_minutes_under_one_hour_and_never_says_zero() {
        assert_eq!(format_duration(Some(45 * 60)), "45 min");
        assert_eq!(format_duration(Some(10)), "1 min");
    }

    #[test]
    fn shows_a_dash_when_the_duration_is_unknown() {
        assert_eq!(format_duration(None), "—");
        assert_eq!(format_duration(Some(0)), "—");
    }

    #[test]
    fn says_how_many_players_the_estimate_comes_from() {
        let time = |submissions: i64| TimeToBeat {
            hastily: Some(1),
            normally: None,
            completely: None,
            submissions,
        };
        assert_eq!(submissions_label(&time(1)), "Estimate from IGDB · 1 player");
        assert_eq!(
            submissions_label(&time(1412)),
            "Estimate from IGDB · 1,412 players"
        );
        assert_eq!(submissions_label(&time(0)), "Estimate from IGDB");
    }

    #[test]
    fn gives_the_three_durations_in_the_order_in_which_a_player_reads_them() {
        let time = TimeToBeat {
            hastily: Some(3600),
            normally: None,
            completely: Some(7200),
            submissions: 3,
        };
        assert_eq!(
            durations(&time),
            [
                ("Main story", Some(3600)),
                ("Main + extras", None),
                ("Completionist", Some(7200)),
            ]
        );
    }
}
