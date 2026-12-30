//! Opt-in read of Steam Family. Set STEAM_ID to the public ID of the
//! connected account. The application must already have a store session.
//! The child uses the usual web view. The test only prints a count.

use std::process::Command;

use gamelibrarymanager_lib::login::{
    WEBVIEW_DIR, WINDOW_FLAG, WindowOutcome, WindowRequest, parse_outcome,
};
use gamelibrarymanager_lib::ui::data_dir;

#[test]
#[ignore = "requires STEAM_ID, a desktop, a Steam store session and network access"]
fn real_steam_gives_the_family_of_the_user() {
    let steam_id = std::env::var("STEAM_ID")
        .expect("STEAM_ID")
        .parse()
        .expect("numeric Steam ID");
    let request = WindowRequest::SteamFamily {
        steam_id,
        quiet: true,
    };
    let output = Command::new(env!("CARGO_BIN_EXE_gamelibrarymanager"))
        .arg(WINDOW_FLAG)
        .args(request.args(&data_dir().join(WEBVIEW_DIR)))
        .output()
        .expect("run the store window");
    assert!(output.status.success());
    match parse_outcome(&String::from_utf8_lossy(&output.stdout)) {
        WindowOutcome::Family { library } => {
            assert!(library.steam_id == steam_id.to_string());
            println!("The family can lend {} games.", library.apps.len());
        }
        other => panic!("Steam Family did not answer: {other:?}"),
    }
}
