//! End-to-end tests: the whole window, with clicks and keys, over a library on
//! disk. Each test is one use case as the user does it, from the first frame
//! to the row in the database. See `harness.rs` for what a test can do.
//!
//! They exist because a test of one screen does not see the window: the
//! modal of Utilities, the record sheet and the form of a wish put a list of
//! choices inside a deferred draw, and only a click in the whole window
//! showed the panic of GPUI.

mod harness;

use domain::{EntryKind, PlayStatus, StoreEntry, StoreEntryId, StoreId};
use gpui::TestAppContext;
use storage::repositories::{LibraryRepository, StoreEntryRepository, UserStateRepository};

use crate::i18n::LanguagePreference;
use crate::skin::ThemePreference;
use crate::ui::app::Tab;
use harness::{E2e, owned, steam_account, steam_library, wished};

/// The way out of the first screen: a wishlist by hand, with no store. It
/// goes to "On sale", where the form of a wish is.
fn start_local(e2e: &mut E2e) {
    e2e.click("start-local");
    assert_eq!(e2e.app(|view, _| view.tab()), Tab::OnSale);
}

fn status_of(e2e: &E2e, game: domain::GameId) -> Option<PlayStatus> {
    e2e.block_on(UserStateRepository(&e2e.db).find(game))
        .expect("the database answers")
        .and_then(|state| state.status)
}

#[gpui::test]
fn the_first_start_goes_to_each_place_of_the_rail(cx: &mut TestAppContext) {
    let mut e2e = E2e::start(cx, |_| async {});
    assert!(e2e.drew("start-local"), "an empty library shows the setup");
    start_local(&mut e2e);

    for (selector, tab) in [
        ("nav-What I have", Tab::Have),
        ("nav-On sale", Tab::OnSale),
        ("nav-Review", Tab::Review),
        ("nav-Do I have it?", Tab::Ask),
    ] {
        e2e.click(selector);
        assert_eq!(e2e.app(|view, _| view.tab()), tab, "{selector}");
    }
}

#[gpui::test]
fn each_list_of_choices_in_utilities_opens_and_takes_a_value(cx: &mut TestAppContext) {
    let mut e2e = E2e::start(cx, |_| async {});
    start_local(&mut e2e);

    e2e.click("open-utilities");
    assert!(e2e.app(|view, _| view.utilities_open()));

    // The theme: this click panicked in 0.16.0.
    e2e.choose("theme-trigger", "theme-option-dark");
    assert_eq!(
        e2e.app(|view, _| view.preferences().theme),
        ThemePreference::Dark
    );

    // A skin, and Default again.
    e2e.choose("skin-trigger", "skin-option-builtin:arcade");
    assert_eq!(
        e2e.app(|view, _| view.preferences().skin.clone()),
        "builtin:arcade"
    );
    e2e.choose("skin-trigger", "skin-option-default");
    assert_eq!(
        e2e.app(|view, _| view.preferences().skin.clone()),
        "default"
    );

    // The country of Luna opens and closes. A choice would read Luna on the
    // network, which a test does not do.
    e2e.click("luna-country-trigger");
    assert!(e2e.drew("luna-country-list"));
    e2e.click("luna-country-trigger");

    // Three ways out: the button, Escape and the scrim.
    e2e.click("close-utilities");
    assert!(!e2e.app(|view, _| view.utilities_open()));
    e2e.click("open-utilities");
    e2e.press("escape");
    assert!(!e2e.app(|view, _| view.utilities_open()));
    e2e.click("open-utilities");
    e2e.click_corner();
    assert!(!e2e.app(|view, _| view.utilities_open()));

    // The choice is kept for the next start.
    let kept = e2e.app(|_, cx| {
        let dir = crate::ui::backend::Backend::state(cx)
            .data_dir()
            .to_path_buf();
        crate::skin::Preferences::load(&dir)
    });
    assert_eq!(kept.theme, ThemePreference::Dark);
}

#[gpui::test]
fn a_wish_by_hand_is_added_and_its_record_keeps_a_status(cx: &mut TestAppContext) {
    let mut e2e = E2e::start(cx, |_| async {});
    start_local(&mut e2e);

    e2e.click("wishlist-add");
    assert!(e2e.app(|view, cx| view.wish_form_open(cx)));
    e2e.type_into("wish-query", "Celeste");
    // A list of choices inside the modal of the form.
    e2e.choose("wish-family-trigger", "wish-family-option-playstation");
    e2e.type_into("wish-model", "PS5");
    e2e.click("wish-submit");
    e2e.wait_for("the wish in the library", |e2e| {
        e2e.data(|data| data.rows.iter().any(|row| row.title == "Celeste"))
    });
    assert!(!e2e.app(|view, cx| view.wish_form_open(cx)));

    let rows = e2e
        .block_on(LibraryRepository(&e2e.db).all())
        .expect("the library");
    let celeste = rows
        .iter()
        .find(|row| row.title == "Celeste")
        .expect("the record of the wish");
    assert_eq!(celeste.manual_wishes.len(), 1);
    assert_eq!(celeste.manual_wishes[0].model, "PS5");
    let game = celeste.game_id;

    // The record opens as a sheet, and the list of the status inside it
    // opens: this click panicked in 0.16.0.
    // A wish with no price is in the last group, which starts folded.
    e2e.click("sale-fold-NoPrice");
    e2e.click("wish-title-0");
    assert!(e2e.app(|view, cx| view.record_open(cx)));
    e2e.click("open-your-part");
    e2e.choose("record-status-trigger", "record-status-option-playing");
    e2e.type_into("record-rating", "8");
    e2e.click("save-record");
    e2e.wait_for("the status in the database", |e2e| {
        status_of(e2e, game) == Some(PlayStatus::Playing)
    });
    let state = e2e
        .block_on(UserStateRepository(&e2e.db).find(game))
        .expect("the database")
        .expect("a state");
    assert_eq!(state.rating, Some(8));

    e2e.press("escape");
    assert!(!e2e.app(|view, cx| view.record_open(cx)));

    // The device of the wish changes in its row, with a list of choices in
    // a row of the list.
    let wish = celeste.manual_wishes[0].id.as_uuid().to_string();
    let selector = |part: &str| -> &'static str { format!("wish-{part}-{wish}").leak() };
    e2e.click(selector("edit"));
    e2e.choose(
        "wish-edit-family-trigger",
        "wish-edit-family-option-nintendo",
    );
    e2e.click(selector("save"));
    e2e.wait_for("the new device in the database", |e2e| {
        let rows = e2e
            .block_on(LibraryRepository(&e2e.db).all())
            .expect("the library");
        rows.iter().any(|row| {
            row.manual_wishes
                .iter()
                .any(|wish| wish.family == domain::PlatformFamily::Nintendo)
        })
    });
}

#[gpui::test]
fn the_question_answers_from_the_library_and_opens_the_record(cx: &mut TestAppContext) {
    let mut ids = Vec::new();
    let mut e2e = E2e::start(cx, |db| async move {
        let account = steam_account(&db).await;
        steam_library(
            &db,
            account,
            &[
                owned("1145360", "Hades", &["Roguelike"]),
                wished("553420", "Tunic"),
            ],
        )
        .await;
    });
    ids.extend(e2e.data(|data| {
        data.rows
            .iter()
            .map(|row| (row.title.clone(), row.game_id))
            .collect::<Vec<_>>()
    }));
    let hades = ids
        .iter()
        .find(|(title, _)| title == "Hades")
        .map(|(_, id)| *id)
        .expect("Hades in the library");

    // The window opens at the question, with a library: no setup.
    assert_eq!(e2e.app(|view, _| view.tab()), Tab::Ask);
    e2e.type_into("ask-input", "Hades");
    assert!(e2e.drew("ask-suggestion-0"), "the list of suggestions");
    e2e.press("enter");
    e2e.wait_to_draw("ask-verdict-owned");

    // The record opens on top of the question, and its status list opens.
    e2e.click("ask-open-record");
    assert!(e2e.app(|view, cx| view.record_open(cx)));
    e2e.click("open-your-part");
    e2e.choose("record-status-trigger", "record-status-option-finished");
    e2e.click("save-record");
    e2e.wait_for("the status in the database", |e2e| {
        status_of(e2e, hades) == Some(PlayStatus::Finished)
    });
    e2e.click("close-record");
    assert!(!e2e.app(|view, cx| view.record_open(cx)));

    // Escape clears the question; a wish of the store is "wished".
    e2e.press("escape");
    e2e.type_into("ask-input", "Tunic");
    e2e.press("enter");
    e2e.wait_to_draw("ask-verdict-wished");

    // A game that no list has goes to the form of a wish by hand.
    e2e.press("escape");
    e2e.type_into("ask-input", "Outer Wilds");
    e2e.press("enter");
    e2e.wait_to_draw("ask-verdict-not-found");
    e2e.click("ask-add-wish");
    assert_eq!(e2e.app(|view, _| view.tab()), Tab::OnSale);
    assert!(e2e.app(|view, cx| view.wish_form_open(cx)));
    e2e.press("escape");
    assert!(!e2e.app(|view, cx| view.wish_form_open(cx)));
}

#[gpui::test]
fn recent_steam_games_open_the_loan_the_review_or_the_record(cx: &mut TestAppContext) {
    use connectors::steam::family::parse_shared_apps;
    use storage::repositories::SteamFamilyRepository;

    let mut e2e = E2e::start(cx, |db| async move {
        let account = steam_account(&db).await;
        steam_library(&db, account, &[owned("1", "Celeste", &[])]).await;
        // The first app already has a record. The demo has no match.
        let copies = connectors::steam::parse_owned(
            r#"{"response":{"games":[
                {"appid":1,"name":"Celeste","rtime_last_played":1500000000},
                {"appid":2,"name":"Demo","rtime_last_played":1600000000,"playtime_forever":165}
            ]}}"#,
            account,
        )
        .unwrap();
        StoreEntryRepository(&db)
            .upsert_many(&copies)
            .await
            .unwrap();

        let reply = include_str!(
            "../../../../crates/connectors/tests/fixtures/steam_family_shared_apps.b64"
        );
        let apps = parse_shared_apps(reply.trim(), 76561197960287930).expect("family reply");
        let family = SteamFamilyRepository(&db);
        family.enable().await.unwrap();
        let group = domain::FamilyGroup::Member("1234567890123456789".to_owned());
        family
            .replace(&group, &apps, time::OffsetDateTime::now_utc())
            .await
            .unwrap();
        family.record_error("Steam did not answer").await.unwrap();
    });

    // A failed refresh keeps the last good plays. No loan creates a copy.
    assert_eq!(e2e.data(|data| data.rows.len()), 1);
    e2e.click("ask-lately-2-owned");
    assert!(e2e.app(|view, cx| view.record_open(cx)));
    e2e.click("close-record");
    e2e.click("ask-lately-0-family");
    e2e.wait_to_draw("ask-verdict-borrow");
    assert!(e2e.drew("ask-family-page"));
    e2e.press("escape");
    e2e.click("ask-lately-1-review");
    assert_eq!(e2e.app(|view, _| view.tab()), Tab::Review);
    let pending = e2e
        .block_on(StoreEntryRepository(&e2e.db).unlinked())
        .unwrap();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].title, "Demo");
    let settings = e2e
        .block_on(SteamFamilyRepository(&e2e.db).settings())
        .unwrap()
        .unwrap();
    assert_eq!(settings.games, 3);
    assert!(settings.last_error.is_some());
}

#[gpui::test]
fn what_i_have_saves_a_bulk_status_and_opens_a_record_from_each_view(cx: &mut TestAppContext) {
    let mut e2e = E2e::start(cx, |db| async move {
        let account = steam_account(&db).await;
        steam_library(
            &db,
            account,
            &[
                owned("1", "Celeste", &["Platform"]),
                owned("2", "Hades", &["Roguelike"]),
                owned("3", "Inside", &["Platform"]),
            ],
        )
        .await;
    });
    e2e.click("nav-What I have");
    e2e.click("view-table");

    // A facet filters, and a second click on it removes the filter.
    e2e.click("facet-genre-Platform");
    e2e.click("facet-genre-Platform");

    // Two rows, one status for both, through the list of the bar.
    e2e.click("library-check-0");
    e2e.click("library-check-1");
    assert!(e2e.drew("library-bulk"));
    e2e.choose("bulk-status-trigger", "bulk-status-option-backlog");
    e2e.click("bulk-apply");
    let rows = e2e.data(|data| data.rows.clone());
    let marked: Vec<_> = rows.iter().take(2).map(|row| row.game_id).collect();
    e2e.wait_for("the bulk status in the database", |e2e| {
        marked
            .iter()
            .all(|game| status_of(e2e, *game) == Some(PlayStatus::Backlog))
    });

    // The record from the table, with its list of the status.
    e2e.click("library-open-2");
    assert!(e2e.app(|view, cx| view.record_open(cx)));
    e2e.click("open-your-part");
    e2e.choose("record-status-trigger", "record-status-option-abandoned");
    e2e.click("save-record");
    let third = rows[2].game_id;
    e2e.wait_for("the status of the third record", |e2e| {
        status_of(e2e, third) == Some(PlayStatus::Abandoned)
    });
    e2e.press("escape");
    assert!(!e2e.app(|view, cx| view.record_open(cx)));

    // The wall always opens a sheet.
    e2e.click("view-wall");
    e2e.click("wall-open-0");
    assert!(e2e.app(|view, cx| view.record_open(cx)));
    e2e.click("record-status-trigger");
    assert!(e2e.drew("record-status-list"));
    e2e.press("escape");
}

#[gpui::test]
fn review_takes_a_copy_with_no_record_out_of_the_queue(cx: &mut TestAppContext) {
    let mut e2e = E2e::start(cx, |db| async move {
        let account = steam_account(&db).await;
        steam_library(&db, account, &[owned("1", "Celeste", &[])]).await;
        // A copy that the matching did not decide: no link, no candidate.
        StoreEntryRepository(&db)
            .upsert_many(&[StoreEntry {
                id: StoreEntryId::new(),
                account_id: account,
                store: StoreId::Steam,
                store_app_id: "99".to_owned(),
                kind: EntryKind::Owned,
                title: "A Very Obscure Game".to_owned(),
                playtime_minutes: None,
                acquired_at: None,
                cover_url: None,
                store_url: None,
                raw: serde_json::json!({}),
            }])
            .await
            .expect("the copy");
    });
    assert_eq!(e2e.data(|data| data.queue.len()), 1);

    e2e.click("nav-Review");
    e2e.click("review-mode-one");
    e2e.click("review-one-neither");
    e2e.wait_for("the queue to empty", |e2e| {
        e2e.data(|data| data.queue.is_empty())
    });
    let rows = e2e
        .block_on(LibraryRepository(&e2e.db).all())
        .expect("the library");
    assert!(rows.iter().any(|row| row.title == "A Very Obscure Game"));
}

#[gpui::test]
fn export_writes_the_library_to_the_file_that_the_user_chose(cx: &mut TestAppContext) {
    let mut e2e = E2e::start(cx, |db| async move {
        let account = steam_account(&db).await;
        steam_library(&db, account, &[owned("1", "Celeste", &[])]).await;
    });
    let out = tempfile::tempdir().expect("a directory");
    let path = out.path().join("my-library.json");

    e2e.click("open-utilities");
    // Export is the last section of the panel.
    e2e.scroll_to("export-json", "utility-content");
    e2e.click("export-json");
    // The save dialog of the system, answered.
    let chosen = path.clone();
    e2e.cx.simulate_new_path_selection(move |_| Some(chosen));
    e2e.wait_for("the exported file", |_| path.exists());
    e2e.wait_for("the end of the export", |e2e| {
        e2e.data(|data| data.exported_path.is_some())
    });
    let text = std::fs::read_to_string(&path).expect("the export");
    assert!(text.contains("Celeste"));
}

#[gpui::test]
fn disconnecting_steam_keeps_the_records_and_the_status(cx: &mut TestAppContext) {
    let mut e2e = E2e::start(cx, |db| async move {
        let account = steam_account(&db).await;
        steam_library(&db, account, &[owned("1", "Celeste", &[])]).await;
    });
    let game = e2e.data(|data| data.rows[0].game_id);

    // A status first, from the record.
    e2e.click("nav-What I have");
    e2e.click("view-table");
    e2e.click("library-open-0");
    e2e.click("open-your-part");
    e2e.choose("record-status-trigger", "record-status-option-playing");
    e2e.click("save-record");
    e2e.wait_for("the status", |e2e| {
        status_of(e2e, game) == Some(PlayStatus::Playing)
    });
    e2e.press("escape");

    e2e.click("open-utilities");
    e2e.click("disconnect-0");
    assert!(e2e.cx.has_pending_prompt(), "a disconnect asks first");
    e2e.cx.simulate_prompt_answer("Disconnect");
    e2e.wait_for("the account to go", |e2e| {
        e2e.data(|data| data.accounts.is_empty())
    });

    let rows = e2e
        .block_on(LibraryRepository(&e2e.db).all())
        .expect("the library");
    assert!(rows.iter().any(|row| row.title == "Celeste"));
    assert_eq!(status_of(&e2e, game), Some(PlayStatus::Playing));
}

#[gpui::test]
fn the_language_changes_at_once_and_is_kept(cx: &mut TestAppContext) {
    let mut e2e = E2e::start(cx, |_| async {});
    start_local(&mut e2e);
    assert_eq!(crate::i18n::current(), "en");
    assert_eq!(e2e.app(|view, _| view.tab_label()), "On sale");

    e2e.click("open-utilities");
    e2e.choose("language-trigger", "language-option-es-ES");

    assert_eq!(
        e2e.app(|view, _| view.preferences().language.clone()),
        LanguagePreference::Fixed("es-ES".to_owned())
    );
    assert_eq!(crate::i18n::current(), "es-ES");
    // The text of each draw, and the choices that a selector keeps.
    assert_eq!(e2e.app(|view, _| view.tab_label()), "En oferta");
    assert_eq!(
        e2e.app(|view, cx| view.theme_labels(cx)),
        ["Claro", "Oscuro", "Sistema"]
    );
    // The element names do not change with the language.
    e2e.click("close-utilities");
    e2e.click("nav-What I have");
    assert_eq!(e2e.app(|view, _| view.tab()), Tab::Have);

    // System reads English here: a test asks the system for no language.
    e2e.click("open-utilities");
    e2e.choose("language-trigger", "language-option-system");
    assert_eq!(
        e2e.app(|view, _| view.preferences().language.clone()),
        LanguagePreference::System
    );
    assert_eq!(crate::i18n::current(), "en");
    assert_eq!(
        e2e.app(|view, cx| view.theme_labels(cx)),
        ["Light", "Dark", "System"]
    );
}
