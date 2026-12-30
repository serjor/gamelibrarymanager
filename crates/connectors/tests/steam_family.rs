//! Synthetic messages from webui/service_familygroups.proto. The library
//! contains three lendable games, one excluded game, a soundtrack and a
//! game that only the user owns. It uses both packed and unpacked owners.
//! Only the separate live test uses the real store.

use connectors::SteamConnector;
use connectors::steam::family::{
    FAMILY_PAGE, StorePage, group_request, library_request, parse_group, parse_shared_apps,
    store_page,
};
use domain::{StoreId, StoreSession};
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

const SHARED: &str = include_str!("fixtures/steam_family_shared_apps.b64");
const NAMES: &str = include_str!("fixtures/steam_family_player_summaries.json");
const USER: u64 = 76561197960287930;
const GROUP: u64 = 1234567890123456789;

fn connector(server: &MockServer) -> SteamConnector {
    SteamConnector::new(reqwest::Client::new()).with_bases(server.uri(), server.uri())
}

#[test]
fn the_family_page_is_separate_from_the_sign_in() {
    assert_eq!(store_page(FAMILY_PAGE), Some(StorePage::Family));
    assert_eq!(
        store_page(&format!("{FAMILY_PAGE}?l=english")),
        Some(StorePage::Family)
    );
    assert_eq!(
        store_page("https://store.steampowered.com/login/?redir=account"),
        Some(StorePage::SignIn)
    );
    assert_eq!(
        store_page("https://store.steampowered.com/"),
        Some(StorePage::Home)
    );
    for url in [
        "https://login.steampowered.com/jwt/refresh",
        "https://store.steampowered.com.evil.example/account/familymanagement/",
        "https://store.steampowered.com:444/account/familymanagement/",
        "https://store.steampowered.com/account/familymanagement/login/",
        "http://store.steampowered.com/account/familymanagement/",
    ] {
        assert_eq!(store_page(url), None);
    }
}

#[test]
fn the_two_requests_use_the_same_account_without_a_key_or_a_token() {
    // The first Steam ID is a varint. The second follows the fixed64
    // family ID and the language and is itself a fixed64.
    assert_eq!(
        group_request(USER),
        "https://store.steampowered.com/um/FamilyGroups/GetFamilyGroupForUser/?input_protobuf_encoded=CLqtgYCQgICIAQ%3D%3D"
    );
    assert_eq!(
        library_request(USER, GROUP),
        "https://store.steampowered.com/um/FamilyGroups/GetSharedLibraryApps/?input_protobuf_encoded=CRWB6X30ECIRKgdlbmdsaXNoQbpWAAABABAB"
    );
}

#[test]
fn only_an_explicit_answer_can_remove_a_family() {
    assert_eq!(parse_group("CJWCpu/HnoSREQ==").unwrap(), Some(GROUP));
    assert_eq!(parse_group("EAE=").unwrap(), None);
    for invalid in ["", "not base64", "CA==", "CAA=", "CAEQAQ=="] {
        assert!(parse_group(invalid).is_err());
    }
}

#[test]
fn an_empty_library_must_identify_the_account() {
    assert!(parse_shared_apps("EbpWAAABABAB", USER).unwrap().is_empty());
    assert!(parse_shared_apps(SHARED.trim(), USER + 1).is_err());
    for invalid in [
        "",
        "CgA=",
        "CgIIAQ==",
        "broken",
        &SHARED[..SHARED.len() - 5],
    ] {
        assert!(parse_shared_apps(invalid, USER).is_err());
    }
}

#[test]
fn the_family_reply_keeps_the_players_date_and_minutes() {
    let games = parse_shared_apps(SHARED.trim(), USER).unwrap();
    assert_eq!(games[0].last_played_at, Some(1_700_000_000));
    assert_eq!(games[0].playtime_minutes, Some(3120));
    assert_eq!(games[1].last_played_at, None);
    assert_eq!(games[1].playtime_minutes, None);
}

#[test]
fn only_games_that_others_can_lend_are_listed() {
    let apps = parse_shared_apps(SHARED.trim(), USER).expect("the games");
    let titles: Vec<&str> = apps.iter().map(|app| app.title.as_str()).collect();
    assert_eq!(
        titles,
        ["Hades", "Disco Elysium", "The Witcher 3: Wild Hunt"]
    );
}

#[test]
fn a_game_that_cannot_be_lent_never_becomes_a_mark() {
    let apps = parse_shared_apps(SHARED.trim(), USER).expect("the games");

    // `exclude_reason` 3: in the list, and nobody can lend it.
    assert!(apps.iter().all(|app| app.app_id != "271590"));
    // `app_type` 4: a soundtrack, not a game.
    assert!(apps.iter().all(|app| app.app_id != "1145350"));
    // Only the user owns it.
    assert!(apps.iter().all(|app| app.app_id != "105600"));
}

#[test]
fn the_user_is_not_an_owner_of_what_the_family_lends() {
    let apps = parse_shared_apps(SHARED.trim(), USER).expect("the games");

    let witcher = apps
        .iter()
        .find(|app| app.app_id == "292030")
        .expect("a game that another member also owns");
    let owners: Vec<&str> = witcher
        .owners
        .iter()
        .map(|owner| owner.steam_id.as_str())
        .collect();
    assert_eq!(owners, ["76561190000000002"]);

    let disco = apps
        .iter()
        .find(|app| app.app_id == "632470")
        .expect("disco");
    assert_eq!(disco.owners.len(), 2);
}

#[tokio::test]
async fn the_names_of_the_members_come_with_the_key() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/ISteamUser/GetPlayerSummaries/v2/"))
        .and(query_param("key", "TEST_API_KEY"))
        .and(query_param(
            "steamids",
            "76561190000000001,76561190000000002",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_raw(NAMES, "application/json"))
        .expect(1)
        .mount(&server)
        .await;

    let session = StoreSession {
        store: StoreId::Steam,
        account_ref: USER.to_string(),
        display_name: None,
        credential: r#"{"api_key":"TEST_API_KEY"}"#.to_owned(),
        expires_at: None,
    };
    let names = connector(&server)
        .player_names(
            &session,
            &[
                "76561190000000001".to_owned(),
                "76561190000000002".to_owned(),
            ],
        )
        .await
        .expect("the names");

    assert_eq!(
        names.get("76561190000000001").map(String::as_str),
        Some("Ana")
    );
    assert_eq!(
        names.get("76561190000000002").map(String::as_str),
        Some("Luis")
    );
}
