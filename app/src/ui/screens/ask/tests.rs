use domain::Candidate;
use gpui::{AppContext, KeyBinding, TestAppContext, VisualTestContext, WindowHandle};
use storage::repositories::LibraryRow;

use super::*;
use crate::ui::testing::{draw, init};
use crate::view::fixtures::row;

// A window of the tests keeps the bounds of a selector after the element is
// no longer drawn (gpui 0.2.2), thus an absence is asserted on the state.

fn bind(cx: &mut TestAppContext) {
    cx.update(|cx| {
        kit::text_input::bind_keys(cx);
        bind_keys(cx);
        cx.bind_keys([KeyBinding::new("escape", Escape, None)]);
    });
}

fn screen_with(
    rows: Vec<LibraryRow>,
    cx: &mut TestAppContext,
) -> (WindowHandle<AskScreen>, Entity<AskScreen>, Entity<Data>) {
    let data = cx.new(|_| {
        let mut data = Data::default();
        data.rows = rows;
        data.revision = 1;
        data
    });
    let for_screen = data.clone();
    let window = cx.add_window(|window, cx| AskScreen::new(for_screen, window, cx));
    let screen = window.root(cx).expect("the screen");
    window
        .update(cx, |screen, window, cx| screen.focus_field(window, cx))
        .expect("the window");
    draw(cx, window.into());
    (window, screen, data)
}

/// Writes in the field as the user does: the text, then the event of a key.
fn type_text(screen: &Entity<AskScreen>, text: &str, cx: &mut TestAppContext) {
    screen.update(cx, |screen, cx| {
        screen
            .field
            .update(cx, |field, cx| field.set_text(text, cx));
        screen.text_changed(cx);
    });
}

fn verdict(screen: &Entity<AskScreen>, cx: &mut TestAppContext) -> Option<Verdict> {
    screen.read_with(cx, |screen, _| screen.answer.as_ref().map(|a| a.verdict))
}

fn question(screen: &Entity<AskScreen>, cx: &mut TestAppContext) -> Option<String> {
    screen.read_with(cx, |screen, _| {
        screen.answer.as_ref().map(|a| a.question.clone())
    })
}

#[gpui::test]
fn enter_answers_from_the_local_data_and_escape_clears(cx: &mut TestAppContext) {
    let _dir = init(cx);
    bind(cx);
    let (window, screen, _) = screen_with(vec![row("Hollow Crown")], cx);

    type_text(&screen, "hollow crown", cx);
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_keystrokes("enter");
    draw(&mut vcx, window.into());

    assert_eq!(verdict(&screen, &mut vcx), Some(Verdict::Owned));
    screen.read_with(&vcx, |screen, _| assert!(!screen.list_open));
    assert!(vcx.debug_bounds("ask-card").is_some());

    vcx.simulate_keystrokes("escape");
    draw(&mut vcx, window.into());
    screen.read_with(&vcx, |screen, cx| {
        assert_eq!(screen.answer, None);
        assert_eq!(screen.field.read(cx).text(), "");
        assert!(screen.suggestions.is_empty());
    });
}

#[gpui::test]
fn down_and_enter_take_the_second_suggestion(cx: &mut TestAppContext) {
    let _dir = init(cx);
    bind(cx);
    let (window, screen, _) = screen_with(vec![row("Hades"), row("Hades II")], cx);

    type_text(&screen, "hades", cx);
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_keystrokes("down");
    screen.read_with(&vcx, |screen, _| assert_eq!(screen.highlighted, 1));
    vcx.simulate_keystrokes("enter");
    draw(&mut vcx, window.into());

    assert_eq!(question(&screen, &mut vcx).as_deref(), Some("Hades II"));
    assert_eq!(verdict(&screen, &mut vcx), Some(Verdict::Owned));

    // Ctrl Enter answers the text as typed, and not the highlighted row.
    type_text(&screen, "hades", cx_of(&mut vcx));
    vcx.simulate_keystrokes("down");
    vcx.dispatch_action(AskTyped);
    assert_eq!(question(&screen, &mut vcx).as_deref(), Some("hades"));
}

fn cx_of(vcx: &mut VisualTestContext) -> &mut TestAppContext {
    vcx
}

#[gpui::test]
fn an_answer_that_comes_late_is_dropped(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let witcher_row = LibraryRow {
        igdb_id: Some(1942),
        ..row("The Witcher 3: Wild Hunt")
    };
    let (_window, screen, _) = screen_with(vec![witcher_row], cx);
    let witcher = Candidate {
        igdb_id: 1942,
        name: "The Witcher 3: Wild Hunt".to_owned(),
        alternative_names: vec!["Wiedzmin 3".to_owned()],
        release_year: Some(2015),
        cover_url: None,
        slug: None,
    };

    screen.update(cx, |screen, cx| {
        screen.ask("Wiedzmin 3".to_owned(), cx);
        let first = screen.asked;
        screen.ask("Gloam Atlas".to_owned(), cx);
        // The answer of IGDB for the first question comes after the second
        // one. Taken, it would name a game that the user owns.
        screen.igdb_answered(first, Ok(vec![witcher.clone()]), cx);
        screen.price_answered(first, Ok(None), cx);
    });

    screen.read_with(cx, |screen, _| {
        assert_eq!(screen.igdb, Network::NotAsked);
        assert_eq!(screen.itad, Network::NotAsked);
        let answer = screen.answer.as_ref().expect("an answer");
        assert_eq!(answer.question, "Gloam Atlas");
        assert_eq!(answer.verdict, Verdict::NotFound { yet: false });
        assert_eq!(answer.named, None);
    });

    // The answer of the question that is on screen is taken.
    screen.update(cx, |screen, cx| {
        let current = screen.asked;
        screen.ask("Wiedzmin 3".to_owned(), cx);
        assert_ne!(current, screen.asked);
        let now = screen.asked;
        screen.igdb_answered(now, Ok(vec![witcher.clone()]), cx);
    });
    assert_eq!(verdict(&screen, cx), Some(Verdict::Owned));
}

#[gpui::test]
fn the_answer_changes_when_the_data_changes(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let (window, screen, data) = screen_with(Vec::new(), cx);

    // A synchronisation runs: the "no" is "not found — yet".
    data.update(cx, |data, cx| {
        data.busy = Some(crate::ui::data::Operation::Sync);
        cx.notify();
    });
    screen.update(cx, |screen, cx| screen.ask("Riverlight".to_owned(), cx));
    assert_eq!(verdict(&screen, cx), Some(Verdict::NotFound { yet: true }));

    // The read ends and brings the copy: the card updates by itself.
    data.update(cx, |data, cx| {
        data.busy = None;
        data.rows.push(row("Riverlight"));
        data.revision += 1;
        cx.notify();
    });
    draw(cx, window.into());
    assert_eq!(verdict(&screen, cx), Some(Verdict::Owned));
}

#[gpui::test]
fn with_no_key_the_card_says_what_it_did_not_ask(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let (window, screen, _) = screen_with(vec![row("Hollow Crown")], cx);

    screen.update(cx, |screen, cx| screen.ask("Gloam Atlas".to_owned(), cx));
    draw(cx, window.into());

    screen.read_with(cx, |screen, cx| {
        assert_eq!(screen.igdb, Network::NotAsked);
        assert_eq!(screen.itad, Network::NotAsked);
        assert_eq!(
            screen.network_note(cx).as_deref(),
            Some("Not in your library, family or Luna. IGDB and the prices were not asked: no key")
        );
    });

    // A game that the user owns needs no price: only IGDB is named.
    screen.update(cx, |screen, cx| screen.ask("Hollow Crown".to_owned(), cx));
    screen.read_with(cx, |screen, cx| {
        assert_eq!(
            screen.network_note(cx).as_deref(),
            Some("IGDB was not asked: no key")
        );
    });
}

#[gpui::test]
fn the_field_stays_above_the_one_region_that_scrolls(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let rows: Vec<LibraryRow> = (0..40)
        .map(|i| LibraryRow {
            last_played_at: Some(i),
            ..row(&format!("Game {i}"))
        })
        .collect();
    let (window, screen, _) = screen_with(rows, cx);
    screen.update(cx, |screen, cx| screen.ask("Game 1".to_owned(), cx));
    draw(cx, window.into());

    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    let field = vcx.debug_bounds("ask-field").expect("the field");
    let region = vcx.debug_bounds("ask-region").expect("the region");
    assert!(
        field.bottom() <= region.top(),
        "the field is above the region: {field:?} {region:?}"
    );
    // The region takes the height that stays, to the bottom of the window.
    let card = vcx.debug_bounds("ask-card").expect("the card");
    assert!(region.contains(&card.origin));
}

#[gpui::test]
fn the_list_under_the_field_lies_over_the_card(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let rows = vec![
        row("Hollow Crown"),
        row("Hollow Crown: Ashfall"),
        row("Hollow Knight"),
        row("Hollow Point"),
    ];
    let (window, screen, _) = screen_with(rows, cx);
    screen.update(cx, |screen, cx| screen.ask("Hollow Crown".to_owned(), cx));
    type_text(&screen, "hollow", cx);
    draw(cx, window.into());
    screen.read_with(cx, |screen, _| {
        assert!(screen.list_open);
        assert_eq!(screen.suggestions.len(), 4);
    });

    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    let list = vcx.debug_bounds("ask-list").expect("the list");
    let card = vcx.debug_bounds("ask-card").expect("the card");
    let field = vcx.debug_bounds("ask-field").expect("the field");
    // The list starts at the field and lies over the top of the card, not
    // beside it and not below it: the card does not move.
    assert!(list.top() >= field.top());
    assert!(
        list.bottom() > card.top() && list.top() < card.bottom(),
        "the list covers the card: {list:?} {card:?}"
    );
    assert!(list.left() < card.right() && list.right() > card.left());
}

#[gpui::test]
fn with_nothing_to_report_the_panel_says_nothing_to_do(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let (_window, _screen, _) = screen_with(vec![row("Hades")], cx);
    let found = cx.update(|cx| {
        let _ = cx;
        found_by_itself(&[row("Hades")], &[], &[], 0)
    });
    assert!(found.is_empty());

    let mut vcx = VisualTestContext::from_window(_window.into(), cx);
    assert!(vcx.debug_bounds("ask-nothing-to-do").is_some());
    assert!(vcx.debug_bounds("ask-found").is_some());
}

#[test]
fn the_words_of_the_card_say_the_verdict_and_where_it_comes_from() {
    let rows = vec![LibraryRow {
        owned_stores: vec!["gog".to_owned(), "steam".to_owned()],
        playtime_minutes: 720,
        ..row("Hollow Crown")
    }];
    let sources = Sources {
        rows: &rows,
        queue: &[],
        family: &[],
        luna: &[],
        luna_site: None,
        prices: &[],
        reading: false,
    };
    let found = answer("hollow crown", &sources).expect("words");

    assert_eq!(verdict_word(&found), "You own it");
    assert_eq!(
        headline(&found, &sources),
        "Yes — you have it 2 times on GOG and on Steam."
    );
    assert_eq!(
        evidence_lines(&found, &sources),
        ["Hollow Crown · GOG: no hours, GOG does not publish them · Steam: 12 h"]
    );
}
