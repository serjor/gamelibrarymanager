//! The state that must stay visible while the utility dialog is closed.
//!
//! A long operation can change the collection for several minutes. A provider
//! can fail while the rest of the collection stays usable. Both states need a
//! visible place in the shell, not only a place inside Utilities.
//!
//! This module decides what the strip says. The screen draws the result and
//! decides nothing.

use domain::ConnectorState;

use crate::family::FamilyOutcome;
use crate::sync::{SyncProgress, SyncReport};

/// What the strip says about a pass that the user stopped, when the caller
/// gives no other text.
pub fn pass_stopped() -> String {
    t!("common-activity-pass-stopped")
}

/// What the strip knows.
#[derive(Debug, Clone, Copy, Default)]
pub struct ActivityInput<'a> {
    /// The key of the operation in progress, such as `sync` or `prices`: see
    /// [`operation_label`].
    pub operation: Option<&'a str>,
    pub progress: Option<&'a SyncProgress>,
    pub error: Option<&'a str>,
    pub report: Option<&'a SyncReport>,
    /// Why a pass that is not a synchronisation stopped.
    pub stopped_pass: Option<&'a str>,
    /// The connectors that are switched off or that failed.
    pub provider_problems: &'a [ConnectorState],
    pub exported_path: Option<&'a str>,
    /// The new copies of the report that still have no record: the matching
    /// after the synchronisation did not run to the end. Zero hides the
    /// notice.
    pub unmatched: u64,
    /// Why the operation in progress started by itself, such as "the library
    /// was 26 hours old". `None` for an operation that the user started.
    pub started_by_itself: Option<&'a str>,
}

/// The one state that gives the strip its colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActivityState {
    Progress,
    Error,
    Stopped,
    Warning,
    Success,
}

impl ActivityState {
    /// A stable name, for the identifier of an element of the interface.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Progress => "progress",
            Self::Error => "error",
            Self::Stopped => "stopped",
            Self::Warning => "warning",
            Self::Success => "success",
        }
    }
}

/// The line of the operation in progress.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationLine {
    pub label: String,
    /// `None` while the operation gives no total: the strip then says
    /// [`working`].
    pub progress: Option<ProgressLine>,
}

/// What the strip says while an operation gives no total.
pub fn working() -> String {
    t!("common-activity-working")
}

/// The progress of an operation that has a total.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgressLine {
    pub done: usize,
    pub total: usize,
    /// From 0 to 100, to the whole number below.
    pub percent: u8,
    /// The stage and the count, as `Reading library · 4 of 10 (40%)`.
    pub label: String,
}

/// The status of a synchronisation that ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportLine {
    pub warnings: bool,
    pub heading: String,
    pub summary: String,
    /// The notice about the copies with no record. The strip shows the
    /// "Match" button beside it.
    pub unmatched: Option<String>,
}

/// A connector that is switched off or that failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderProblem {
    /// The name of the store, as the caller writes it.
    pub store: String,
    pub text: String,
}

/// All that the strip shows. A field that is `None` or empty is a part that
/// the strip does not draw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Activity {
    pub state: ActivityState,
    /// An operation is in progress.
    pub busy: bool,
    /// The operation in progress can stop at a safe point.
    pub can_cancel: bool,
    /// The user can clear what the last operation left.
    pub can_dismiss: bool,
    pub operation: Option<OperationLine>,
    /// The text below "Pass stopped".
    pub pass_stopped: Option<String>,
    pub report: Option<ReportLine>,
    pub error: Option<String>,
    /// The accounts that failed, one line for each.
    pub failures: Vec<String>,
    /// The stores that were left out, one line for each.
    pub skipped: Vec<String>,
    /// Why the Steam family was not updated.
    pub family_skipped: Option<String>,
    pub provider_problems: Vec<ProviderProblem>,
    /// Where the export was written, as `Written to …`.
    pub exported: Option<String>,
    /// "Started by itself: the library was 26 hours old", while the operation
    /// that started by itself runs.
    pub started_by_itself: Option<String>,
}

/// What the strip shows, or `None` when it has nothing to show: an empty
/// strip is not drawn.
///
/// `store_name` gives the name of a store from its identifier.
pub fn activity(
    input: &ActivityInput<'_>,
    store_name: &dyn Fn(&str) -> String,
) -> Option<Activity> {
    let report = input.report;
    let failures = report.map_or(&[][..], |report| &report.failures);
    let skipped = report.map_or(&[][..], |report| &report.skipped);
    // A family that did not update is a warning and not a failure: the copies
    // of every store are written, and the marks of the last read stay.
    let family_skipped = match report.and_then(|report| report.family.as_ref()) {
        Some(FamilyOutcome::Skipped { reason }) => Some(reason),
        _ => None,
    };
    let has_warnings = !failures.is_empty()
        || !skipped.is_empty()
        || family_skipped.is_some()
        || !input.provider_problems.is_empty();
    let pass_stopped = input.stopped_pass.map(str::to_owned).or_else(|| {
        report
            .is_some_and(|report| report.cancelled)
            .then(pass_stopped)
    });
    let idle = input.operation.is_none();

    let has_activity = !idle
        || input.error.is_some()
        || report.is_some()
        || pass_stopped.is_some()
        || has_warnings
        || input.exported_path.is_some();
    if !has_activity {
        return None;
    }

    // What the last operation left can go; a provider problem stays until the
    // provider answers again, because to hide it would hide a library that
    // does not grow.
    let can_dismiss = idle
        && (input.error.is_some()
            || report.is_some()
            || pass_stopped.is_some()
            || input.exported_path.is_some());

    let state = if !idle {
        ActivityState::Progress
    } else if input.error.is_some() {
        ActivityState::Error
    } else if pass_stopped.is_some() {
        ActivityState::Stopped
    } else if has_warnings {
        ActivityState::Warning
    } else {
        ActivityState::Success
    };

    Some(Activity {
        state,
        busy: !idle,
        can_cancel: input.operation.is_some_and(can_cancel),
        can_dismiss,
        operation: input.operation.map(|operation| OperationLine {
            label: operation_label(operation),
            progress: input.progress.and_then(progress_line),
        }),
        pass_stopped: pass_stopped.filter(|_| idle),
        report: report
            .filter(|report| !report.cancelled && idle)
            .map(|report| ReportLine {
                warnings: has_warnings,
                heading: if has_warnings {
                    t!("common-activity-sync-warnings")
                } else {
                    t!("common-activity-sync-complete")
                },
                summary: report_summary(report),
                unmatched: (input.unmatched > 0).then(|| unmatched_notice(input.unmatched)),
            }),
        error: input.error.map(str::to_owned),
        failures: failures
            .iter()
            .map(|failure| {
                t!(
                    "common-activity-failure",
                    store = &failure.store,
                    reason = &failure.reason
                )
            })
            .collect(),
        skipped: skipped
            .iter()
            .map(|store| t!("common-activity-skipped", store = store_name(store)))
            .collect(),
        family_skipped: family_skipped
            .map(|reason| t!("common-activity-family-skipped", reason = reason)),
        provider_problems: input
            .provider_problems
            .iter()
            .map(|connector| provider_problem(connector, store_name))
            .collect(),
        exported: input
            .exported_path
            .map(|path| t!("common-activity-exported", path = path)),
        started_by_itself: input
            .started_by_itself
            .filter(|_| !idle)
            .map(|reason| t!("common-activity-started-by-itself", reason = reason)),
    })
}

/// The name of an operation while it runs. An operation that this list does
/// not know shows its key: a strip with no text would hide that the
/// application is busy.
pub fn operation_label(operation: &str) -> String {
    match operation {
        "sync" => t!("common-operation-sync"),
        "identity" => t!("common-operation-identity"),
        "prices" => t!("common-operation-prices"),
        "luna" => t!("common-operation-luna"),
        "steam-family" => t!("common-operation-steam-family"),
        "disconnect" => t!("common-operation-disconnect"),
        "connector" => t!("common-operation-connector"),
        "export-json" => t!("common-operation-export-json"),
        "export-csv" => t!("common-operation-export-csv"),
        other => other.to_owned(),
    }
}

/// Whether the user can stop this operation. Only the long passes look at the
/// cancel flag.
pub fn can_cancel(operation: &str) -> bool {
    matches!(operation, "sync" | "identity" | "prices")
}

/// The progress as the strip shows it, or `None` when the operation gives no
/// total yet.
pub fn progress_line(progress: &SyncProgress) -> Option<ProgressLine> {
    if progress.total == 0 {
        return None;
    }
    let percent = (progress.done as u128 * 100 / progress.total as u128).min(100) as u8;
    Some(ProgressLine {
        done: progress.done,
        total: progress.total,
        percent,
        label: t!(
            "common-activity-progress",
            stage = &progress.stage,
            done = progress.done,
            total = progress.total,
            percent = percent
        ),
    })
}

/// One sentence with what a synchronisation wrote.
///
/// One message holds all of the sentence, thus a translation can put the
/// parts in its own order: `removed` is zero when the pass removed nothing,
/// and `family` selects the part of the Steam family.
pub fn report_summary(report: &SyncReport) -> String {
    let (family, games) = family_summary(report.family.as_ref());
    t!(
        "common-activity-sync-summary",
        owned = report.owned,
        wishlist = report.wishlist,
        removed = report.removed,
        family = family,
        games = games
    )
}

/// The synchronisation writes copies, and the library shows records: a new
/// copy stays out of the library until the matching gives it one. The
/// matching runs after each synchronisation; when it does not run to the end,
/// this notice says why a wish that the store has is not on screen.
pub fn unmatched_notice(count: u64) -> String {
    t!("common-activity-unmatched", count = count)
}

/// What the stage of the family gives to the summary, when it ended: the key
/// that the message `common-activity-sync-summary` selects on, and the games
/// that the family can lend.
pub fn family_summary(family: Option<&FamilyOutcome>) -> (&'static str, usize) {
    match family {
        Some(FamilyOutcome::Updated { games }) => ("lends", *games),
        Some(FamilyOutcome::NotMember) => ("no-family", 0),
        Some(FamilyOutcome::Skipped { .. }) | None => ("none", 0),
    }
}

fn provider_problem(
    connector: &ConnectorState,
    store_name: &dyn Fn(&str) -> String,
) -> ProviderProblem {
    let text = if connector.enabled {
        let error = match connector.last_error.as_deref() {
            Some(error) => error.to_owned(),
            None => t!("common-activity-unknown-error"),
        };
        t!("common-activity-store-failed", error = error)
    } else {
        t!("common-activity-store-off")
    };
    ProviderProblem {
        store: store_name(connector.store.as_str()),
        text,
    }
}

#[cfg(test)]
mod tests {
    use domain::StoreId;

    use super::*;
    use crate::sync::SyncFailure;

    fn plain(store: &str) -> String {
        store.to_owned()
    }

    fn progress() -> SyncProgress {
        SyncProgress {
            store: "steam".to_owned(),
            stage: "Reading library".to_owned(),
            done: 4,
            total: 10,
        }
    }

    /// A report with one account that failed.
    fn report() -> SyncReport {
        SyncReport {
            owned: 4,
            failures: vec![SyncFailure {
                store: "epic".to_owned(),
                account: "account".to_owned(),
                reason: "expired credentials".to_owned(),
            }],
            ..SyncReport::default()
        }
    }

    fn clean_report() -> SyncReport {
        SyncReport {
            owned: 4,
            ..SyncReport::default()
        }
    }

    fn epic_failed() -> Vec<ConnectorState> {
        vec![ConnectorState {
            store: StoreId::Epic,
            enabled: true,
            last_error: Some("expired credentials".to_owned()),
        }]
    }

    #[test]
    fn keeps_progress_cancellation_errors_and_export_state_visible() {
        let (progress, report, problems) = (progress(), report(), epic_failed());
        let shown = activity(
            &ActivityInput {
                operation: Some("sync"),
                progress: Some(&progress),
                error: Some("The application could not complete the pass."),
                report: Some(&report),
                provider_problems: &problems,
                exported_path: Some("/tmp/game-library.json"),
                ..ActivityInput::default()
            },
            &|store| store.to_uppercase(),
        )
        .expect("there is activity");

        assert_eq!(shown.state, ActivityState::Progress);
        assert!(shown.busy);
        let operation = shown.operation.expect("an operation is in progress");
        assert_eq!(operation.label, "Synchronising");
        let line = operation.progress.expect("the operation gives a total");
        assert_eq!(line.label, "Reading library · 4 of 10 (40%)");
        assert_eq!((line.done, line.total, line.percent), (4, 10, 40));
        assert!(shown.can_cancel);
        assert!(
            shown
                .error
                .expect("an error")
                .contains("could not complete")
        );
        assert_eq!(shown.failures, ["epic: expired credentials"]);
        assert_eq!(
            shown.provider_problems,
            [ProviderProblem {
                store: "EPIC".to_owned(),
                text: "could not synchronise: expired credentials".to_owned(),
            }]
        );
        assert_eq!(
            shown.exported.as_deref(),
            Some("Written to /tmp/game-library.json")
        );
        // The report waits for the operation to end.
        assert_eq!(shown.report, None);
    }

    #[test]
    fn shows_a_successful_report_as_a_structured_status() {
        let report = SyncReport {
            owned: 4,
            wishlist: 2,
            removed: 1,
            ..SyncReport::default()
        };
        let shown = activity(
            &ActivityInput {
                report: Some(&report),
                ..ActivityInput::default()
            },
            &plain,
        )
        .expect("there is activity");

        assert_eq!(shown.state, ActivityState::Success);
        let line = shown.report.expect("a report");
        assert_eq!(line.heading, "Synchronisation complete");
        assert!(!line.warnings);
        assert_eq!(
            line.summary,
            "Synchronised 4 owned copies and 2 wished-for copies; removed 1 copies."
        );
    }

    #[test]
    fn says_how_many_new_copies_wait_for_the_matching() {
        let report = SyncReport {
            owned: 4,
            wishlist: 2,
            unmatched: 2,
            ..SyncReport::default()
        };
        let shown = activity(
            &ActivityInput {
                report: Some(&report),
                unmatched: 2,
                ..ActivityInput::default()
            },
            &plain,
        )
        .expect("there is activity");

        let notice = shown.report.and_then(|line| line.unmatched);
        assert!(
            notice
                .expect("a notice")
                .contains("2 new copies have no record yet")
        );
    }

    #[test]
    fn says_nothing_about_the_matching_when_every_new_copy_has_a_record() {
        let report = clean_report();
        let shown = activity(
            &ActivityInput {
                report: Some(&report),
                ..ActivityInput::default()
            },
            &plain,
        )
        .expect("there is activity");

        assert_eq!(shown.report.expect("a report").unmatched, None);
    }

    #[test]
    fn labels_warning_reports_with_text() {
        let report = report();
        let shown = activity(
            &ActivityInput {
                report: Some(&report),
                ..ActivityInput::default()
            },
            &plain,
        )
        .expect("there is activity");

        assert_eq!(shown.state, ActivityState::Warning);
        let line = shown.report.expect("a report");
        assert_eq!(line.heading, "Synchronisation completed with warnings");
        assert!(line.warnings);
        assert_eq!(shown.failures.len(), 1);
    }

    #[test]
    fn keeps_a_stopped_pass_visible_without_treating_it_as_an_error() {
        let report = SyncReport {
            owned: 2,
            cancelled: true,
            ..SyncReport::default()
        };
        let shown = activity(
            &ActivityInput {
                report: Some(&report),
                stopped_pass: Some("The work made so far is kept."),
                ..ActivityInput::default()
            },
            &plain,
        )
        .expect("there is activity");

        assert_eq!(shown.state, ActivityState::Stopped);
        assert_eq!(
            shown.pass_stopped.as_deref(),
            Some("The work made so far is kept.")
        );
        // Nothing that the strip shows as an alert.
        assert_eq!(shown.error, None);
        assert!(shown.failures.is_empty());
        assert!(shown.provider_problems.is_empty());
        // And a pass that stopped did not complete: there is no report line.
        assert_eq!(shown.report, None);
    }

    #[test]
    fn a_cancelled_synchronisation_says_that_the_work_is_kept() {
        let report = SyncReport {
            cancelled: true,
            ..SyncReport::default()
        };
        let shown = activity(
            &ActivityInput {
                report: Some(&report),
                ..ActivityInput::default()
            },
            &plain,
        )
        .expect("there is activity");

        assert_eq!(shown.pass_stopped, Some(pass_stopped()));
    }

    #[test]
    fn lets_the_user_dismiss_a_finished_report() {
        let report = clean_report();
        let shown = activity(
            &ActivityInput {
                report: Some(&report),
                ..ActivityInput::default()
            },
            &plain,
        )
        .expect("there is activity");

        assert!(shown.can_dismiss);
        assert!(!shown.can_cancel);
    }

    #[test]
    fn offers_no_dismiss_while_an_operation_runs_or_for_a_provider_problem_only() {
        let report = report();
        let running = activity(
            &ActivityInput {
                operation: Some("sync"),
                report: Some(&report),
                ..ActivityInput::default()
            },
            &plain,
        )
        .expect("there is activity");
        assert!(!running.can_dismiss);
        assert_eq!(
            running.operation.expect("an operation").progress,
            None,
            "with no total the strip says that it works"
        );

        let problems = epic_failed();
        let problem_only = activity(
            &ActivityInput {
                provider_problems: &problems,
                ..ActivityInput::default()
            },
            &plain,
        )
        .expect("there is activity");
        assert!(!problem_only.can_dismiss);
        assert_eq!(problem_only.state, ActivityState::Warning);
    }

    #[test]
    fn does_not_show_an_empty_activity_strip() {
        assert_eq!(activity(&ActivityInput::default(), &plain), None);
    }

    #[test]
    fn only_the_long_passes_can_stop() {
        for operation in ["sync", "identity", "prices"] {
            assert!(can_cancel(operation), "{operation}");
        }
        for operation in [
            "luna",
            "steam-family",
            "disconnect",
            "connector",
            "export-json",
        ] {
            assert!(!can_cancel(operation), "{operation}");
        }
    }

    #[test]
    fn names_each_operation_and_shows_the_key_of_one_that_it_does_not_know() {
        assert_eq!(operation_label("identity"), "Matching");
        assert_eq!(operation_label("export-csv"), "Exporting CSV");
        assert_eq!(operation_label("something-new"), "something-new");
    }

    #[test]
    fn the_notice_about_one_copy_is_in_the_singular() {
        assert!(unmatched_notice(1).starts_with("1 new copy has no record yet"));
    }

    #[test]
    fn the_summary_is_one_sentence_in_spanish_too() {
        crate::i18n::set("es-ES");
        let summary = report_summary(&SyncReport {
            owned: 4,
            wishlist: 2,
            removed: 1,
            family: Some(FamilyOutcome::Updated { games: 1 }),
            ..SyncReport::default()
        });
        let plain = report_summary(&SyncReport::default());
        crate::i18n::set("en");
        assert_eq!(
            summary,
            "Sincronizado: 4 en propiedad y 2 en la lista de deseos; eliminada 1 copia; tu \
             familia de Steam puede prestar 1 juego."
        );
        assert_eq!(
            plain,
            "Sincronizado: 0 en propiedad y 0 en la lista de deseos."
        );
    }

    #[test]
    fn the_summary_says_what_the_stage_of_the_family_gave() {
        let with = |family: Option<FamilyOutcome>| {
            report_summary(&SyncReport {
                owned: 1,
                family,
                ..SyncReport::default()
            })
        };
        assert_eq!(
            with(Some(FamilyOutcome::Updated { games: 42 })),
            "Synchronised 1 owned copies and 0 wished-for copies; your Steam family can lend 42 \
             games."
        );
        assert!(
            with(Some(FamilyOutcome::NotMember))
                .ends_with("; Steam says that you are in no family.")
        );
        assert!(with(None).ends_with("wished-for copies."));
    }

    #[test]
    fn a_family_that_did_not_update_is_a_warning_with_its_reason() {
        let report = SyncReport {
            family: Some(FamilyOutcome::Skipped {
                reason: "the Steam sign in was closed".to_owned(),
            }),
            ..SyncReport::default()
        };
        let shown = activity(
            &ActivityInput {
                report: Some(&report),
                ..ActivityInput::default()
            },
            &plain,
        )
        .expect("there is activity");

        assert_eq!(shown.state, ActivityState::Warning);
        assert_eq!(
            shown.family_skipped.as_deref(),
            Some(
                "Steam Family was not updated: the Steam sign in was closed. Its marks are the \
                 marks of the last read."
            )
        );
    }

    #[test]
    fn says_which_stores_were_skipped_and_which_connector_is_off() {
        let report = SyncReport {
            skipped: vec!["epic".to_owned()],
            ..SyncReport::default()
        };
        let problems = [ConnectorState {
            store: StoreId::Epic,
            enabled: false,
            last_error: None,
        }];
        let shown = activity(
            &ActivityInput {
                report: Some(&report),
                provider_problems: &problems,
                ..ActivityInput::default()
            },
            &|_| "Epic Games".to_owned(),
        )
        .expect("there is activity");

        assert_eq!(
            shown.skipped,
            ["Epic Games was skipped because its connector is switched off."]
        );
        assert_eq!(shown.provider_problems[0].store, "Epic Games");
        assert!(
            shown.provider_problems[0]
                .text
                .starts_with("is switched off")
        );
    }

    #[test]
    fn a_synchronisation_that_started_by_itself_says_why() {
        let shown = activity(
            &ActivityInput {
                operation: Some("sync"),
                started_by_itself: Some("the library was 26 hours old"),
                ..ActivityInput::default()
            },
            &|store| store.to_owned(),
        )
        .expect("there is activity");
        assert_eq!(
            shown.started_by_itself.as_deref(),
            Some("Started by itself: the library was 26 hours old")
        );
        assert!(shown.can_cancel, "the cancel of the strip of today");

        // When it ends, the line goes with it.
        let ended = activity(
            &ActivityInput {
                error: Some("the store did not answer"),
                started_by_itself: Some("the library was 26 hours old"),
                ..ActivityInput::default()
            },
            &|store| store.to_owned(),
        )
        .expect("there is activity");
        assert_eq!(ended.started_by_itself, None);

        // An operation that the user started says nothing of the kind.
        let pressed = activity(
            &ActivityInput {
                operation: Some("sync"),
                ..ActivityInput::default()
            },
            &|store| store.to_owned(),
        )
        .expect("there is activity");
        assert_eq!(pressed.started_by_itself, None);
    }
}
