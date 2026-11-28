# 🎯 What the web view needs from the environment goes in `main.rs`, not in a script

## 💡 Convention

GPUI draws the interface, and GPUI has no web view. The only web view of the
application is the login window of a store, and a login window is this same
program started again with `--login-window`.

When that web view needs an environment variable to operate on a platform, the
variable goes in [`app/src/main.rs`](../../app/src/main.rs), in the first lines
of `main()`: **before the program selects between the application and the
login window, and before GTK initialises**. Not in a start script, not in a
`Makefile`, not in the shell profile of the programmer.

Three more rules make sure that this does not become a place for everything:

- **Behind a `#[cfg(target_os = ...)]`.** A repair for Linux does not run on
  Windows or on macOS, where the web view engine is different.
- **Keep what comes from the environment.** Examine with `var_os` before you
  write, so that a user who wants the initial behaviour can ask for it with no
  new compile.
- **Record the date, the version and the symptom**, as with the unofficial
  endpoints. These repairs exist because of a defect of one engine with one
  driver: they are debt with an expiry date, and with no symptom written nobody
  will ever know whether you can remove them.

## 🏆 Benefits

- **It applies also to the packaged application.** A repair in a development
  script corrects only the machine of the programmer. The user who downloads the
  binary finds a login window that does not open, and a user does not debug a
  window that does not open: they remove the application.
- **One place applies to the two processes.** The application starts the login
  window as a child process, and a child gets the environment of its parent.
  The login window also goes through the same `main()`. Thus the variable is
  set in each of the two ways.
- **There is nothing to remember.** No variable in the profile, and no `README`
  with a "if you use Wayland, run this and not that".
- **The reason lives beside the code.** On the day that WebKitGTK corrects the
  defect, the comment says what to test to know whether the repair is
  unnecessary.
- **It is portable with no dependency.** A variable prefix before a command is
  not valid syntax in `cmd.exe`, thus a start script that has it does not
  operate on Windows.

## 👀 Examples

### ✅ Good

```rust
/// Examined on 2026-08-15 in KDE on Wayland with `webkit2gtk-4.1` 2.52.5 and an
/// NVIDIA RTX 5070 Ti. Without the variable, the binary stops with code 1 and
/// `Gdk-Message: Error 71 (Protocol error)`; with the variable, the window
/// opens.
#[cfg(target_os = "linux")]
fn avoid_webkit_dmabuf() {
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        unsafe { std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1") };
    }
}

fn main() {
    #[cfg(target_os = "linux")]
    avoid_webkit_dmabuf();

    // A login window of a store is this same program with a flag.
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some(login::WINDOW_FLAG) {
        login::window::run(&args[1..]);
    }

    gamelibrarymanager_lib::run()
}
```

### ❌ Bad

```sh
# run.sh, the script that the programmer starts the application with
WEBKIT_DISABLE_DMABUF_RENDERER=1 cargo run -p gamelibrarymanager
```

It corrects exactly one machine: the machine of the person who wrote it. The
binary that you distribute does not go through that script, thus the user with an
NVIDIA card on Wayland clicks "Connect GOG" and sees no login window, with no
message in any window. And the prefix does not operate on Windows, thus the
repair for one system breaks the start on another.

```rust
// The variable is set after the branch. The login window process does not get
// to this line when a person starts it by hand, and the reason for the order
// is in no comment.
if args.first().map(String::as_str) == Some(login::WINDOW_FLAG) {
    login::window::run(&args[1..]);
}
#[cfg(target_os = "linux")]
avoid_webkit_dmabuf();
```

## 🧐 Real world examples

- [`app/src/main.rs`](../../app/src/main.rs) turns off the DMA-BUF
  renderer of WebKitGTK before the start, only on Linux and only if the
  environment does not say something different, with the exact symptom and the
  date of the examination. The examination of 2026-08-15 was made when Tauri
  drew all of the interface in a web view. The engine of the login window is
  the same WebKitGTK, thus the repair stays.
- [`app/src/login/mod.rs`](../../app/src/login/mod.rs) — `open_window` starts
  the login window with `std::env::current_exe()` and `WINDOW_FLAG`.

## 🔗 Related agreements

- [Verify the unofficial endpoints before you write the connector](../connectors/verify-unofficial-endpoints.md)
  — the practice of a dated record comes from there: it is the same class of
  debt, on something that this project does not control and that will change.
- [A login window runs in a process of its own](login-windows-run-in-their-own-process.md)
  — why the web view is a second start of this program.
- [A test asserts on the structure, not on what it looks like](../testing/assert-on-the-structure.md)
  — this repair was selected with a comparison of the binary with the variable
  and without it, and not with an assumption about the cause.
