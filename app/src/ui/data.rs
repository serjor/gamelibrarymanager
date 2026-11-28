//! What the application knows at this moment, and the operations that change
//! it.
//!
//! There is one of these, and every screen reads it. A screen keeps only what
//! is its own — a filter, a selection, an open form — and asks this entity for
//! everything that changes the library: thus a synchronisation that one screen
//! starts shows in the strip that a different screen draws.

use std::path::PathBuf;
use std::sync::Arc;

use domain::{ConnectorState, FamilyApp, LunaOffer, StoreId};
use gpui::{Context, Entity};
use storage::repositories::{
    ConnectorStateRepository, LibraryRepository, LibraryRow, LunaRepository, PriceRepository,
    PriceRow, SteamFamilyRepository,
};

use crate::commands::export::ExportFormat;
use crate::commands::luna::LunaView;
use crate::commands::{self, AccountView, AppInfo, LibrarySummary, ReviewItem, SignIn};
use crate::error::AppError;
use crate::identity::IdentityReport;
use crate::login::{self, SteamFamilyView};
use crate::state::AppState;
use crate::sync::{SyncProgress, SyncReport};
use crate::ui::backend::{self, ProgressSender};
use crate::view::answer::{FactAges, Sources};
use crate::view::freshness::{DateLine, date_line};
use crate::view::freshness::{DueInput, due, why_old};
use crate::view::prices::has_pc_price;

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
    family_apps: Vec<FamilyApp>,
    luna_catalog: Vec<LunaOffer>,
}

/// Seconds from the epoch, now. The rules of `crate::view` take the time as a
/// parameter; the window reads the clock here.
pub fn seconds_now() -> i64 {
    time::OffsetDateTime::now_utc().unix_timestamp()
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
        family_apps: SteamFamilyRepository(&state.db).apps().await?,
        luna_catalog: LunaRepository(&state.db).catalog().await?,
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
    /// All of the games that the Steam family can lend, not only the games of
    /// the library: "Do I have it?" answers for a game that is in no row.
    pub family_apps: Vec<FamilyApp>,
    /// All of the Luna catalogue, for the same reason.
    pub luna_catalog: Vec<LunaOffer>,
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
    /// It grows each time `rows`, `prices`, `queue`, `family_apps` or
    /// `luna_catalog` change. A screen that
    /// keeps a list made from them compares this number and makes the list
    /// again only when it moved.
    pub revision: u64,
    /// Why the operation in progress started by itself, for the strip.
    pub started_by_itself: Option<String>,
    /// The switch "Synchronise and update the prices when they are old", as
    /// the root gave it at the last [`Data::start_if_stale`].
    auto_sync: bool,
    /// The operations that started by itself ask again when the read after
    /// them ends: thus the order is synchronisation, matching, prices, Luna.
    asks_again: bool,
    /// When the last automatic attempt of each operation started, in this run
    /// of the application. In memory, not in a file: a new start asks again.
    pub(crate) attempts: Attempts,
}

/// When the last automatic attempts started, in seconds from the epoch.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Attempts {
    pub sync: Option<i64>,
    pub prices: Option<i64>,
    pub luna: Option<i64>,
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
            if this.asks_again && this.busy.is_none() {
                let auto_sync = this.auto_sync;
                this.start_if_stale(seconds_now(), auto_sync, cx);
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
        self.family_apps = rest.family_apps;
        self.luna_catalog = rest.luna_catalog;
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

    /// The lists that the answer to "Do I have it?" reads, as they are now.
    pub fn sources(&self) -> Sources<'_> {
        Sources {
            rows: &self.rows,
            queue: &self.queue,
            family: &self.family_apps,
            luna: &self.luna_catalog,
            luna_site: self
                .luna
                .as_ref()
                .and_then(|luna| luna.settings.as_ref())
                .map(|settings| settings.site.as_str()),
            prices: &self.prices,
            reading: self.reading(),
        }
    }

    /// The copies of the stores are being read: a synchronisation runs, or
    /// the matching after it. A "not found" is then "not found — yet".
    pub fn reading(&self) -> bool {
        match self.busy {
            Some(Operation::Sync) => true,
            Some(Operation::Identity) => self.report.is_some(),
            _ => false,
        }
    }

    /// The four ages of the data, and the stores that failed.
    pub fn date_line(&self, now: i64) -> DateLine {
        date_line(
            &self.accounts,
            &self.connectors,
            self.has_itad.then_some(self.prices.as_slice()),
            self.steam_family
                .as_ref()
                .and_then(|family| family.settings.as_ref()),
            self.luna.as_ref().and_then(|luna| luna.settings.as_ref()),
            now,
        )
    }

    /// The ages that the facts of a record say for the family and Luna.
    pub fn fact_ages(&self, now: i64) -> FactAges {
        let line = self.date_line(now);
        FactAges {
            family: line.family,
            luna: line.luna,
            now,
        }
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
                // An automatic operation that failed does not stop the order:
                // its attempt is counted, and the next one is asked.
                if self.asks_again {
                    let auto_sync = self.auto_sync;
                    self.start_if_stale(seconds_now(), auto_sync, cx);
                }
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
        self.started_by_itself = None;
        self.asks_again = false;
        self.synchronise_with(SignIn::Ask, cx);
    }

    /// A synchronisation that started by itself: the same use case and the
    /// same guard as the button, and the family stage never shows a window.
    fn synchronise_by_itself(&mut self, reason: String, cx: &mut Context<Self>) {
        self.started_by_itself = Some(reason);
        self.synchronise_with(SignIn::Never, cx);
    }

    fn synchronise_with(&mut self, sign_in: SignIn, cx: &mut Context<Self>) {
        if self.busy.is_some() {
            return;
        }
        self.begin(Operation::Sync, false, cx);
        backend::run_with_progress(
            cx,
            move |state, sender: ProgressSender| async move {
                commands::sync_now(&state, &move |step| sender.send(step), sign_in).await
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
        self.started_by_itself = None;
        self.asks_again = false;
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
        self.started_by_itself = None;
        self.asks_again = false;
        self.refresh_prices_now(cx);
    }

    /// The prices, as the button asks for them. A use case of its own with a
    /// turn of its own of the guard: a synchronisation does not ask for
    /// prices, and a failure of ITAD cannot stop the stores.
    fn refresh_prices_now(&mut self, cx: &mut Context<Self>) {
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
        self.started_by_itself = None;
        self.asks_again = false;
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

    /// Starts the first operation that is old enough, if one is: the
    /// synchronisation (and its matching, as [`Data::synchronise`] runs it),
    /// then the prices, then Luna. When it ends and the read after it ends,
    /// this asks again, thus they run one after the other and never two at a
    /// time. The rule is `view::freshness::due`; `auto_sync` is the switch of
    /// Utilities, and it does not cover Luna.
    pub fn start_if_stale(&mut self, now: i64, auto_sync: bool, cx: &mut Context<Self>) {
        self.auto_sync = auto_sync;
        if self.info.as_ref().is_none_or(|info| !info.unlocked) {
            return;
        }
        let luna = self.luna.as_ref().and_then(|luna| luna.settings.as_ref());
        let due = due(
            &DueInput {
                auto_sync,
                accounts: &self.accounts,
                connectors: &self.connectors,
                has_itad: self.has_itad,
                has_price_targets: self.rows.iter().any(|row| {
                    (!row.wishlist_stores.is_empty() || !row.manual_wishes.is_empty())
                        && has_pc_price(row)
                }),
                newest_price: self.prices.iter().map(|price| price.captured_at).max(),
                luna,
                busy: self.busy.is_some(),
                last_sync_attempt: self.attempts.sync,
                last_prices_attempt: self.attempts.prices,
                last_luna_attempt: self.attempts.luna,
            },
            now,
        );
        self.asks_again = due.sync || due.prices || due.luna;
        if due.sync {
            self.attempts.sync = Some(now);
            let reason = why_old(&self.accounts, &self.connectors, now);
            self.synchronise_by_itself(reason, cx);
        } else if due.prices {
            self.attempts.prices = Some(now);
            self.started_by_itself = Some("the prices were more than 12 hours old".to_owned());
            self.refresh_prices_now(cx);
        } else if due.luna {
            self.attempts.luna = Some(now);
            self.refresh_luna_by_itself(cx);
        } else {
            self.started_by_itself = None;
        }
    }

    /// Luna, read again by itself when its catalogue is older than one day,
    /// in the background: the marks of the last catalogue stay at once, and
    /// the answer replaces them. A failure is a hint and not an error, because
    /// nothing else depends on it.
    fn refresh_luna_by_itself(&mut self, cx: &mut Context<Self>) {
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
                    // Nothing comes after Luna, but the order asks again.
                    let auto_sync = this.auto_sync;
                    this.start_if_stale(seconds_now(), auto_sync, cx);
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

#[cfg(test)]
mod tests {
    use domain::{FamilyGroup, FamilyOwner, LunaCatalog};
    use gpui::{AppContext, TestAppContext};
    use time::OffsetDateTime;

    use super::*;
    use crate::ui::testing::{init, wait_until};

    /// "Do I have it?" answers for games that are in no row: a read must carry
    /// the whole list of the family and the whole catalogue of Luna, and not
    /// only the marks on the rows.
    #[gpui::test]
    fn a_read_carries_the_lists_of_the_family_and_of_luna(cx: &mut TestAppContext) {
        let _dir = init(cx);
        let (state, runtime) =
            cx.update(|cx| (backend::Backend::state(cx), backend::Backend::runtime(cx)));
        runtime
            .block_on(async {
                let family = SteamFamilyRepository(&state.db);
                family.enable().await?;
                family
                    .replace(
                        &FamilyGroup::Member("1".to_owned()),
                        &[FamilyApp {
                            app_id: "10".to_owned(),
                            title: "Orchard Signal".to_owned(),
                            owners: vec![FamilyOwner {
                                steam_id: "76561190000000001".to_owned(),
                                name: Some("Ana".to_owned()),
                            }],
                            igdb_id: None,
                        }],
                        OffsetDateTime::now_utc(),
                    )
                    .await?;
                let luna = LunaRepository(&state.db);
                luna.set_country("ES", "luna.amazon.es").await?;
                luna.replace_catalog(
                    &LunaCatalog {
                        territory: Some("ES".to_owned()),
                        offers: vec![LunaOffer {
                            product_id: "amzn1.adg.product.1".to_owned(),
                            title: "Lanterns of Oru".to_owned(),
                            path: "/game/lanterns-of-oru/B0".to_owned(),
                            asin: Some("B0".to_owned()),
                        }],
                    },
                    OffsetDateTime::now_utc(),
                )
                .await?;
                Ok::<_, storage::StorageError>(())
            })
            .expect("the lists are written");

        let data = cx.new(|_| Data::default());
        data.update(cx, |data, cx| data.load(cx));
        wait_until(cx, |cx| data.read_with(cx, |data, _| data.revision > 0));

        data.read_with(cx, |data, _| {
            assert!(data.rows.is_empty(), "no game of the library is needed");
            let titles: Vec<&str> = data.family_apps.iter().map(|a| a.title.as_str()).collect();
            assert_eq!(titles, ["Orchard Signal"]);
            let offers: Vec<&str> = data.luna_catalog.iter().map(|o| o.title.as_str()).collect();
            assert_eq!(offers, ["Lanterns of Oru"]);
        });
    }

    /// An empty library has nothing old: no store to read, no key for the
    /// prices, and Luna is off. Nothing starts.
    #[gpui::test]
    fn with_nothing_due_nothing_starts(cx: &mut TestAppContext) {
        let _dir = init(cx);
        let data = cx.new(|_| Data::default());
        data.update(cx, |data, cx| data.load(cx));
        wait_until(cx, |cx| data.read_with(cx, |data, _| data.revision > 0));

        data.update(cx, |data, cx| data.start_if_stale(seconds_now(), true, cx));
        cx.run_until_parked();

        data.read_with(cx, |data, _| {
            assert_eq!(data.busy, None);
            assert_eq!(data.attempts, Attempts::default());
            assert_eq!(data.started_by_itself, None);
            assert!(!data.asks_again);
        });
    }
}
