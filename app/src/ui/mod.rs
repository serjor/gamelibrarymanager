//! The interface, drawn with GPUI.

pub mod app;
pub mod artwork;
pub mod backend;
pub mod data;
#[cfg(test)]
mod e2e;
pub mod fonts;
pub mod game;
pub mod kit;
pub mod language;
pub mod links;
pub mod screens;
#[cfg(test)]
pub mod testing;
pub mod theme;

use std::path::PathBuf;
use std::sync::Arc;

use gpui::{
    App, AppContext, Application, Bounds, KeyBinding, TitlebarOptions, WindowBounds, WindowOptions,
    px, size,
};
use storage::Database;

use crate::state::{AppState, SERVICE};
use app::{AppView, Escape, FocusNext, FocusPrevious, FocusQuestion};
use backend::Backend;
use theme::{Mode, Theme};

/// The directory that holds `library.db`, the encrypted store, the skins and
/// the folder of the web view.
///
/// It is the directory that the application used until version 0.14.0 — the
/// data folder of the system and the identifier of the application — so that
/// a user who updates finds their library where it was.
pub fn data_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(SERVICE)
}

/// The keys of the application. The end-to-end tests bind the same keys.
pub(crate) fn bind_keys(cx: &mut App) {
    kit::text_input::bind_keys(cx);
    screens::library::bind_keys(cx);
    screens::ask::bind_keys(cx);
    cx.bind_keys([
        KeyBinding::new("escape", Escape, None),
        KeyBinding::new("secondary-l", FocusQuestion, None),
        KeyBinding::new("tab", FocusNext, None),
        KeyBinding::new("shift-tab", FocusPrevious, None),
    ]);
}

/// Starts the application. The interface only controls the use cases: the
/// logic lives in the domain and adapter crates, never here.
pub fn run() {
    let dir = data_dir();
    if let Err(error) = std::fs::create_dir_all(&dir) {
        eprintln!("cannot make the data directory {}: {error}", dir.display());
        std::process::exit(1);
    }

    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => Arc::new(runtime),
        Err(error) => {
            eprintln!("cannot start the runtime: {error}");
            std::process::exit(1);
        }
    };
    let db = match runtime.block_on(Database::open(&dir.join("library.db"))) {
        Ok(db) => db,
        Err(error) => {
            eprintln!("cannot open the library: {error}");
            std::process::exit(1);
        }
    };
    // `AppState::new` makes the HTTP clients, and they want the runtime.
    let state = {
        let _inside = runtime.enter();
        Arc::new(AppState::new(db, dir.join("secrets.bin")))
    };

    Application::new().run(move |cx: &mut App| {
        if let Err(error) = fonts::register(cx) {
            eprintln!("the fonts of the application did not load: {error}");
        }
        bind_keys(cx);
        cx.set_global(Backend::new(state, runtime));
        cx.set_global(artwork::ArtStore::new());
        cx.set_global(Theme::standard(Mode::Light));

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1200.), px(800.)),
                cx,
            ))),
            window_min_size: Some(size(px(900.), px(600.))),
            titlebar: Some(TitlebarOptions {
                title: Some("Game Library Manager".into()),
                ..Default::default()
            }),
            app_id: Some(SERVICE.to_owned()),
            ..Default::default()
        };
        if let Err(error) =
            cx.open_window(options, |window, cx| cx.new(|cx| AppView::new(window, cx)))
        {
            eprintln!("the window did not open: {error}");
            cx.quit();
            return;
        }
        // One window: when it closes, the application ends.
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
    });
}
