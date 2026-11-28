# 🎯 A long operation takes a guard, and the guard clears the cancel flag

## 💡 Convention

This application has three long commands: the synchronisation, the prices and
the matching. All three walk over hundreds of items, all three take minutes, and
all three read one cancel flag to know when the user asked them to stop.

Two rules, and they are one rule seen from two sides:

1. **A long command takes the right to run before it starts.** The right is one
   for the whole application. A command that does not get it stops immediately
   with `AppError::Busy` and tells the user that something else runs. It does
   not wait in a queue: a button that answers minutes later reads as an
   application that stopped.
2. **The guard clears the cancel flag, and the command does not.** The command
   holds the guard to its last line, and the guard clears the flag when it goes
   away.

The second rule is the one that is easy to get wrong. A command is a future, and
a future can be dropped where it waits: the runtime stops, a caller applies a
time limit, or a task is aborted. A command that clears the flag itself never
reaches that line, thus:

- the flag stays set, and the next operation stops at its first safe point with
  nobody who asked for it;
- the right stays taken, and no long operation runs again until the application
  restarts.

The interface does not drop the command. `backend::run` starts the use case on
the Tokio runtime, and a screen that closes — a dropped entity — only loses the
result: the use case runs to its end and the guard goes away there. Thus the
right stays taken while the work continues, which is correct, and the guard
still clears the flag in each of the two ends.

Do not put the rule in the interface. `ui::data::Data` keeps `busy` and the
buttons read it, but that is what the user sees, not what protects the state:
a use case that still runs after its screen closed, a keyboard, or a second
caller does not obey a button.

The automatic start of plan 0012 takes the guard as the button does: a
synchronisation, its matching, the prices and Luna that start by themselves are
the same use cases, one after the other, and a press of "Synchronise" while one
runs is told "busy". The question of the home and its price lookup take no
guard: a read of what is on screen and a question to ITAD that keeps nothing
are not long operations, and a synchronisation must not stop them.

## 🏆 Benefits

- A cancel reaches the operation that the user sees, because only one runs.
- A command that goes away in the middle of a synchronisation leaves the same
  state as a synchronisation that ended: no cancel, and the right free.
- The user reads "another long operation is in progress" instead of watching two
  operations cancel each other with no message.
- Two commands cannot write the same rows at the same time, which is what a
  synchronisation and a matching would do over `game_link`.

## 👀 Examples

### ✅ Good

The command takes the guard, and gives it no further thought:

```rust
pub async fn sync_now(
    state: &AppState,
    report: &ProgressFn,
    sign_in: SignIn,
) -> Result<SyncReport, AppError> {
    // The guard lives to the end of the command, and it is what clears the
    // cancel flag when the command goes away.
    let _guard = state.try_begin().ok_or(AppError::Busy)?;
    /* … the family stage with a window, or with the quiet window … */
}
```

The right is taken without a wait, and the flag is cleared in `Drop`:

```rust
pub fn try_begin(&self) -> Option<OperationGuard<'_>> {
    let right = self.operation.try_lock().ok()?;
    // The cancel of the operation before is not the cancel of this one.
    self.cancel_flag.store(false, Ordering::Relaxed);
    Some(OperationGuard { cancel_flag: &self.cancel_flag, _right: right })
}

impl Drop for OperationGuard<'_> {
    fn drop(&mut self) {
        self.cancel_flag.store(false, Ordering::Relaxed);
    }
}
```

### ❌ Bad

```rust
// The command clears the flag. A command that is dropped never gets here: the
// flag stays set, and the next operation stops at its first safe point.
state.begin_operation();
let report = sync::sync_all(&state, &progress).await;
state.end_operation();
report
```

```rust
// Nothing prevents the second operation. The two share the flag, thus the
// second clears the cancel of the first, and the first to end clears the flag
// under the other.
state.begin_operation();
```

```rust
// To wait for the right. The button of the user answers when the operation
// before it ends, which can be five minutes, and the strip says nothing.
let guard = state.operation.lock().await;
```

```rust
// To leave the rule in the interface alone. It is what the user sees, and it
// is not what keeps the state correct.
Button::new("synchronise", "Synchronise").disabled(data.busy.is_some())
```

## 🧐 Real world examples

- [`app/src/state.rs`](../../app/src/state.rs) — `try_begin`,
  `OperationGuard` and its `Drop`.
- [`app/src/commands/mod.rs`](../../app/src/commands/mod.rs) — the
  same one line in `sync_now`, `refresh_prices` and `resolve_identities`.
- [`app/src/login/mod.rs`](../../app/src/login/mod.rs) — the same line in
  `enable_steam_family` and `disable_steam_family`, and `WindowTokens` reads
  the cancel flag while the login window of Steam is open.
- [`app/src/ui/backend.rs`](../../app/src/ui/backend.rs) — `run` drops the
  result when the entity is gone, and not the use case.
- [`app/src/error.rs`](../../app/src/error.rs) — `AppError::Busy`,
  with the message that the user reads.
- [`app/tests/one_operation.rs`](../../app/tests/one_operation.rs) —
  a second operation gives `Busy`, and a command that is dropped where it waits
  leaves the flag clear and the right free.
  `an_automatic_synchronisation_and_the_button_get_busy_and_not_two_runs`
  (line 146) holds the guard and asks `sync_now` with each `SignIn`, and
  `a_price_lookup_does_not_take_the_guard` (line 113) asks the lookup with the
  guard held.

## 🔗 Related agreements

- [A long pass saves as it goes, and a provider that cuts it off is a result](long-passes-save-in-batches.md)
  — what the operation does while it holds the guard, and why a cancel is cheap.
- [A use case runs on Tokio, and its result comes back to the window thread](use-cases-run-on-tokio.md)
  — why a screen that closes does not stop the use case.
- [Every store connector has a switch of its own](../connectors/switch-per-connector.md)
  — the same idea for a store: one part that stops does not stop the others.
