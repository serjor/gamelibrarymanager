//! What a test of a screen needs before it draws: the tokens, and a way to
//! the use cases over a library that lives in memory.

use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{AnyWindowHandle, AppContext, TestAppContext};
use storage::Database;

use crate::state::AppState;
use crate::ui::backend::Backend;
use crate::ui::theme::{Mode, Theme};

/// Sets the globals that the screens read. The folder that comes back holds
/// the data directory of the test: keep it for as long as the test runs.
pub fn init(cx: &mut TestAppContext) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("a temporary directory");
    let runtime = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("a runtime"),
    );
    let db = runtime
        .block_on(Database::open(&dir.path().join("library.db")))
        .expect("a library");
    let state = {
        let _inside = runtime.enter();
        Arc::new(AppState::with_backend(
            db,
            dir.path().join("secrets.bin"),
            secrets::Backend::Passphrase,
        ))
    };
    runtime
        .block_on(state.unlock("a passphrase of the test"))
        .expect("the encrypted store opens");
    cx.update(|cx| {
        cx.set_global(Theme::standard(Mode::Light));
        cx.set_global(Backend::new(state, runtime));
    });
    dir
}

/// Lets the use cases that run on Tokio end, and their results reach the
/// window, until `done` says that the state is the one the test waits for.
///
/// It looks at the state and not at a clock: the limit is only there so that a
/// test that can never pass fails and does not hang.
pub fn wait_until(cx: &mut TestAppContext, mut done: impl FnMut(&mut TestAppContext) -> bool) {
    let started = Instant::now();
    loop {
        cx.run_until_parked();
        if done(cx) {
            return;
        }
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "the state that the test waits for did not come"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Draws the window one time. A panic in a `render` shows here.
pub fn draw(cx: &mut TestAppContext, window: AnyWindowHandle) {
    cx.update_window(window, |_, window, cx| {
        window.draw(cx).clear();
    })
    .expect("the window is open");
}
