//! The status labels, in one place.
//!
//! The game record wrote them alone, and now the table and the bulk bar write
//! them too. Three copies of the same list is the easiest way to let "Backlog"
//! have two names one day, one name for each place that you look at.

use domain::PlayStatus;

/// In the order in which you go through a game, which is the sort order by
/// status.
pub const STATUSES: [PlayStatus; 4] = [
    PlayStatus::Backlog,
    PlayStatus::Playing,
    PlayStatus::Finished,
    PlayStatus::Abandoned,
];

/// The name of a status, as the interface writes it.
pub fn status_label(status: PlayStatus) -> String {
    match status {
        PlayStatus::Backlog => t!("common-status-backlog"),
        PlayStatus::Playing => t!("common-status-playing"),
        PlayStatus::Finished => t!("common-status-finished"),
        PlayStatus::Abandoned => t!("common-status-abandoned"),
    }
}

/// The position of a status in [`STATUSES`]. The sort by status uses it.
pub const fn status_order(status: PlayStatus) -> usize {
    match status {
        PlayStatus::Backlog => 0,
        PlayStatus::Playing => 1,
        PlayStatus::Finished => 2,
        PlayStatus::Abandoned => 3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_order_of_a_status_is_its_position_in_the_list() {
        for (at, status) in STATUSES.into_iter().enumerate() {
            assert_eq!(status_order(status), at);
        }
    }

    #[test]
    fn each_status_has_a_label_of_its_own() {
        let labels: Vec<_> = STATUSES.into_iter().map(status_label).collect();
        assert_eq!(labels, ["Backlog", "Playing", "Finished", "Abandoned"]);
    }
}
