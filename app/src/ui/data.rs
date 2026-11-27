//! What the application knows at this moment, and the operations that change
//! it.
//!
//! There is one of these, and every screen reads it. A screen keeps only what
//! is its own — a filter, a selection, an open form — and asks this entity for
//! everything that changes the library: thus a synchronisation that one screen
//! starts shows in the strip that a different screen draws.

use std::path::PathBuf;
use std::sync::Arc;

use domain::{ConnectorState, StoreId};
use gpui::{Context, Entity};
use storage::repositories::{
    ConnectorStateRepository, LibraryRepository, LibraryRow, PriceRepository, PriceRow,
};

use crate::commands::export::ExportFormat;
use crate::commands::luna::LunaView;
use crate::commands::{self, AccountView, AppInfo, LibrarySummary, ReviewItem};
use crate::error::AppError;
use crate::identity::IdentityReport;
use crate::login::{self, SteamFamilyView};
use crate::state::AppState;
use crate::sync::{SyncProgress, SyncReport};
use crate::ui::backend::{self, ProgressSender};
use crate::view::luna::luna_is_stale;

/// The long work that the application can do. Only one runs at a time, and the
/// strip says which.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Sync,
    Identity,
    Prices,
    Luna,
    SteamFamily,
    Disconnect,
    Connector,
    ExportJson,
    ExportCsv,
}

impl Operation {
    /// The key that `crate::view::activity` knows the operation by.
    pub const fn key(self) -> &'static str {
        match self {
            Operation::Sync => "sync",
            Operation::Identity => "identity",
            Operation::Prices => "prices",
            Operation::Luna => "luna",
            Operation::SteamFamily => "steam-family",
            Operation::Disconnect => "disconnect",
            Operation::Connector => "connector",
            Operation::ExportJson => "export-json",
            Operation::ExportCsv => "export-csv",
        }
    }
}

/// The name of a store as the interface shows it. A store that this list does
/// not know shows its identifier.
pub fn store_name(store: &str) -> String {
    match store {
        "steam" => "Steam",
        "gog" => "GOG",
        "epic" => "Epic",
        other => other,
    }
    .to_owned()
}

/// Everything that one read of the database gives.
struct Loaded {
    info: AppInfo,
    rest: Option<Unlocked>,
}

/// What can be read only with the store of secrets open.
struct Unlocked {
    accounts: Vec<AccountView>,
    connectors: Vec<ConnectorState>,
    has_igdb: bool,
    has_itad: bool,
    summary: LibrarySummary,
    queue: Vec<ReviewItem>,
    rows: Vec<LibraryRow>,
    prices: Vec<PriceRow>,
    luna: LunaView,
    steam_family: SteamFamilyView,
}

async fn read_all(state: Arc<AppState>) -> Result<Loaded, AppError> {
    let info = commands::app_info(&state).await?;
    if !info.unlocked {
        return Ok(Loaded { info, rest: None });
    }
    let rest = Unlocked {
        accounts: commands::list_accounts(&state).await?,
        connectors: ConnectorStateRepository(&state.db).all().await?,
        has_igdb: commands::has_igdb_credentials(&state).await?,
        has_itad: commands::has_itad_credentials(&state).await?,
        summary: commands::summary(&state.db).await?,
        queue: commands::review_queue(&state).await?,
        rows: LibraryRepository(&state.db).all().await?,
        prices: PriceRepository(&state.db).all().await?,
        luna: commands::luna::luna_settings(&state).await?,
        steam_family: login::steam_family_settings(&state).await?,
    };
    Ok(Loaded {
        info,
        rest: Some(rest),
    })
}

#[derive(Default)]
pub struct Data {
    /// `None` until the first read ends.
    pub info: Option<AppInfo>,
    pub accounts: Vec<AccountView>,
    pub connectors: Vec<ConnectorState>,
    pub has_igdb: bool,
    pub has_itad: bool,
    pub summary: Option<LibrarySummary>,
    pub queue: Vec<ReviewItem>,
    pub rows: Vec<LibraryRow>,
    pub prices: Vec<PriceRow>,
    /// `None` until it loads. Its `settings` are `None` when Luna is off.
    pub luna: Option<LunaView>,
    /// `None` until it loads. Its `settings` are `None` when the family is off.
    pub steam_family: Option<SteamFamilyView>,
    /// Why the automatic read of Luna failed. It is a hint on the wishlist and
    /// not an error: the marks of the last catalogue stay.
    pub luna_notice: Option<String>,
    pub progress: Option<SyncProgress>,
    pub report: Option<SyncReport>,
    pub error: Option<String>,
    pub busy: Option<Operation>,
    pub stopped_pass: Option<String>,
    pub exported_path: Option<String>,
    /// The matching that runs after a synchronisation finished its work. Until
    /// it does, the new copies of the report have no record and the strip says
    /// so.
    pub matched_after_sync: bool,
    /// It grows each time `rows`, `prices` or `queue` change. A screen that
    /// keeps a list made from them compares this number and makes the list
    /// again only when it moved.
    pub revision: u64,
    /// One automatic read of Luna for each start of the application. A Luna
    /// that fails must not be asked again at each visit to the wishlist; the
    /// button in Utilities is always there.
    luna_asked: bool,
}

impl Data {
    /// Reads everything again. The synchronisation, the matching and the
    /// prices change the queue and the summary, thus they end with this; a
    /// save of one record does not, it uses [`Data::patch_rows`].
    pub fn load(&mut self, cx: &mut Context<Self>) {
        backend::run(cx, read_all, |this, loaded, cx| {
            match loaded {
                Ok(loaded) => this.apply(loaded),
                Err(error) => this.error = Some(error.to_string()),
            }
            cx.notify();
        });
    }

    fn apply(&mut self, loaded: Loaded) {
        self.info = Some(loaded.info);
        let Some(rest) = loaded.rest else { return };
        self.accounts = rest.accounts;
        self.connectors = rest.connectors;
        self.has_igdb = rest.has_igdb;
        self.has_itad = rest.has_itad;
        self.summary = Some(rest.summary);
        self.queue = rest.queue;
        self.rows = rest.rows;
        self.prices = rest.prices;
        self.luna = Some(rest.luna);
        self.steam_family = Some(rest.steam_family);
        self.revision += 1;
    }

    /// The rows that a save gave back replace those same games, and nothing
    /// else is asked for.
    ///
    /// A save changes one record. To answer it with [`Data::load`] would read
    /// all of the library, all of the review queue and all of the prices, and
    /// the list would jump back to the top.
    pub fn patch_rows(&mut self, saved: Vec<LibraryRow>, cx: &mut Context<Self>) {
        if saved.is_empty() {
            return;
        }
        for row in saved {
            match self.rows.iter_mut().find(|old| old.game_id == row.game_id) {
                Some(old) => *old = row,
                None => self.rows.push(row),
            }
        }
        self.revision += 1;
        cx.notify();
    }

    /// The row of a game, if the library shows it.
    pub fn row(&self, game_id: domain::GameId) -> Option<&LibraryRow> {
        self.rows.iter().find(|row| row.game_id == game_id)
    }

    /// The connectors that have something to say: switched off, or failed the
    /// last time they ran.
    pub fn provider_problems(&self) -> Vec<ConnectorState> {
        self.connectors
            .iter()
            .filter(|connector| !connector.enabled || connector.last_error.is_some())
            .cloned()
            .collect()
    }

    /// Records and not copies: the summary counts what the stores say — the
    /// same wished-for game in two stores counts two times — and the tab must
    /// say the same as the screen that it opens.
    pub fn wished_records(&self) -> usize {
        self.rows
            .iter()
            .filter(|row| !row.wishlist_stores.is_empty() || !row.manual_wishes.is_empty())
            .count()
    }

    fn begin(&mut self, operation: Operation, keep_report: bool, cx: &mut Context<Self>) {
        self.busy = Some(operation);
        self.error = None;
        self.stopped_pass = None;
        if !keep_report {
            self.report = None;
            self.matched_after_sync = false;
        }
        cx.notify();
    }

    /// Ends an operation: the strip is free again, and the library is read
    /// again if the operation did its work.
    fn end<T>(&mut self, result: Result<T, AppError>, cx: &mut Context<Self>) -> Option<T> {
        self.busy = None;
        self.progress = None;
        match result {
            Ok(value) => {
                self.load(cx);
                cx.notify();
                Some(value)
            }
            Err(error) => {
                self.error = Some(error.to_string());
                cx.notify();
                None
            }
        }
    }

    fn step(&mut self, progress: SyncProgress, cx: &mut Context<Self>) {
        // A step that comes after the end of its operation is late, not news.
        if self.busy.is_some() {
            self.progress = Some(progress);
            cx.notify();
        }
    }

    /// Reads the stores, and then matches the new copies.
    ///
    /// The library shows records, and a synchronisation writes copies: with no
    /// matching after it, a new wish is in the database and not on screen. The
    /// matching runs as a second operation and not inside the synchronisation,
    /// because IGDB is a third party and cannot stop a synchronisation (plan
    /// 0010). The copies are already written when it starts, and a matching
    /// that stops says so as any other matching.
    pub fn synchronise(&mut self, cx: &mut Context<Self>) {
        if self.busy.is_some() {
            return;
        }
        self.begin(Operation::Sync, false, cx);
        backend::run_with_progress(
            cx,
            |state, sender: ProgressSender| async move {
                commands::sync_now(&state, &move |step| sender.send(step)).await
            },
            Self::step,
            |this, result, cx| {
                let Some(report) = this.end(result, cx) else {
                    return;
                };
                let cancelled = report.cancelled;
                if cancelled {
                    this.stopped_pass = Some(
                        "The synchronisation stopped. Work made to that point is kept; click \
                         \"Synchronise\" again to continue."
                            .to_owned(),
                    );
                }
                this.report = Some(report);
                if !cancelled {
                    this.run_matching(true, true, cx);
                }
            },
        );
    }

    /// Runs the matching alone.
    pub fn match_identities(&mut self, cx: &mut Context<Self>) {
        self.run_matching(false, false, cx);
    }

    /// Runs the matching for the copies that a synchronisation left with no
    /// record. The report of the synchronisation stays on screen.
    pub fn match_after_report(&mut self, cx: &mut Context<Self>) {
        self.run_matching(true, false, cx);
    }

    fn run_matching(&mut self, keep_report: bool, after_sync: bool, cx: &mut Context<Self>) {
        if self.busy.is_some() {
            return;
        }
        self.begin(Operation::Identity, keep_report, cx);
        backend::run_with_progress(
            cx,
            |state, sender: ProgressSender| async move {
                commands::resolve_identities(&state, &move |step| sender.send(step)).await
            },
            Self::step,
            move |this, result: Result<IdentityReport, AppError>, cx| {
                let Some(report) = this.end(result, cx) else {
                    return;
                };
                // A pass that stopped in the middle does not give an error: it
                // keeps its work and gives back the reason. If the interface
                // did not say that here, the user would see incomplete work
                // with no word about why, which is worse than an error.
                if let Some(stopped) = &report.stopped {
                    this.stopped_pass = Some(format!(
                        "The matching stopped: {stopped}. Work made to that point is kept; click \
                         \"Match\" again to continue from there."
                    ));
                }
                if after_sync && report.stopped.is_none() && !report.cancelled {
                    this.matched_after_sync = true;
                }
            },
        );
    }

    pub fn refresh_prices(&mut self, cx: &mut Context<Self>) {
        if self.busy.is_some() {
            return;
        }
        self.begin(Operation::Prices, false, cx);
        backend::run_with_progress(
            cx,
            |state, sender: ProgressSender| async move {
                commands::refresh_prices(&state, &move |step| sender.send(step)).await
            },
            Self::step,
            |this, result, cx| {
                if let Some(report) = this.end(result, cx)
                    && report.cancelled
                {
                    this.stopped_pass = Some(
                        "The price update stopped. Work made to that point is kept; click \
                         \"Update the prices\" again to continue."
                            .to_owned(),
                    );
                }
            },
        );
    }

    /// Runs one operation with no progress and no result to show.
    fn simple<T, Fut>(
        &mut self,
        operation: Operation,
        cx: &mut Context<Self>,
        work: impl FnOnce(Arc<AppState>) -> Fut,
    ) where
        T: Send + 'static,
        Fut: Future<Output = Result<T, AppError>> + Send + 'static,
    {
        if self.busy.is_some() {
            return;
        }
        self.begin(operation, false, cx);
        backend::run(cx, work, |this, result, cx| {
            this.end(result, cx);
        });
    }

    /// Switches Luna on for a country, or changes the country.
    pub fn set_luna_country(&mut self, country: String, cx: &mut Context<Self>) {
        self.luna_notice = None;
        self.simple(Operation::Luna, cx, |state| async move {
            commands::luna::set_luna_country(&state, country).await
        });
    }

    pub fn refresh_luna(&mut self, cx: &mut Context<Self>) {
        self.luna_notice = None;
        self.simple(Operation::Luna, cx, |state| async move {
            commands::luna::refresh_luna(&state).await
        });
    }

    pub fn disable_luna(&mut self, cx: &mut Context<Self>) {
        self.simple(Operation::Luna, cx, |state| async move {
            commands::luna::disable_luna(&state).await
        });
    }

    /// Opens the Steam store, with its sign in if it has no session, and reads
    /// the family.
    pub fn enable_steam_family(&mut self, cx: &mut Context<Self>) {
        if self.busy.is_some() {
            return;
        }
        self.begin(Operation::SteamFamily, false, cx);
        backend::run_with_progress(
            cx,
            |state, sender: ProgressSender| async move {
                login::enable_steam_family(&state, &move |step| sender.send(step)).await
            },
            Self::step,
            |this, result, cx| {
                this.end(result, cx);
            },
        );
    }

    pub fn disable_steam_family(&mut self, cx: &mut Context<Self>) {
        self.simple(Operation::SteamFamily, cx, |state| async move {
            login::disable_steam_family(&state).await
        });
    }

    /// Disconnects one account. Its records and what the user wrote stay.
    pub fn disconnect(&mut self, store: StoreId, account_ref: String, cx: &mut Context<Self>) {
        self.simple(Operation::Disconnect, cx, move |state| async move {
            commands::disconnect_account(&state, store, account_ref).await
        });
    }

    /// Switches a store off, or on again, and does not touch the other stores.
    pub fn set_connector_enabled(&mut self, store: StoreId, enabled: bool, cx: &mut Context<Self>) {
        self.simple(Operation::Connector, cx, move |state| async move {
            commands::set_connector_enabled(&state, store, enabled).await
        });
    }

    /// Writes the library to the path that the user selected.
    pub fn export(&mut self, path: PathBuf, format: ExportFormat, cx: &mut Context<Self>) {
        if self.busy.is_some() {
            return;
        }
        self.busy = Some(match format {
            ExportFormat::Json => Operation::ExportJson,
            ExportFormat::Csv => Operation::ExportCsv,
        });
        self.error = None;
        cx.notify();
        let shown = path.to_string_lossy().into_owned();
        backend::run(
            cx,
            move |state| async move {
                commands::export::export_library_for(&state.db, &path, format).await
            },
            move |this, result, cx| {
                this.busy = None;
                match result {
                    Ok(()) => this.exported_path = Some(shown),
                    Err(error) => this.error = Some(error.to_string()),
                }
                cx.notify();
            },
        );
    }

    /// Stops the operation in progress at its next safe point.
    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        backend::Backend::state(cx).cancel_operation();
    }

    /// Clears what the last operation left: its report, its error, a stopped
    /// pass and the path of an export. The problems of a provider stay,
    /// because they come from the connector and not from the last operation.
    pub fn dismiss(&mut self, cx: &mut Context<Self>) {
        self.error = None;
        self.report = None;
        self.stopped_pass = None;
        self.exported_path = None;
        self.matched_after_sync = false;
        cx.notify();
    }

    pub fn set_error(&mut self, error: impl Into<String>, cx: &mut Context<Self>) {
        self.error = Some(error.into());
        cx.notify();
    }

    /// The wishlist reads Luna again when its catalogue is older than one day,
    /// in the background: the list shows the marks it has at once, and the
    /// answer replaces them. A failure is a hint on the wishlist and not an
    /// error, because the marks of the last catalogue stay and nothing else
    /// depends on it.
    pub fn refresh_stale_luna(&mut self, now: i64, cx: &mut Context<Self>) {
        if self.busy.is_some() || self.luna_asked {
            return;
        }
        let settings = self.luna.as_ref().and_then(|luna| luna.settings.as_ref());
        if !luna_is_stale(settings, now) {
            return;
        }
        self.luna_asked = true;
        backend::run(
            cx,
            |state| async move { commands::luna::refresh_luna(&state).await },
            |this, result, cx| match result {
                Ok(_) => {
                    this.luna_notice = None;
                    this.load(cx);
                }
                Err(error) => {
                    this.luna_notice = Some(format!(
                        "Luna could not be read ({error}). The marks of the last catalogue stay."
                    ));
                    cx.notify();
                }
            },
        );
    }
}

/// Adds, changes or removes a wish that the user wrote, and tells the screen
/// how it ended.
///
/// The row that the use case gives back goes into the library at once. Then
/// the summary is read again and, with an ITAD key, the prices: a new wish for
/// a PC must not wait for the button to get its price. A failure of these two
/// is said in the strip and does not undo the wish, which is already saved.
pub fn change_wish<V, Fut>(
    data: &Entity<Data>,
    cx: &mut Context<V>,
    work: impl FnOnce(Arc<AppState>) -> Fut,
    done: impl FnOnce(&mut V, Result<(), String>, &mut Context<V>) + 'static,
) where
    V: 'static,
    Fut: Future<Output = Result<LibraryRow, AppError>> + Send + 'static,
{
    let data = data.clone();
    backend::run(cx, work, move |view, result, cx| match result {
        Ok(row) => {
            data.update(cx, |data, cx| {
                data.patch_rows(vec![row], cx);
                data.after_wish(cx);
            });
            done(view, Ok(()), cx);
        }
        Err(error) => done(view, Err(error.to_string()), cx),
    });
}

impl Data {
    fn after_wish(&mut self, cx: &mut Context<Self>) {
        let has_itad = self.has_itad;
        backend::run(
            cx,
            move |state| async move {
                let summary = commands::summary(&state.db)
                    .await
                    .map_err(|e| format!("the summary could not be updated: {e}"))?;
                let prices = if has_itad {
                    let refreshed: Result<Vec<PriceRow>, AppError> = async {
                        commands::refresh_prices(&state, &|_| {}).await?;
                        Ok(PriceRepository(&state.db).all().await?)
                    }
                    .await;
                    Some(refreshed.map_err(|e| format!("prices could not be updated: {e}")))
                } else {
                    None
                };
                Ok::<_, String>((summary, prices))
            },
            |this, result, cx| {
                match result {
                    Ok((summary, prices)) => {
                        this.summary = Some(summary);
                        match prices {
                            Some(Ok(prices)) => {
                                this.prices = prices;
                                this.revision += 1;
                            }
                            Some(Err(reason)) => {
                                this.error = Some(format!("The wish was saved, but {reason}"));
                            }
                            None => {}
                        }
                    }
                    Err(reason) => this.error = Some(format!("The wish was saved, but {reason}")),
                }
                cx.notify();
            },
        );
    }
}
