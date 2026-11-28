# 🎯 A use case runs on Tokio, and its result comes back to the window thread

## 💡 Convention

The application has two executors. GPUI has an executor of its own, and it
drives the window. The use cases need Tokio, because `reqwest` and `sqlx` run
on it. Thus the application keeps **one** Tokio runtime, in
`ui::backend::Backend`, and there is **one** way from a screen to a use case:
[`backend::run`](../../app/src/ui/backend.rs).

`backend::run` does three things:

1. It starts the use case on the Tokio runtime.
2. It waits for the result on the executor of GPUI.
3. It gives the result to the entity that asked, on the thread of the window.

Four rules follow:

- **No screen calls Tokio.** A screen does not call `tokio::spawn`, it does not
  keep a handle of the runtime, and it does not make a runtime. It calls
  `backend::run`, or it asks `ui::data::Data`, which calls `backend::run`.
- **Never block the thread of the window.** No `block_on`, no request and no
  query in a `render` or in a handler of an event. The window draws on that
  thread: while it waits, the window does not draw and does not answer.
- **Work for a processor goes to `spawn_blocking`.** The decode of a cover is
  not a wait. It does not go on the threads that serve the requests.
- **The use case does not know the window.** A use case is a plain
  `async fn(&AppState, …)` in `app/src/commands/` or `app/src/login/`. A long
  one gets a function for its progress. It gets no context of GPUI.

There is one result that you must know. **A dropped entity does not stop the
use case.** If the screen closed when the result comes, the result goes to
nobody, and the use case still runs to its end on Tokio. That is deliberate: a
save that started must not stop because the panel that asked for it closed.

The one exception to "no `block_on`" is the start of the application, in
`ui::run`: the library opens before the window exists, and there is no window
to hold.

A timer is not a use case. The automatic start of plan 0012 asks each hour
whether something is old: the wait is `cx.background_executor().timer` on the
executor of GPUI, and what it starts still goes through `backend::run`. A
`tokio::time::sleep` in a screen would be a call to Tokio from the window.

## 🏆 Benefits

- **The window answers while the network does not.** A synchronisation takes
  minutes, and the strip of activity shows each step, because no step runs on
  the thread that draws.
- **A wrong executor is not a mistake that a screen can make.** `reqwest` on
  the executor of GPUI stops with "there is no reactor running". One function
  that selects the executor removes that defect from thirty call sites.
- **The use cases are tested with no window.** The integration tests in
  `app/tests/` call the same functions with `#[tokio::test]`, a real database
  and a pretend server.
- **The state changes in one thread.** `done` runs on the thread of the window
  with `&mut` access to the entity. No lock protects the data of a screen,
  because no second thread reads it.

## 👀 Examples

### ✅ Good

The bridge, complete:

```rust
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
```

A caller. The work is a use case, and `done` only changes the entity:

```rust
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
```

A cover: the request on Tokio, and the decode on a blocking thread:

```rust
let task = Backend::runtime(cx).spawn(async move {
    let _permit = limit.acquire_owned().await.ok()?;
    let bytes = fetch(&http, &address, file).await?;
    // The decode is work for a processor, not a wait: it does not go on
    // the threads that serve the requests.
    tokio::task::spawn_blocking(move || decode(&bytes))
        .await
        .ok()?
});
```

### ❌ Bad

```rust
// A query in a handler of a click. The window does not draw until SQLite
// answers, and with a synchronisation in progress that can be seconds.
.on_click(cx.listener(|this, _, _, cx| {
    let rows = Backend::runtime(cx).block_on(commands::library(&Backend::state(cx)));
    this.rows = rows.unwrap_or_default();
}))
```

```rust
// A use case on the executor of GPUI. `reqwest` finds no Tokio reactor there,
// and the task stops with a panic the first time that it runs.
cx.background_spawn(async move { commands::sync_now(&state, &report).await })
```

```rust
// A screen with a runtime of its own. Now there are two pools of threads, and
// the HTTP clients of `AppState` belong to the other one.
let runtime = tokio::runtime::Runtime::new()?;
```

```rust
// A use case that takes the window. You cannot test it without GPUI, and it
// decides what the screen shows.
pub async fn sync_now(state: &AppState, cx: &mut AsyncApp) -> Result<SyncReport, AppError>
```

## 🧐 Real world examples

- [`app/src/ui/backend.rs`](../../app/src/ui/backend.rs) — `Backend`, `run`,
  and `run_with_progress`, which brings each step of a long operation to the
  thread of the window through a channel.
- [`app/src/ui/data.rs`](../../app/src/ui/data.rs) — `Data::load` reads
  everything with one `backend::run`, and `synchronise`, `match_identities`
  and `refresh_prices` use `run_with_progress`.
- [`app/src/ui/mod.rs`](../../app/src/ui/mod.rs) — `run` makes the runtime,
  opens the library with the one `block_on` outside the tests, and gives the
  two to `Backend::new`.
- [`app/src/ui/artwork.rs`](../../app/src/ui/artwork.rs) — `art` starts the
  request on `Backend::runtime(cx)` and decodes with `spawn_blocking`.
- [`app/src/commands/mod.rs`](../../app/src/commands/mod.rs) — the use cases
  are plain `async fn(&AppState, …)`, and `ProgressFn` is all that a long one
  knows about the interface.
- [`app/src/ui/app.rs`](../../app/src/ui/app.rs) — the timer of the
  automatic start (line 234) waits on the executor of GPUI, and `check_stale`
  (line 289) calls `Data::start_if_stale`, which starts the use cases with
  `backend::run`.
- [`app/tests/sync.rs`](../../app/tests/sync.rs) — a use case with no window.

## 🔗 Related agreements

- [A long operation takes a guard, and the guard clears the cancel flag](one-long-operation-at-a-time.md)
  — what protects the state when a use case continues after its screen closed.
- [A long pass saves as it goes, and a provider that cuts it off is a result](long-passes-save-in-batches.md)
  — what a long use case does while it runs on Tokio.
- [A test asserts on the structure, not on what it looks like](../testing/assert-on-the-structure.md)
  — why the rules of a screen are tested with no window.
- [`AGENTS.md`](../../AGENTS.md) — the index of all of the conventions.
