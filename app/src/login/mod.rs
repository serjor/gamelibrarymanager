//! The login windows of the stores.
//!
//! GPUI draws the interface and has no web view, and three flows need one: the
//! sign in of GOG, the sign in of Epic, and the session of the Steam store that
//! the family reads. Thus the page **of the store** opens in a window of its
//! own, in a process of its own: this same program started again with
//! [`WINDOW_FLAG`]. The password of the user is typed on the domain of the
//! store and never passes through this program.
//!
//! A process of its own, and not a second window of the application, because
//! the web view brings its toolkit and its event loop with it — GTK on Linux —
//! and GPUI has an event loop of its own. Two loops in one thread do not live
//! together; two processes do, and the remote page is one more step away from
//! the library and from the store of secrets.
//!
//! The window process knows nothing of the library. It gets the address to
//! open, it answers one line on its standard output — [`WindowOutcome`] — and
//! it ends. It has no credential, no database and no command of ours: a remote
//! page has nothing to call.
//!
//! The session of a store lives in the cookies of the web view, in
//! `webview/` inside the data directory. See the plan
//! `.agents/plans/0011-gpui-migration/plan.html`.

pub mod window;

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use async_trait::async_trait;
use connectors::steam::StoreToken;
use domain::{AuthContext, ClientCredentials, StoreAccount, StoreAccountId, StoreId};
use serde::{Deserialize, Serialize};
use storage::repositories::{SteamFamilyRepository, SteamFamilySettings, StoreAccountRepository};
use time::OffsetDateTime;
use tokio::io::AsyncReadExt;

use crate::commands::{ProgressFn, WindowProgress};
use crate::error::AppError;
use crate::family::{self, FamilyOutcome, FamilyTokenSource};
use crate::state::{AppState, credential_key};

/// The first argument that turns this program into a login window.
pub const WINDOW_FLAG: &str = "--login-window";

/// The argument before the request that gives the language of the main
/// window, as `--language=es-ES`. The window process reads no preferences, and
/// its title and its reasons must be in the language that the user reads.
pub const LANGUAGE_PREFIX: &str = "--language=";

/// The folder of the web view, inside the data directory.
pub const WEBVIEW_DIR: &str = "webview";

/// How often the wait looks at the cancel flag.
const TICK: Duration = Duration::from_millis(250);

/// What a login window is asked to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowRequest {
    /// The sign in of GOG. The code comes in the address of the redirect.
    Gog { client_id: String },
    /// The sign in of Epic. The code comes in the body of one page.
    Epic { client_id: String },
    /// The token of the Steam store. The window stays hidden when the store
    /// already has a session.
    SteamToken,
    /// The token of the Steam store, for a synchronisation that started by
    /// itself: the window never becomes visible, and a store with no session
    /// answers [`WindowOutcome::SignedOut`].
    SteamTokenQuiet,
    /// Removes the cookies of Steam from the web view, and only those.
    ForgetSteam,
}

impl WindowRequest {
    /// The arguments of the request, after [`WINDOW_FLAG`] and the language
    /// that [`window_args`] puts first.
    ///
    /// The client identifier of a store is public — it is the identifier of
    /// the launcher of the store — thus it can travel as an argument. No
    /// secret does.
    pub fn args(&self, webview_dir: &Path) -> Vec<String> {
        let dir = webview_dir.to_string_lossy().into_owned();
        match self {
            Self::Gog { client_id } => vec!["gog".to_owned(), dir, client_id.clone()],
            Self::Epic { client_id } => vec!["epic".to_owned(), dir, client_id.clone()],
            Self::SteamToken => vec!["steam-token".to_owned(), dir],
            Self::SteamTokenQuiet => vec!["steam-token-quiet".to_owned(), dir],
            Self::ForgetSteam => vec!["forget-steam".to_owned(), dir],
        }
    }

    /// The opposite of [`WindowRequest::args`]: what the window process reads.
    pub fn parse(args: &[String]) -> Option<(Self, PathBuf)> {
        let kind = args.first()?;
        let dir = PathBuf::from(args.get(1)?);
        let request = match kind.as_str() {
            "gog" => Self::Gog {
                client_id: args.get(2)?.clone(),
            },
            "epic" => Self::Epic {
                client_id: args.get(2)?.clone(),
            },
            "steam-token" => Self::SteamToken,
            "steam-token-quiet" => Self::SteamTokenQuiet,
            "forget-steam" => Self::ForgetSteam,
            _ => return None,
        };
        Some((request, dir))
    }
}

/// The arguments of the window process after [`WINDOW_FLAG`]: the language
/// of the main window, then the request. A language tag is not a secret.
pub fn window_args(request: &WindowRequest, webview_dir: &Path, language: &str) -> Vec<String> {
    std::iter::once(format!("{LANGUAGE_PREFIX}{language}"))
        .chain(request.args(webview_dir))
        .collect()
}

/// The opposite of [`window_args`]: the language, if the arguments give one,
/// and the arguments of the request.
pub fn split_language(args: &[String]) -> (Option<&str>, &[String]) {
    match args.split_first() {
        Some((first, rest)) => match first.strip_prefix(LANGUAGE_PREFIX) {
            Some(tag) => (Some(tag), rest),
            None => (None, args),
        },
        None => (None, args),
    }
}

/// How a login window ends. It is the one line that the window process writes.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum WindowOutcome {
    Code {
        code: String,
    },
    Token {
        token: String,
        steam_id: Option<String>,
        expires_at: Option<i64>,
    },
    /// The page said something that this program does not understand.
    Unreadable,
    /// The user closed the window.
    Closed,
    /// The hidden window did not get to the page of the token in time.
    TimedOut,
    /// The cookies of Steam are gone.
    Forgotten,
    /// The quiet window found no session of the Steam store, and did not show
    /// the sign in.
    SignedOut,
    /// The window could not do its work, with the reason.
    Failed {
        reason: String,
    },
    /// The operation was cancelled while the window waited. The window
    /// process never writes it: the application does, when it stops the window.
    Cancelled,
}

// A code and a token open an account: they must not appear in a log by
// accident.
impl std::fmt::Debug for WindowOutcome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            Self::Code { .. } => "Code(…)",
            Self::Token { .. } => "Token(…)",
            Self::Unreadable => "Unreadable",
            Self::Closed => "Closed",
            Self::TimedOut => "TimedOut",
            Self::Forgotten => "Forgotten",
            Self::SignedOut => "SignedOut",
            Self::Failed { reason } => return write!(f, "Failed({reason})"),
            Self::Cancelled => "Cancelled",
        };
        f.write_str(name)
    }
}

/// Reads the answer of the window process.
///
/// The last line that is an outcome counts. The web view can write lines of
/// its own on the same output, and a process that stops with no answer is a
/// failure and not a cancel: the user did not close anything.
pub fn parse_outcome(output: &str) -> WindowOutcome {
    output
        .lines()
        .rev()
        .find_map(|line| serde_json::from_str::<WindowOutcome>(line.trim()).ok())
        .unwrap_or_else(|| WindowOutcome::Failed {
            reason: t!("login-no-answer"),
        })
}

/// Opens a login window and waits for its answer.
///
/// `cancelled` is read each [`TICK`]. A cancel stops the window process, and
/// so does this future when it is dropped: a window with nobody who waits for
/// it must not stay on the screen.
pub async fn open_window(
    data_dir: &Path,
    request: &WindowRequest,
    cancelled: impl Fn() -> bool,
) -> Result<WindowOutcome, AppError> {
    let program = std::env::current_exe().map_err(|e| {
        AppError::Message(t!("login-no-program", error = e.to_string()))
    })?;
    let webview_dir = data_dir.join(WEBVIEW_DIR);
    std::fs::create_dir_all(&webview_dir)
        .map_err(|e| AppError::Message(t!("login-no-webview-folder", error = e.to_string())))?;

    let mut child = tokio::process::Command::new(program)
        .arg(WINDOW_FLAG)
        .args(window_args(request, &webview_dir, crate::i18n::current()))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| AppError::Message(t!("login-open-failed", error = e.to_string())))?;

    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| AppError::Message(t!("login-no-output")))?;
    let read = async move {
        let mut text = String::new();
        // An output that is not UTF-8 leaves `text` with what came before, and
        // `parse_outcome` says that there is no answer.
        let _ = stdout.read_to_string(&mut text).await;
        text
    };
    tokio::pin!(read);

    let text = loop {
        match tokio::time::timeout(TICK, &mut read).await {
            Ok(text) => break text,
            Err(_) if cancelled() => {
                let _ = child.kill().await;
                return Ok(WindowOutcome::Cancelled);
            }
            Err(_) => {}
        }
    };
    let _ = child.wait().await;
    Ok(parse_outcome(&text))
}

/// The code of a store sign in, or why there is none.
async fn request_code(
    state: &AppState,
    request: WindowRequest,
    store: &str,
) -> Result<String, AppError> {
    match open_window(state.data_dir(), &request, || false).await? {
        WindowOutcome::Code { code } => Ok(code),
        WindowOutcome::Unreadable => Err(AppError::Message(t!("login-no-code", store = store))),
        WindowOutcome::Failed { reason } => Err(AppError::Message(t!(
            "login-store-failed",
            store = store,
            reason = reason
        ))),
        _ => Err(AppError::Message(t!("login-cancelled", store = store))),
    }
}

/// Connects a GOG account from end to end.
///
/// The user supplies `client_id` and `client_secret`: GOG does not let you
/// register a client of your own and this program carries none inside. They go
/// to the store of secrets with the tokens, because the refresh needs them.
pub async fn connect_gog(
    state: &AppState,
    client_id: String,
    client_secret: String,
) -> Result<StoreAccountId, AppError> {
    connect_with_code(state, StoreId::Gog, "GOG", client_id, client_secret).await
}

/// Connects an Epic account from end to end. As GOG, but the code comes in the
/// body of the page and not in an address.
pub async fn connect_epic(
    state: &AppState,
    client_id: String,
    client_secret: String,
) -> Result<StoreAccountId, AppError> {
    connect_with_code(state, StoreId::Epic, "Epic", client_id, client_secret).await
}

async fn connect_with_code(
    state: &AppState,
    store: StoreId,
    name: &str,
    client_id: String,
    client_secret: String,
) -> Result<StoreAccountId, AppError> {
    let client = ClientCredentials {
        client_id: client_id.trim().to_owned(),
        client_secret: client_secret.trim().to_owned(),
    };
    let request = match store {
        StoreId::Gog => WindowRequest::Gog {
            client_id: client.client_id.clone(),
        },
        _ => WindowRequest::Epic {
            client_id: client.client_id.clone(),
        },
    };
    let code = request_code(state, request, name).await?;

    let connector = state
        .connectors
        .get(&store)
        .ok_or_else(|| AppError::Message(t!("error-no-connector", store = name)))?;
    let session = connector
        .authenticate(&AuthContext::AuthCode { code, client })
        .await?;

    let account = StoreAccount {
        id: StoreAccountId::new(),
        store,
        account_ref: session.account_ref.clone(),
        display_name: session.display_name.clone(),
        connected_at: OffsetDateTime::now_utc(),
        last_sync_at: None,
    };
    let id = StoreAccountRepository(&state.db).upsert(&account).await?;
    state
        .secrets()
        .await?
        .set(&credential_key(&account), &session.credential)?;
    Ok(id)
}

/// The token of the store from a window of its own.
pub struct WindowTokens<'a> {
    pub state: &'a AppState,
}

#[async_trait]
impl FamilyTokenSource for WindowTokens<'_> {
    async fn token(&self) -> Result<Option<StoreToken>, AppError> {
        let outcome = open_window(self.state.data_dir(), &WindowRequest::SteamToken, || {
            self.state.operation_cancelled()
        })
        .await?;
        token_from_outcome(outcome)
    }
}

/// The token of the store from a window that never shows itself: for a
/// synchronisation that started by itself. A window that opens by itself at
/// the start of the application is a surprise, and a login page that appears
/// with no action of the user teaches the user to type a password where he
/// did not expect one.
pub struct QuietTokens<'a> {
    pub state: &'a AppState,
}

#[async_trait]
impl FamilyTokenSource for QuietTokens<'_> {
    async fn token(&self) -> Result<Option<StoreToken>, AppError> {
        let outcome = open_window(
            self.state.data_dir(),
            &WindowRequest::SteamTokenQuiet,
            || self.state.operation_cancelled(),
        )
        .await?;
        token_from_outcome(outcome)
    }
}

/// What the family does with each end of the window.
///
/// A closed window is a decision of the user and not a failure: the stores
/// are already synchronised, and the family keeps the marks of its last read.
pub fn token_from_outcome(outcome: WindowOutcome) -> Result<Option<StoreToken>, AppError> {
    match outcome {
        WindowOutcome::Token {
            token,
            steam_id,
            expires_at,
        } => Ok(Some(StoreToken {
            token,
            steam_id,
            expires_at,
        })),
        WindowOutcome::Closed => Ok(None),
        WindowOutcome::SignedOut => Err(AppError::Message(t!("login-steam-signed-out"))),
        WindowOutcome::TimedOut => Err(AppError::Message(t!("login-steam-timed-out"))),
        WindowOutcome::Cancelled => Err(AppError::Message(t!("login-steam-cancelled"))),
        WindowOutcome::Failed { reason } => Err(AppError::Message(t!(
            "login-steam-failed",
            reason = reason
        ))),
        WindowOutcome::Unreadable | WindowOutcome::Code { .. } | WindowOutcome::Forgotten => {
            Err(AppError::Message(t!("login-steam-no-token")))
        }
    }
}

/// What the card of the family in Utilities shows.
#[derive(Debug, Clone, Serialize)]
pub struct SteamFamilyView {
    /// `None` when the family is switched off.
    pub settings: Option<SteamFamilySettings>,
}

pub async fn steam_family_settings(state: &AppState) -> Result<SteamFamilyView, AppError> {
    Ok(SteamFamilyView {
        settings: SteamFamilyRepository(&state.db).settings().await?,
    })
}

/// Switches the family on: the sign in, if the store has no session, and the
/// first list.
pub async fn enable_steam_family(
    state: &AppState,
    report: &ProgressFn,
) -> Result<FamilyOutcome, AppError> {
    let _guard = state.try_begin().ok_or(AppError::Busy)?;
    let secrets = state.secrets().await?;
    let tokens = WindowTokens { state };
    let progress = WindowProgress { report, state };
    family::enable(
        &state.db,
        secrets.as_ref(),
        &state.steam,
        &tokens,
        &progress,
    )
    .await
}

/// Switches the family off: the list goes, and the session of Steam leaves
/// the web view.
pub async fn disable_steam_family(state: &AppState) -> Result<(), AppError> {
    let _guard = state.try_begin().ok_or(AppError::Busy)?;
    family::disable(&state.db).await?;
    forget_steam_session(state).await
}

/// Removes the cookies of Steam from the web view, and only those: the
/// sessions of GOG and Epic stay.
///
/// With no folder of the web view there is no session to remove, and no window
/// opens for nothing.
pub async fn forget_steam_session(state: &AppState) -> Result<(), AppError> {
    if !state.data_dir().join(WEBVIEW_DIR).exists() {
        return Ok(());
    }
    match open_window(state.data_dir(), &WindowRequest::ForgetSteam, || false).await? {
        WindowOutcome::Forgotten => Ok(()),
        WindowOutcome::Failed { reason } => Err(AppError::Message(t!(
            "login-forget-failed",
            reason = reason
        ))),
        other => Err(AppError::Message(t!(
            "login-forget-unexpected",
            answer = format!("{other:?}")
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arguments_come_back_as_the_same_request() {
        let dir = Path::new("/data/webview");
        for request in [
            WindowRequest::Gog {
                client_id: "467".to_owned(),
            },
            WindowRequest::Epic {
                client_id: "34a".to_owned(),
            },
            WindowRequest::SteamToken,
            WindowRequest::SteamTokenQuiet,
            WindowRequest::ForgetSteam,
        ] {
            let args = request.args(dir);
            assert_eq!(
                WindowRequest::parse(&args),
                Some((request, dir.to_path_buf()))
            );
        }
    }

    #[test]
    fn the_language_goes_first_and_comes_back() {
        let dir = Path::new("/data/webview");
        let request = WindowRequest::Gog {
            client_id: "467".to_owned(),
        };
        let args = window_args(&request, dir, "es-ES");
        assert_eq!(args, ["--language=es-ES", "gog", "/data/webview", "467"]);
        let (language, rest) = split_language(&args);
        assert_eq!(language, Some("es-ES"));
        assert_eq!(
            WindowRequest::parse(rest),
            Some((request, dir.to_path_buf()))
        );

        // With no language, the arguments are the request as they are.
        let plain = WindowRequest::SteamToken.args(dir);
        assert_eq!(split_language(&plain), (None, plain.as_slice()));
    }

    #[test]
    fn an_unknown_request_opens_no_window() {
        assert_eq!(WindowRequest::parse(&[]), None);
        assert_eq!(
            WindowRequest::parse(&["shell".to_owned(), "/data".to_owned()]),
            None
        );
        // A sign in with no client identifier has no address to open.
        assert_eq!(
            WindowRequest::parse(&["gog".to_owned(), "/data".to_owned()]),
            None
        );
    }

    #[test]
    fn the_last_line_that_is_an_outcome_counts() {
        let output = "Gtk-Message: something\n{\"outcome\":\"code\",\"code\":\"ABC\"}\n";
        assert_eq!(
            parse_outcome(output),
            WindowOutcome::Code {
                code: "ABC".to_owned()
            }
        );
    }

    #[test]
    fn a_process_that_stops_with_no_answer_is_a_failure_and_not_a_cancel() {
        assert!(matches!(parse_outcome(""), WindowOutcome::Failed { .. }));
        assert!(matches!(
            parse_outcome("Segmentation fault\n"),
            WindowOutcome::Failed { .. }
        ));
    }

    #[test]
    fn the_quiet_request_and_its_answer_have_their_words() {
        let dir = Path::new("/data/webview");
        assert_eq!(
            WindowRequest::SteamTokenQuiet.args(dir),
            ["steam-token-quiet", "/data/webview"]
        );
        assert_eq!(
            parse_outcome("{\"outcome\":\"signed_out\"}\n"),
            WindowOutcome::SignedOut
        );
    }

    #[test]
    fn a_signed_out_quiet_window_is_a_reason_and_not_a_window() {
        let Err(reason) = token_from_outcome(WindowOutcome::SignedOut) else {
            panic!("an expired session is a reason of the stage");
        };
        let reason = reason.to_string();
        assert!(reason.contains("sign in again"), "{reason}");
        assert!(reason.contains("Synchronise"), "{reason}");
    }

    #[test]
    fn a_closed_window_is_a_decision_and_not_an_error() {
        assert_eq!(token_from_outcome(WindowOutcome::Closed).unwrap(), None);
        assert!(token_from_outcome(WindowOutcome::TimedOut).is_err());
        assert!(token_from_outcome(WindowOutcome::Unreadable).is_err());
        assert!(token_from_outcome(WindowOutcome::Cancelled).is_err());
    }

    #[test]
    fn the_outcome_does_not_print_what_opens_an_account() {
        let code = WindowOutcome::Code {
            code: "SECRET".to_owned(),
        };
        let token = WindowOutcome::Token {
            token: "SECRET".to_owned(),
            steam_id: None,
            expires_at: None,
        };
        assert!(!format!("{code:?}").contains("SECRET"));
        assert!(!format!("{token:?}").contains("SECRET"));
    }
}
