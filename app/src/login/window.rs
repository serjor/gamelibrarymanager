//! The window process: one web view on the page of a store.
//!
//! This is the other side of [`super::open_window`]. It opens the page, it
//! waits for the one thing that it was asked for, it writes one line and it
//! ends. The rules of the page of a store are in
//! `docs/shell/scripts-in-a-login-window.md`:
//!
//! - Only the Epic code page and the Steam family page run a script.
//! - Rust selects the requests and interprets their answers.
//! - The page gets no command of ours: the web view has no IPC handler, and
//!   this process has no library and no store of secrets to reach.

use std::io::Write;
use std::path::Path;
use std::time::Duration;

mod steam;

use connectors::steam::family::{FAMILY_PAGE, StorePage, store_page};
use connectors::{EpicConnector, GogConnector};
use tao::dpi::LogicalSize;
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::WindowBuilder;
use wry::{PageLoadEvent, WebContext, WebView, WebViewBuilder};

use super::{WindowOutcome, WindowRequest};

/// What is asked of the page that gives the code of Epic: its text, and
/// nothing else.
///
/// The reading is deliberately dumb. Parsing here would mean a piece of logic
/// with no test on the other side of the bridge, and the shape of that answer
/// is exactly what will change the day a store moves.
const READ_BODY: &str = "document.body ? document.body.innerText : null";

/// How long the hidden window of Steam can take. A store that does not answer
/// must not hold the synchronisation for ever; once the window shows the sign
/// in, the user decides, and the window waits for them.
const HIDDEN_LIMIT: Duration = Duration::from_secs(30);

/// The sites whose cookies are the session of Steam. `cookies_for_url` also
/// gives the cookies of the parent domain, `.steampowered.com`.
const STEAM_SITES: [&str; 5] = [
    "https://store.steampowered.com/",
    "https://login.steampowered.com/",
    "https://checkout.steampowered.com/",
    "https://help.steampowered.com/",
    "https://steamcommunity.com/",
];

/// What the web view tells the loop. The handlers of the web view cannot hold
/// the web view itself, thus they send a message and the loop acts.
enum Message {
    /// A page finished its load, with its address.
    Loaded(String),
    /// The result of a script, as the web view serialises it.
    Body(String),
    /// The hidden window used all of its time.
    HiddenLimit(u32),
    Title(String),
    Done(WindowOutcome),
}

/// Runs the window process. It does not come back: the event loop owns the
/// thread to the end.
pub fn run(args: &[String]) -> ! {
    // The language of the main window, before any text: the title and the
    // reasons of this window are in the language that the user reads.
    let (language, args) = super::split_language(args);
    if let Some(tag) = language {
        crate::i18n::set(tag);
    }
    let Some((request, webview_dir)) = WindowRequest::parse(args) else {
        finish(WindowOutcome::Failed {
            reason: t!("login-no-request"),
        });
    };
    match open(request, &webview_dir) {
        Ok(never) => match never {},
        Err(reason) => finish(WindowOutcome::Failed { reason }),
    }
}

/// Writes the one line of the answer and ends the process.
fn finish(outcome: WindowOutcome) -> ! {
    let line = serde_json::to_string(&outcome)
        .unwrap_or_else(|_| r#"{"outcome":"unreadable"}"#.to_owned());
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{line}");
    let _ = out.flush();
    std::process::exit(0);
}

fn open(request: WindowRequest, webview_dir: &Path) -> Result<std::convert::Infallible, String> {
    let (title, url, visible) = match &request {
        WindowRequest::Gog { client_id } => (
            t!("login-title-gog"),
            GogConnector::authorize_url("https://auth.gog.com", client_id),
            true,
        ),
        WindowRequest::Epic { client_id } => (
            t!("login-title-epic"),
            EpicConnector::authorize_url(client_id),
            true,
        ),
        // Hidden: with a session the user sees nothing. The quiet request is
        // the same page, and it never shows itself.
        WindowRequest::SteamFamily { .. } => {
            (t!("login-title-steam"), FAMILY_PAGE.to_owned(), false)
        }
        WindowRequest::ForgetSteam => ("Steam".to_owned(), "about:blank".to_owned(), false),
    };

    let event_loop = EventLoopBuilder::<Message>::with_user_event().build();
    let window = WindowBuilder::new()
        .with_title(title)
        .with_inner_size(LogicalSize::new(520.0, 740.0))
        .with_visible(visible)
        .build(&event_loop)
        .map_err(|e| e.to_string())?;

    // The cookies live in this folder, thus the session of a store is still
    // there at the next synchronisation.
    let mut context = WebContext::new(Some(webview_dir.to_path_buf()));
    let mut builder = WebViewBuilder::new_with_web_context(&mut context).with_url(url);

    let on_navigation = event_loop.create_proxy();
    let on_load = event_loop.create_proxy();
    builder = match &request {
        // GOG ends with a redirect that carries the code in its address, thus
        // to look at the addresses is enough and no page is read.
        WindowRequest::Gog { .. } => builder.with_navigation_handler(move |url| {
            match GogConnector::code_from_redirect(&url) {
                Some(code) => {
                    send(&on_navigation, Message::Done(WindowOutcome::Code { code }));
                    // The destination page does not need to load: the only
                    // data that it had was the code in its address.
                    false
                }
                None => true,
            }
        }),
        WindowRequest::Epic { .. } | WindowRequest::SteamFamily { .. } => builder
            .with_on_page_load_handler(move |event, url| {
                if matches!(event, PageLoadEvent::Finished) {
                    send(&on_load, Message::Loaded(url));
                }
            }),
        WindowRequest::ForgetSteam => builder,
    };

    if matches!(request, WindowRequest::SteamFamily { .. }) {
        let proxy = event_loop.create_proxy();
        builder = builder.with_document_title_changed_handler(move |title| {
            send(&proxy, Message::Title(title));
        });
    }

    #[cfg(target_os = "linux")]
    let webview = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        let vbox = window
            .default_vbox()
            .ok_or_else(|| t!("login-no-webview-place"))?;
        builder.build_gtk(vbox).map_err(|e| e.to_string())?
    };
    #[cfg(not(target_os = "linux"))]
    let webview = builder.build(&window).map_err(|e| e.to_string())?;

    let proxy = event_loop.create_proxy();
    let mut timer = 0;
    let mut step = steam::Step::Waiting;
    if matches!(request, WindowRequest::SteamFamily { .. }) {
        start_timer(proxy.clone(), timer);
    }
    let mut shown = visible;
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::NewEvents(StartCause::Init) if request == WindowRequest::ForgetSteam => {
                finish(forget_steam(&webview));
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested | WindowEvent::Destroyed,
                ..
            } => finish(WindowOutcome::Closed),
            Event::UserEvent(Message::Done(outcome)) => finish(outcome),
            Event::UserEvent(Message::HiddenLimit(id)) if !shown && timer == id => {
                finish(WindowOutcome::TimedOut)
            }
            Event::UserEvent(Message::Loaded(url)) => match &request {
                WindowRequest::Epic { .. } if EpicConnector::is_authorization_page(&url) => {
                    let answer = proxy.clone();
                    if webview
                        .evaluate_script_with_callback(READ_BODY, move |result| {
                            send(&answer, Message::Body(result));
                        })
                        .is_err()
                    {
                        finish(WindowOutcome::Unreadable);
                    }
                }
                WindowRequest::SteamFamily { quiet, .. } if step == steam::Step::Waiting => {
                    match store_page(&url) {
                        Some(StorePage::SignIn) if *quiet => finish(WindowOutcome::SignedOut),
                        Some(StorePage::SignIn) if !shown => {
                            shown = true;
                            window.set_visible(true);
                            window.set_focus();
                        }
                        Some(StorePage::Home) if shown => {
                            if webview.load_url(FAMILY_PAGE).is_err() {
                                finish(WindowOutcome::Unreadable);
                            }
                        }
                        Some(StorePage::Family) => {
                            if shown {
                                window.set_visible(false);
                                shown = false;
                                timer += 1;
                                start_timer(proxy.clone(), timer);
                            }
                            if let Err(outcome) = step.start(&webview, &proxy) {
                                finish(outcome);
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            },
            Event::UserEvent(Message::Title(title)) => {
                if let Err(outcome) = step.ready(&webview, &proxy, &title) {
                    finish(outcome);
                }
            }
            Event::UserEvent(Message::Body(result)) => match &request {
                WindowRequest::Epic { .. } => finish(match code_from_eval(&result) {
                    Some(code) => WindowOutcome::Code { code },
                    None => WindowOutcome::Unreadable,
                }),
                WindowRequest::SteamFamily { steam_id, .. } => {
                    match step.advance(&webview, *steam_id, &result) {
                        Ok(Some(library)) => finish(WindowOutcome::Family { library }),
                        Ok(None) => {}
                        Err(outcome) => finish(outcome),
                    }
                }
                _ => {}
            },
            _ => {}
        }
    })
}

fn start_timer(proxy: EventLoopProxy<Message>, id: u32) {
    std::thread::spawn(move || {
        std::thread::sleep(HIDDEN_LIMIT);
        send(&proxy, Message::HiddenLimit(id));
    });
}

/// A message to the loop. If the loop is gone, the process ends and the
/// message does not matter.
fn send(proxy: &EventLoopProxy<Message>, message: Message) {
    let _ = proxy.send_event(message);
}

/// Removes the cookies of the Steam sites, and only those.
fn forget_steam(webview: &WebView) -> WindowOutcome {
    for site in STEAM_SITES {
        let cookies = match webview.cookies_for_url(site) {
            Ok(cookies) => cookies,
            Err(e) => {
                return WindowOutcome::Failed {
                    reason: t!("login-cookies-read-failed", error = e.to_string()),
                };
            }
        };
        for cookie in cookies {
            if let Err(e) = webview.delete_cookie(&cookie) {
                return WindowOutcome::Failed {
                    reason: t!("login-cookie-remove-failed", error = e.to_string()),
                };
            }
        }
    }
    WindowOutcome::Forgotten
}

/// Turns what the web view hands back into the code of Epic.
///
/// Two layers: the web view serialises the value of the script as JSON, and
/// inside travels the text of the page, which is the JSON of Epic. Unwrapping
/// the first one here is what lets the second one be read by the connector,
/// which is where it is tested.
fn code_from_eval(result: &str) -> Option<String> {
    let body: String = serde_json::from_str(result).ok()?;
    EpicConnector::code_from_body(&body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unwraps_the_two_layers_of_the_answer() {
        // The web view hands the text of the page over as a JSON string, and
        // inside travels the JSON of Epic with the code.
        let result = r#""{\"authorizationCode\":\"ABC123\",\"sid\":null}""#;
        assert_eq!(code_from_eval(result).as_deref(), Some("ABC123"));
    }

    #[test]
    fn a_page_that_cannot_be_read_is_not_a_code() {
        // Empty is what wry hands back when the script throws, and the login
        // page is what arrives if Epic ever stops redirecting.
        assert_eq!(code_from_eval(""), None);
        assert_eq!(code_from_eval("null"), None);
        assert_eq!(code_from_eval(r#""<html>Sign in</html>""#), None);
    }
}
