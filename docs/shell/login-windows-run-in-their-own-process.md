# 🎯 A login window runs in a process of its own

## 💡 Convention

GPUI draws the interface, and GPUI has no web view. Three flows need one: the
sign in of GOG, the sign in of Epic, and the session of the Steam store that
the family reads. Those three, and only those three, open a web view. The web
view lives in **a process of its own**: this same program started again with
`--login-window`.

Five rules give the process its limits:

1. **The process gets a request, and it knows nothing more.** The arguments
   are the language of the interface (`--language=es-ES`, first), the kind of
   the request and the folder of the web view. GOG and Epic also need the
   public client ID. Steam Family needs the public Steam ID to check the
   account before it asks the store for the family. No secret
   travels as an argument, because the system shows the arguments of a process
   to other programs.
2. **The process has no library and no store of secrets.** It does not open
   `library.db`, it does not open the keyring, and it has no `AppState`. A
   remote page that finds a defect in the web view finds a process with
   nothing in it.
3. **The process answers one line, and it ends.** The line is one
   `WindowOutcome` as JSON on the standard output. The application reads the
   last line that is an outcome, because the web view can write lines of its
   own on the same output.
4. **A process that stops with no answer is a failure, and not a cancel.** The
   user did not close anything. The message says that the window stopped.
5. **A window with nobody who waits for it does not stay on the screen.** A
   cancel stops the process, and the process also stops when the future that
   waits for it is dropped.

Steam Family has two requests. The button "Synchronise" and the family
switch use `steam-family`. It shows the sign in only if the store asks for
one. An automatic synchronisation uses `steam-family-quiet`. It answers
`signed_out` if the store asks for a sign in. The user can then press
"Synchronise" to sign in. Both requests return the family and its lendable
games on success. No store token crosses the process boundary.

The cookies of the web view live in `webview/` inside the data directory. Thus
the session of the Steam store is still there at the next synchronisation. Rust
does not read the cookies. The one operation on them is to remove the cookies
of the Steam sites, and the window process does it.

Do not put the web view inside the window of the application. The web view
brings its toolkit and its event loop with it — GTK on Linux — and GPUI has an
event loop of its own. Two event loops do not live together in one thread. Two
processes do.

## 🏆 Benefits

- **The remote page is one more step away from the data.** Between the page of
  a store and the library there is a process boundary, and not only a rule
  that the code promises to obey.
- **The interface does not carry a browser engine.** Only a user who connects
  GOG, Epic or the Steam family starts one, and only while the window is open.
- **A web view that stops does not stop the application.** The use case reads
  "the login window stopped and gave no answer", and the library stays on the
  screen.
- **The answer has a closed list of forms.** `WindowOutcome` is an `enum`, thus
  the compiler makes the use case decide what each end means.
- **The code and the family data stay out of logs.** The `Debug` of
  `WindowOutcome` prints `Code(…)` and `Family(…)`, and a test examines it.

## 👀 Examples

### ✅ Good

`main` selects the process before the library opens:

```rust
let args: Vec<String> = std::env::args().skip(1).collect();
if args.first().map(String::as_str) == Some(login::WINDOW_FLAG) {
    login::window::run(&args[1..]);
}

gamelibrarymanager_lib::run()
```

The application starts the window, with no input and with a stop on drop:

```rust
let mut child = tokio::process::Command::new(program)
    .arg(WINDOW_FLAG)
    .args(request.args(&webview_dir))
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .kill_on_drop(true)
    .spawn()
    .map_err(|e| AppError::Message(format!("could not open the login window: {e}")))?;
```

The answer is the last line that is an outcome, and no answer is a failure:

```rust
pub fn parse_outcome(output: &str) -> WindowOutcome {
    output
        .lines()
        .rev()
        .find_map(|line| serde_json::from_str::<WindowOutcome>(line.trim()).ok())
        .unwrap_or_else(|| WindowOutcome::Failed {
            reason: "the login window stopped and gave no answer".to_owned(),
        })
}
```

### ❌ Bad

```rust
// The web view as a child of the window of the application. On Linux this
// needs GTK and its event loop in the thread where GPUI runs its own loop.
let webview = WebViewBuilder::new().with_url(url).build_as_child(&gpui_window)?;
```

```rust
// The client secret as an argument. Each program of the system can read the
// arguments of a process.
Self::Gog { client_id, client_secret } => vec!["gog".to_owned(), dir, client_id, client_secret],
```

```rust
// The window process opens the library "to write the account itself". Now the
// page of a store shares a process with all of the data of the user.
let db = Database::open(&data_dir.join("library.db")).await?;
```

```rust
// No answer is read as a cancel. A web view that stops looks the same as a
// user who closed the window, and nobody learns that something broke.
.unwrap_or(WindowOutcome::Closed)
```

## 🧐 Real world examples

- [`app/src/main.rs`](../../app/src/main.rs) — the branch on
  `login::WINDOW_FLAG`, before `gamelibrarymanager_lib::run()`.
- [`app/src/login/mod.rs`](../../app/src/login/mod.rs) — `WindowRequest` with
  `args` and `parse`, `WindowOutcome` with its `Debug`, `parse_outcome`, and
  `open_window`, which looks at the cancel flag each 250 ms. The tests at the
  end examine each of them, and none of them opens a window.
- [`app/src/login/window.rs`](../../app/src/login/window.rs) — `run` and
  `finish`, the `WebContext` on the folder of the web view, and `forget_steam`,
  which removes the cookies of the Steam sites and no other cookie. The quiet
  request answers `signed_out` (line 207) and never calls `set_visible`.
- [`app/src/login/mod.rs`](../../app/src/login/mod.rs) — `FamilyWindow`, and
  `family_from_outcome` with the reason of `SignedOut` (line 367). See the test
  `a_signed_out_quiet_window_is_a_reason_and_not_a_window`.
- [`app/Cargo.toml`](../../app/Cargo.toml) — `wry` and `tao` are dependencies
  of the application crate only. No crate under `crates/` has them.
- The plan `.agents/plans/0011-gpui-migration/plan.html` records the three
  alternatives that were refused: the system browser with a code that the user
  pastes, the removal of GOG, Epic and the Steam family, and a web view inside
  the window of GPUI.

## 🔗 Related agreements

- [A store script runs on one page and only transfers data](scripts-in-a-login-window.md)
  — what the window can do on the page of a store.
- [What the web view needs from the environment goes in `main.rs`](prepare-the-webview-before-gtk-starts.md)
  — why the variable of WebKitGTK is set before the branch.
- [No store credential goes inside the binary](../connectors/credentials-outside-the-binary.md)
  — the password of a store never comes through this program.
- [A long operation takes a guard, and the guard clears the cancel flag](one-long-operation-at-a-time.md)
  — the cancel flag that `open_window` reads for the Steam family.
