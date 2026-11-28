// Windows: no console in the release build.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use gamelibrarymanager_lib::login;

/// Turns off the DMA-BUF renderer of WebKitGTK before anything starts.
///
/// With the proprietary NVIDIA driver on Wayland, WebKitGTK 2.4x and 2.5x
/// negotiates buffers that the driver does not give, the compositor closes the
/// connection, and the window stops during the initialisation of GDK before
/// it shows anything:
///
/// ```text
/// Gdk-Message: Error 71 (Protocol error) dispatching to Wayland display.
/// ```
///
/// Only the login windows of the stores have a web view now, and each of them
/// is this program started again: thus the variable is set here, **before**
/// GTK initialises, and it applies to the binary that you distribute. A user
/// does not debug a login window that does not open, they remove the
/// application.
///
/// The value that comes from the environment stays: a user who wants the
/// renderer can ask for it with `WEBKIT_DISABLE_DMABUF_RENDERER=0`.
///
/// Examined on 2026-08-15 in KDE on Wayland with `webkit2gtk-4.1` 2.52.5 and an
/// NVIDIA RTX 5070 Ti. Without the variable, the binary stops with code 1 and
/// that message; with the variable, the window opens and the webview loads.
#[cfg(target_os = "linux")]
fn avoid_webkit_dmabuf() {
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        // SAFETY: this runs before any thread is created. `set_var` is unsafe
        // only if a different thread reads the environment at the same time, and
        // there is no such thread here.
        unsafe { std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1") };
    }
}

fn main() {
    #[cfg(target_os = "linux")]
    avoid_webkit_dmabuf();

    // A login window of a store is this same program with a flag. It has no
    // library and no interface: see `login/mod.rs`.
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some(login::WINDOW_FLAG) {
        login::window::run(&args[1..]);
    }

    gamelibrarymanager_lib::run()
}
