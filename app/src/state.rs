//! The shared state of the application: the database, the store of secrets and
//! the available connectors.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use connectors::{EpicConnector, GogConnector, SteamConnector};
use domain::{StoreAccount, StoreConnector, StoreId};
use metadata::{IgdbClient, ItadClient, LunaClient};
use secrets::{Backend, EncryptedFileStore, KeyringStore, SecretStore};
use std::path::PathBuf;
use storage::Database;
use tokio::sync::RwLock;

pub const SERVICE: &str = "com.serjor.gamelibrarymanager";

/// The time that the application waits for a provider before it stops.
///
/// `reqwest` puts no limit of its own. A store that accepts the connection and
/// then says nothing holds the synchronisation for ever, and the cancel flag
/// does not reach it: the synchronisation reads that flag between accounts,
/// never inside a request. Thirty seconds is much more than the five providers
/// need — they answer in less than one — and it is a time that a person can
/// wait.
///
/// The login windows of GOG and of Epic do not use this client. They wait on a
/// channel, and this limit does not apply to them.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// The part of the limit that belongs to the connection alone. A host that does
/// not answer at all must fail before the complete time.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// The client that the three connectors, IGDB, ITAD and Luna share.
pub fn http_client() -> reqwest::Client {
    http_client_with(REQUEST_TIMEOUT)
}

/// The same client with a different limit. The tests use it: a test that waits
/// thirty seconds is a test that nobody runs.
///
/// There is one builder and not two, thus a test cannot prove a limit that the
/// application does not apply.
pub fn http_client_with(timeout: Duration) -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(concat!("gamelibrarymanager/", env!("CARGO_PKG_VERSION")))
        .timeout(timeout)
        .connect_timeout(CONNECT_TIMEOUT)
        .build()
        // Before, this line gave `Client::default()` when the builder failed.
        // That fallback did nothing: `default()` builds the same client with no
        // limit, and it panics in the same conditions. And a client with no
        // limit is exactly what this constant exists to prevent, thus the
        // failure is now said out loud.
        .expect("the HTTP client must build: without it there is no provider")
}

/// The keys under which the secrets that do not belong to a store account live.
/// IGDB prohibits a secret inside the binary, thus these secrets belong to the
/// user and live where all of the other secrets live: in the store, never in
/// SQLite.
pub const IGDB_CREDENTIALS: &str = "igdb:credentials";
pub const IGDB_TOKEN: &str = "igdb:token";
/// The ITAD key and the country with which the prices are requested. The country
/// goes with the key because without it the prices are those of a different
/// market.
pub const ITAD_CREDENTIALS: &str = "itad:credentials";

pub struct AppState {
    pub db: Database,
    pub igdb: IgdbClient,
    pub itad: ItadClient,
    pub luna: LunaClient,
    pub connectors: HashMap<StoreId, Arc<dyn StoreConnector>>,
    /// Steam once more, as itself and not as a `StoreConnector`: the family is
    /// not a part of the contract of a store, and only Steam has it.
    pub steam: SteamConnector,
    /// The store can not yet exist: with no keyring, the user must write a
    /// passphrase before the application can keep anything.
    secrets: RwLock<Option<Arc<dyn SecretStore>>>,
    pub backend: Backend,
    secrets_path: PathBuf,
    /// The cancel flag of the long operation in progress. There is only one
    /// because there is only one operation: `operation` is what makes that true.
    cancel_flag: AtomicBool,
    /// The right to run a long operation. The three long commands —
    /// the synchronisation, the prices and the matching — take it before they
    /// start, and a command that does not get it stops immediately.
    ///
    /// Before, nothing prevented two operations. They shared the cancel flag,
    /// thus the second one cleared the flag of the first, and the first one to
    /// end cleared the flag under the other: a cancel arrived at the wrong
    /// operation, or at none.
    ///
    /// It is a `tokio::sync::Mutex` and not a `std` one because the guard
    /// crosses an `await`, and it is never waited on: `try_lock` says at once
    /// whether the right is free.
    operation: tokio::sync::Mutex<()>,
}

/// The right to run one long operation, while it runs.
///
/// The flag is cleared in `Drop`, and the command does not clear it. That is
/// the whole point: a command whose future is dropped — the webview goes away,
/// the window closes — never reaches its last line, thus a command that clears
/// the flag itself leaves a cancel set for ever, and the next operation stops
/// at its first safe point with nobody who asked for it.
pub struct OperationGuard<'a> {
    cancel_flag: &'a AtomicBool,
    /// It is held and not read: what it does is to keep the right taken until
    /// this guard goes away.
    _right: tokio::sync::MutexGuard<'a, ()>,
}

impl Drop for OperationGuard<'_> {
    fn drop(&mut self) {
        // First the flag, and then the right: the fields go away after this
        // body, thus the next operation cannot take the right and find the
        // cancel of the operation before it.
        self.cancel_flag.store(false, Ordering::Relaxed);
    }
}

impl AppState {
    pub fn new(db: Database, secrets_path: PathBuf) -> Self {
        Self::with_backend(db, secrets_path, secrets::detect(SERVICE))
    }

    /// The same state with the store of secrets decided by the caller. A test
    /// of the interface asks for the encrypted file: the keyring of the person
    /// who runs the tests is not a place for a test to read.
    pub fn with_backend(db: Database, secrets_path: PathBuf, backend: Backend) -> Self {
        let http = http_client();

        let http_for_igdb = http.clone();
        let http_for_itad = http.clone();
        let http_for_luna = http.clone();
        let steam = SteamConnector::new(http.clone());
        let mut connectors: HashMap<StoreId, Arc<dyn StoreConnector>> = HashMap::new();
        connectors.insert(StoreId::Steam, Arc::new(SteamConnector::new(http.clone())));
        connectors.insert(StoreId::Gog, Arc::new(GogConnector::new(http.clone())));
        // Registered like any other. What sets Epic apart is not how it is
        // built but that it can be switched off: `connector_state` says so and
        // the synchronisation obeys.
        connectors.insert(StoreId::Epic, Arc::new(EpicConnector::new(http)));

        let secrets: Option<Arc<dyn SecretStore>> = match backend {
            Backend::Keyring => Some(Arc::new(KeyringStore::new(SERVICE))),
            Backend::Passphrase => None,
        };

        Self {
            db,
            igdb: IgdbClient::new(http_for_igdb),
            itad: ItadClient::new(http_for_itad),
            luna: LunaClient::new(http_for_luna),
            connectors,
            steam,
            secrets: RwLock::new(secrets),
            backend,
            secrets_path,
            cancel_flag: AtomicBool::new(false),
            operation: tokio::sync::Mutex::new(()),
        }
    }

    /// Opens the encrypted store. It is necessary only when there is no
    /// keyring.
    pub async fn unlock(&self, passphrase: &str) -> Result<(), secrets::SecretsError> {
        let store = EncryptedFileStore::open(&self.secrets_path, passphrase)?;
        *self.secrets.write().await = Some(Arc::new(store));
        Ok(())
    }

    pub async fn secrets(&self) -> Result<Arc<dyn SecretStore>, secrets::SecretsError> {
        self.secrets
            .read()
            .await
            .clone()
            .ok_or(secrets::SecretsError::Unavailable)
    }

    /// Takes the right to run a long operation, if it is free.
    ///
    /// `None` says that another operation runs, and the command that asked
    /// gives `AppError::Busy` to the user. It never waits: to hold a second
    /// synchronisation in a queue would give the user a button that answers
    /// minutes later, which reads as an application that stopped.
    pub fn try_begin(&self) -> Option<OperationGuard<'_>> {
        let right = self.operation.try_lock().ok()?;
        // The cancel of the operation before is not the cancel of this one.
        self.cancel_flag.store(false, Ordering::Relaxed);
        Some(OperationGuard {
            cancel_flag: &self.cancel_flag,
            _right: right,
        })
    }

    pub fn cancel_operation(&self) {
        self.cancel_flag.store(true, Ordering::Relaxed);
    }

    pub fn operation_cancelled(&self) -> bool {
        self.cancel_flag.load(Ordering::Relaxed)
    }

    /// The directory that holds `library.db`, the encrypted store, the skins
    /// and the folder of the web view.
    pub fn data_dir(&self) -> &std::path::Path {
        self.secrets_path
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."))
    }

    pub async fn is_unlocked(&self) -> bool {
        self.secrets.read().await.is_some()
    }
}

/// The name under which the credential of an account is kept. It is never kept
/// in SQLite: the database knows that the account exists, not how to open it.
pub fn credential_key(account: &StoreAccount) -> String {
    format!("{}:{}", account.store.as_str(), account.account_ref)
}
