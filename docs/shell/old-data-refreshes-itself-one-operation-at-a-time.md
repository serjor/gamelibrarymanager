# 🎯 Old data refreshes itself, one operation at a time

## 💡 Convention

The user does not press buttons to keep the data current, and an old answer is
a false answer. Thus the window refreshes what is old, by itself, at the first
read and then each hour while it is open. The rules:

- **Each pass is its own use case, with its own turn of the guard.** The
  synchronisation, its matching, the prices and Luna run one after the other,
  in that order, and never two at a time. A synchronisation still asks for no
  price: a failure of ITAD comes after the stores are written and cannot stop
  them.
- **At most one automatic attempt for each period, counted from its start,
  also when it failed.** A day for the synchronisation and for Luna, twelve
  hours for the prices. The date of an account moves only on success, thus with
  no attempt rule a store that fails each day would synchronise each hour. The
  attempts live in memory: a new start of the application asks again.
- **No window opens by itself.** A synchronisation that started by itself reads
  the Steam family through a quiet window that never shows. An expired session
  ends the family stage with "sign in again", and the stores are already
  written. The button "Synchronise" keeps the sign in of today.
- **One switch.** "Synchronise and update the prices when they are old", in
  Utilities, on by default, in `preferences.json`. It covers the
  synchronisation and the prices, not Luna, which was automatic before it.
- **The strip says why.** "Started by itself: the library was 26 hours old".

The rule of what is due is pure: `view::freshness::due`. The window holds the
attempts and starts the first operation that is due; when the read after it
ends, it asks again.

## 🏆 Benefits

- **The data is current with no discipline.** The answer of the home is as
  young as the last start of the application.
- **The guard stays the one rule.** A press of "Synchronise" during an
  automatic synchronisation is told "busy", as for any other.
- **A store that fails does not spend a quota each hour.**

## 👀 Examples

### ✅ Good

```rust
let sync = input.auto_sync && library_old && free(input.last_sync_attempt, AUTO_SYNC_AFTER);
let prices = !sync && input.auto_sync && input.has_itad && input.has_price_targets
    && prices_old && free(input.last_prices_attempt, AUTO_PRICES_AFTER);
```

### ❌ Bad

```rust
// The prices inside the synchronisation, and a timer that runs whatever the
// last attempt did.
async fn sync_now(state: &AppState) -> Result<SyncReport, AppError> {
    let report = sync::sync_all(state, &progress, &tokens).await?;
    prices::refresh(state, &progress).await?;
    Ok(report)
}
```

A failure of ITAD now fails the synchronisation, and a timer of one hour with
a store that fails each day synchronises each hour.

## 🧐 Real world examples

- [`app/src/view/freshness.rs`](../../app/src/view/freshness.rs) — `due`
  (line 254), `CHECK_EVERY` (line 31), and the tests
  `a_failed_attempt_is_not_repeated_for_a_day` (line 511) and
  `prices_wait_for_the_synchronisation_and_its_matching` (line 527).
- [`app/src/ui/data.rs`](../../app/src/ui/data.rs) — `Data::start_if_stale`
  (line 637), `synchronise_by_itself` (line 382) and `refresh_prices_now`
  (line 475).
- [`app/src/ui/app.rs`](../../app/src/ui/app.rs) — the timer of one hour
  (line 234) and `check_stale` (line 289).
- [`app/src/commands/mod.rs`](../../app/src/commands/mod.rs) — `SignIn`
  (line 218) and `sync_now` (line 230).
- [`app/src/login/window.rs`](../../app/src/login/window.rs) — the quiet
  request ends with `signed_out` (line 222) and never shows the window.
- [`app/tests/one_operation.rs`](../../app/tests/one_operation.rs) —
  `an_automatic_synchronisation_and_the_button_get_busy_and_not_two_runs`
  (line 146).

## 🔗 Related agreements

- [A long operation takes a guard, and the guard clears the cancel flag](one-long-operation-at-a-time.md)
  — each automatic pass takes it as the button does.
- [A login window runs in a process of its own](login-windows-run-in-their-own-process.md)
  — the quiet window is one more request of the same process.
- [A use case runs on Tokio, and its result comes back to the window thread](use-cases-run-on-tokio.md)
  — the timer waits on GPUI; the use cases go through `backend::run`.
- [Every answer shows the age of its data](../ui/every-answer-shows-the-age-of-its-data.md)
- [`AGENTS.md`](../../AGENTS.md) — the index of all of the conventions.
