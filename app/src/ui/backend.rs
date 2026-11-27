//! The way from the interface to the use cases.
//!
//! GPUI has an executor of its own, for the window. The use cases need Tokio:
//! `reqwest` and `sqlx` run on it. Thus the application keeps one Tokio
//! runtime, a use case runs there, and its result comes back to the entity
//! that asked, on the thread of the window. No screen talks to Tokio itself.

use std::future::Future;
use std::sync::Arc;

use gpui::{App, Context, Global};

use crate::state::AppState;
use crate::sync::SyncProgress;

/// What every screen reaches the use cases through.
#[derive(Clone)]
pub struct Backend {
    pub state: Arc<AppState>,
    /// The runtime itself and not a handle: it must live as long as the
    /// application does.
    runtime: Arc<tokio::runtime::Runtime>,
}

impl Global for Backend {}

impl Backend {
    pub fn new(state: Arc<AppState>, runtime: Arc<tokio::runtime::Runtime>) -> Self {
        Self { state, runtime }
    }

    pub fn state(cx: &App) -> Arc<AppState> {
        cx.global::<Backend>().state.clone()
    }

    pub fn runtime(cx: &App) -> tokio::runtime::Handle {
        cx.global::<Backend>().runtime.handle().clone()
    }
}

/// Runs a use case on Tokio, and gives its result to the entity when it ends.
///
/// If the entity is gone when the result comes — the screen closed — the
/// result is dropped. The use case itself still runs to its end: a save that
/// started must not stop because the panel that asked for it closed.
pub fn run<V, T, Fut>(
    cx: &mut Context<V>,
    work: impl FnOnce(Arc<AppState>) -> Fut,
    done: impl FnOnce(&mut V, T, &mut Context<V>) + 'static,
) where
    V: 'static,
    T: Send + 'static,
    Fut: Future<Output = T> + Send + 'static,
{
    let backend = cx.global::<Backend>().clone();
    let task = backend.runtime.spawn(work(backend.state));
    cx.spawn(async move |this, cx| {
        if let Ok(value) = task.await {
            let _ = this.update(cx, |view, cx| done(view, value, cx));
        }
    })
    .detach();
}

/// As [`run`], for a long operation that reports progress: `progress` runs on
/// the thread of the window for each step.
pub fn run_with_progress<V, T, Fut>(
    cx: &mut Context<V>,
    work: impl FnOnce(Arc<AppState>, ProgressSender) -> Fut,
    progress: impl Fn(&mut V, SyncProgress, &mut Context<V>) + 'static,
    done: impl FnOnce(&mut V, T, &mut Context<V>) + 'static,
) where
    V: 'static,
    T: Send + 'static,
    Fut: Future<Output = T> + Send + 'static,
{
    let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel::<SyncProgress>();
    cx.spawn(async move |this, cx| {
        // The loop ends when the use case drops its sender.
        while let Some(step) = receiver.recv().await {
            if this
                .update(cx, |view, cx| progress(view, step, cx))
                .is_err()
            {
                break;
            }
        }
    })
    .detach();
    run(cx, |state| work(state, ProgressSender(sender)), done);
}

/// Sends the steps of a long operation to the window.
#[derive(Clone)]
pub struct ProgressSender(tokio::sync::mpsc::UnboundedSender<SyncProgress>);

impl ProgressSender {
    /// If the window is no longer there, the step goes to nobody: that is not
    /// a reason to stop an operation that continues correctly.
    pub fn send(&self, progress: SyncProgress) {
        let _ = self.0.send(progress);
    }
}
