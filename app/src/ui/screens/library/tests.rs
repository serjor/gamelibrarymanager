use gpui::{KeyBinding, TestAppContext, VisualTestContext, WindowHandle, size};

use super::bulk::bulk_updates;
use super::table::{last_year, table_hours};
use super::wall::{columns_for, rows_for, tile_line};
use super::*;
use crate::commands;
use crate::ui::app::Escape;
use crate::ui::backend::Backend;
use crate::ui::kit;
use crate::ui::testing::{draw, init, wait_until};
use crate::view::filters::Played;
use crate::view::fixtures::{manual_wish, row};
use domain::{EntryKind, StoreAccount, StoreAccountId, StoreEntry, StoreEntryId, StoreId};
use storage::repositories::{LibraryRepository, StoreAccountRepository, StoreEntryRepository};

// ---- The rules with no window ---------------------------------------------

#[test]
fn a_second_click_on_a_column_inverts_it_and_another_column_starts_ascending() {
    let by_title = Sort::default();
    let hours = next_sort(by_title, SortField::Hours);
    assert_eq!(
        hours,
        Sort {
            field: SortField::Hours,
            desc: false
        }
    );
    let inverted = next_sort(hours, SortField::Hours);
    assert!(inverted.desc);
    assert!(!next_sort(inverted, SortField::Hours).desc);
    assert!(!next_sort(inverted, SortField::Year).desc);
}

#[test]
fn not_marked_is_a_filter_of_its_own_and_any_status_is_no_filter() {
    assert_eq!(status_filter_from("unset"), Some(StatusFilter::Unset));
    assert_eq!(
        status_filter_from("abandoned"),
        Some(StatusFilter::Is(PlayStatus::Abandoned))
    );
    assert_eq!(status_filter_from(""), None);
    for option in status_filter_options().into_iter().skip(1) {
        let value = option.value.to_string();
        assert!(status_filter_from(&value).is_some(), "{value}");
    }
}

#[test]
fn the_record_is_beside_the_table_only_when_the_window_holds_the_two() {
    assert_eq!(
        presentation_for(View::Table, px(INSPECTOR_FITS)),
        Presentation::Inspector
    );
    assert_eq!(
        presentation_for(View::Table, px(INSPECTOR_FITS - 1.)),
        Presentation::Sheet
    );
    // From the wall it is always a sheet: the inspector wastes the art.
    assert_eq!(presentation_for(View::Wall, px(2560.)), Presentation::Sheet);
}

#[test]
fn the_cells_of_numbers_give_a_dash_where_there_is_no_data() {
    assert_eq!(table_hours(0), "—");
    assert_eq!(table_hours(45), "45 min");
    assert_eq!(table_hours(1240), "21 h");
    assert_eq!(last_year(None), "—");
    assert_eq!(last_year(Some(1_700_000_000)), "2023");
}

#[test]
fn a_tile_says_the_stores_of_the_owned_copies() {
    let mut owned = row("Hades");
    owned.owned_stores = vec!["steam".to_owned(), "gog".to_owned()];
    assert_eq!(tile_line(&owned), "steam · gog");
    let mut gone = row("Velvet Static");
    gone.owned_stores.clear();
    assert_eq!(tile_line(&gone), "Not in a store");
}

#[test]
fn an_empty_library_with_wishes_says_where_they_are() {
    assert_eq!(wishes_elsewhere(0), None);
    assert_eq!(
        wishes_elsewhere(38).as_deref(),
        Some("You own no game here yet. Your 38 wishes are in \"On sale\".")
    );
}

#[test]
fn the_wall_puts_in_a_row_the_covers_that_the_width_holds_and_never_none() {
    assert_eq!(columns_for(px(0.)), 1);
    assert_eq!(columns_for(px(161.)), 1);
    assert_eq!(columns_for(px(162.)), 1);
    assert_eq!(columns_for(px(324.)), 2);
    assert_eq!(columns_for(px(1000.)), 6);
    assert_eq!(rows_for(0, 6), 0);
    assert_eq!(rows_for(6, 6), 1);
    assert_eq!(rows_for(7, 6), 2);
}

#[test]
fn the_batch_writes_the_selected_games_in_view_and_gives_back_the_text_of_the_user() {
    let mut rows = four();
    rows.push(row("Not in view"));
    let visible = vec![1, 0, 2];
    let mut selection = Selection::default();
    let shown: Vec<GameId> = visible.iter().map(|&at| rows[at].game_id).collect();
    selection.click(&shown, 0, false);
    selection.click(&shown, 1, true);
    // A game that the filter hides is not written even if it is marked.
    let hidden = vec![rows[4].game_id];
    selection.click(&hidden, 0, false);

    let updates = bulk_updates(&rows, &visible, &selection, Some(PlayStatus::Abandoned));
    assert_eq!(updates.len(), 2);
    let celeste = updates
        .iter()
        .find(|update| update.game_id == rows[0].game_id.as_uuid().to_string())
        .expect("Celeste is in the batch");
    assert_eq!(celeste.status, Some(PlayStatus::Abandoned));
    assert_eq!(celeste.rating, Some(9));
    assert_eq!(celeste.notes.as_deref(), Some("short and complete"));
    assert!(
        updates
            .iter()
            .all(|update| update.game_id != rows[4].game_id.as_uuid().to_string())
    );
}

// ---- The screen -----------------------------------------------------------
//
// A window of the tests keeps the bounds of a selector after the element is no
// longer drawn, thus "it is not there" is asserted on the state, and
// `debug_bounds(..).is_none()` only before the element was ever drawn.

/// Four games with different hours. Outer Wilds was never played.
fn four() -> Vec<LibraryRow> {
    let played = |title: &str, minutes: i64| LibraryRow {
        playtime_minutes: minutes,
        ..row(title)
    };
    let mut celeste = played("Celeste", 600);
    celeste.rating = Some(9);
    celeste.notes = Some("short and complete".to_owned());
    vec![
        celeste,
        played("Hades", 3000),
        played("Outer Wilds", 0),
        played("Prey", 60),
    ]
}

fn bind(cx: &mut TestAppContext) {
    cx.update(|cx| {
        bind_keys(cx);
        kit::text_input::bind_keys(cx);
        cx.bind_keys([KeyBinding::new("escape", Escape, None)]);
    });
}

/// The screen as it opens: at the wall.
fn open_screen(
    rows: Vec<LibraryRow>,
    cx: &mut TestAppContext,
) -> (
    WindowHandle<LibraryScreen>,
    Entity<LibraryScreen>,
    Entity<Data>,
) {
    let data = cx.new(|_| {
        let mut data = Data::default();
        data.rows = rows;
        data.revision = 1;
        data
    });
    let for_screen = data.clone();
    let window = cx.add_window(|window, cx| LibraryScreen::new(for_screen, window, cx));
    let screen = window.root(cx).expect("the screen");
    draw(cx, window.into());
    (window, screen, data)
}

/// The screen in the table: the tests of the table, of the selection and of
/// the inspector start there.
fn screen_with(
    rows: Vec<LibraryRow>,
    cx: &mut TestAppContext,
) -> (
    WindowHandle<LibraryScreen>,
    Entity<LibraryScreen>,
    Entity<Data>,
) {
    let (window, screen, data) = open_screen(rows, cx);
    screen.update(cx, |screen, cx| screen.set_view(View::Table, cx));
    draw(cx, window.into());
    (window, screen, data)
}

fn titles(screen: &Entity<LibraryScreen>, cx: &mut TestAppContext) -> Vec<String> {
    screen.read_with(cx, |screen, cx| {
        let rows = &screen.data.read(cx).rows;
        screen
            .visible
            .iter()
            .map(|&at| rows[at].title.clone())
            .collect()
    })
}

fn opened(screen: &Entity<LibraryScreen>, cx: &mut TestAppContext) -> Option<String> {
    screen.read_with(cx, |screen, cx| {
        let opened = screen.opened.as_ref()?;
        screen
            .data
            .read(cx)
            .row(opened.game_id)
            .map(|row| row.title.clone())
    })
}

#[gpui::test]
fn an_empty_library_says_so_in_the_region_of_the_table(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let (window, _, _) = screen_with(Vec::new(), cx);
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    assert!(cx.debug_bounds("library-table").is_some());
    assert!(cx.debug_bounds("library-empty").is_some());
    assert!(cx.debug_bounds("library-row-0").is_none());
    assert!(cx.debug_bounds("library-bulk").is_none());
}

#[gpui::test]
fn the_table_shows_the_sorted_games_and_a_second_click_inverts_the_column(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let (window, screen, _) = screen_with(four(), cx);
    assert_eq!(
        titles(&screen, cx),
        ["Celeste", "Hades", "Outer Wilds", "Prey"]
    );
    {
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        assert!(cx.debug_bounds("library-row-3").is_some());
        assert!(cx.debug_bounds("library-row-4").is_none());
        assert!(cx.debug_bounds("library-sort-0").is_some());
        assert!(cx.debug_bounds("library-empty").is_none());
        // The table stays in its readable maximum.
        let row = cx.debug_bounds("library-row-0").expect("a row");
        assert_eq!(row.size.height, px(38.));
    }

    screen.update(cx, |screen, cx| screen.sort_by(SortField::Hours, cx));
    // Ascending, and the games not played last even if their value is zero.
    assert_eq!(
        titles(&screen, cx),
        ["Prey", "Celeste", "Hades", "Outer Wilds"]
    );
    screen.update(cx, |screen, cx| screen.sort_by(SortField::Hours, cx));
    assert_eq!(
        titles(&screen, cx),
        ["Hades", "Celeste", "Prey", "Outer Wilds"]
    );
    draw(cx, window.into());
}

#[gpui::test]
fn a_filter_that_hides_every_game_keeps_the_region_and_empties_the_selection(
    cx: &mut TestAppContext,
) {
    let _dir = init(cx);
    let (window, screen, _) = screen_with(four(), cx);
    screen.update(cx, |screen, cx| screen.mark(0, false, cx));
    screen.read_with(cx, |screen, _| assert_eq!(screen.selection.len(), 1));

    screen.update(cx, |screen, cx| {
        screen.change_filters(cx, |filters| {
            filters.status = Some(StatusFilter::Is(PlayStatus::Abandoned))
        })
    });
    screen.read_with(cx, |screen, _| {
        assert!(screen.visible.is_empty());
        assert!(screen.selection.is_empty());
    });
    draw(cx, window.into());
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    assert!(vcx.debug_bounds("library-table").is_some());
    assert!(vcx.debug_bounds("library-empty").is_some());

    screen.update(cx, |screen, cx| {
        screen.change_filters(cx, |filters| filters.status = None)
    });
    assert_eq!(titles(&screen, cx).len(), 4);
}

#[gpui::test]
fn a_change_of_view_keeps_the_games_and_the_selection_in_front_of_you(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let (window, screen, _) = screen_with(four(), cx);

    // With the shift key it marks all of the range, not one game.
    screen.update(cx, |screen, cx| {
        screen.mark(0, false, cx);
        screen.mark(1, true, cx);
    });
    screen.update(cx, |screen, cx| screen.set_view(View::Wall, cx));
    draw(cx, window.into());

    screen.read_with(cx, |screen, cx| {
        assert_eq!(screen.view(), View::Wall);
        assert_eq!(screen.visible.len(), 4);
        let ids = screen.shown_ids(cx);
        assert!(screen.selection.contains(ids[0]));
        assert!(screen.selection.contains(ids[1]));
        assert!(!screen.selection.contains(ids[3]));
    });
    {
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        assert!(cx.debug_bounds("library-wall").is_some());
        assert!(cx.debug_bounds("wall-open-3").is_some());
        // The bulk bar does not see that the view changed.
        assert!(cx.debug_bounds("library-bulk").is_some());
    }

    // A search narrows the two views in the same way.
    let search = screen.read_with(cx, |screen, _| screen.search.clone());
    search.update(cx, |search, cx| {
        search.set_text("out", cx);
        // What a key press in the field says.
        cx.emit(InputEvent::Changed);
    });
    assert_eq!(titles(&screen, cx), ["Outer Wilds"]);
    screen.read_with(cx, |screen, _| assert!(screen.selection.is_empty()));
    screen.update(cx, |screen, cx| screen.set_view(View::Table, cx));
    assert_eq!(titles(&screen, cx), ["Outer Wilds"]);
}

#[gpui::test]
fn the_wall_puts_in_a_row_as_many_covers_as_its_measured_width_holds(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let rows: Vec<LibraryRow> = (0..40).map(|n| row(&format!("Game {n:02}"))).collect();
    let (window, screen, _) = screen_with(rows, cx);
    screen.update(cx, |screen, cx| screen.set_view(View::Wall, cx));
    // The first frame measures, and the second one draws with the measure.
    draw(cx, window.into());
    cx.run_until_parked();
    draw(cx, window.into());

    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    let wall = vcx.debug_bounds("library-wall").expect("the wall");
    let columns = columns_for(wall.size.width);
    assert!(columns > 1, "{columns} covers in {:?}", wall.size.width);
    screen.read_with(&vcx, |screen, _| {
        assert_eq!(screen.wall_width.get(), wall.size.width);
    });

    let first = vcx.debug_bounds("wall-open-0").expect("the first cover");
    let row = vcx.debug_bounds("wall-row-0").expect("the first row");
    assert!(row.size.width <= wall.size.width);
    // The covers of one row are at one height, and the next row is lower.
    let second_row = vcx.debug_bounds("wall-row-1").expect("the second row");
    assert!(second_row.origin.y > first.origin.y);
    assert_eq!(second_row.size.height, px(272.));
}

#[gpui::test]
fn from_the_table_the_record_opens_beside_it_and_the_arrows_go_through_the_list(
    cx: &mut TestAppContext,
) {
    let _dir = init(cx);
    bind(cx);
    let (window, screen, _) = screen_with(four(), cx);
    let celeste = screen.read_with(cx, |screen, cx| screen.shown_ids(cx)[0]);
    window
        .update(cx, |screen, window, cx| screen.open(celeste, window, cx))
        .expect("the window");
    draw(cx, window.into());
    assert_eq!(opened(&screen, cx).as_deref(), Some("Celeste"));
    let first = screen.read_with(cx, |screen, _| {
        screen.opened.as_ref().expect("open").detail.clone()
    });

    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    assert!(vcx.debug_bounds("record-inspector").is_some());
    assert!(vcx.debug_bounds("record-sheet").is_none());

    vcx.simulate_keystrokes("down");
    draw(&mut vcx, window.into());
    assert_eq!(opened(&screen, &mut vcx).as_deref(), Some("Hades"));
    // A record of its own for each game: what the user wrote on Celeste must
    // not go to Hades.
    screen.read_with(&vcx, |screen, _| {
        assert_ne!(screen.opened.as_ref().expect("open").detail, first);
    });

    vcx.simulate_keystrokes("up");
    draw(&mut vcx, window.into());
    assert_eq!(opened(&screen, &mut vcx).as_deref(), Some("Celeste"));
    // At the end it does not close and does not go to the other end.
    vcx.simulate_keystrokes("up");
    draw(&mut vcx, window.into());
    assert_eq!(opened(&screen, &mut vcx).as_deref(), Some("Celeste"));

    vcx.simulate_keystrokes("escape");
    draw(&mut vcx, window.into());
    assert_eq!(opened(&screen, &mut vcx), None);
}

#[gpui::test]
fn while_you_write_the_arrows_move_the_cursor_and_not_the_game(cx: &mut TestAppContext) {
    let _dir = init(cx);
    bind(cx);
    let (window, screen, _) = screen_with(four(), cx);
    let celeste = screen.read_with(cx, |screen, cx| screen.shown_ids(cx)[0]);
    window
        .update(cx, |screen, window, cx| {
            screen.open(celeste, window, cx);
            let search = screen.search.focus_handle(cx);
            window.focus(&search);
        })
        .expect("the window");
    draw(cx, window.into());

    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_keystrokes("down");
    draw(&mut vcx, window.into());
    assert_eq!(opened(&screen, &mut vcx).as_deref(), Some("Celeste"));
}

#[gpui::test]
fn in_a_narrow_window_or_from_the_covers_the_record_is_a_sheet_and_keeps_its_form(
    cx: &mut TestAppContext,
) {
    let _dir = init(cx);
    bind(cx);
    let (window, screen, _) = screen_with(four(), cx);
    cx.simulate_window_resize(window.into(), size(px(1000.), px(800.)));
    draw(cx, window.into());

    let celeste = screen.read_with(cx, |screen, cx| screen.shown_ids(cx)[0]);
    window
        .update(cx, |screen, window, cx| screen.open(celeste, window, cx))
        .expect("the window");
    draw(cx, window.into());
    let detail = screen.read_with(cx, |screen, _| {
        screen.opened.as_ref().expect("open").detail.clone()
    });
    {
        let mut vcx = VisualTestContext::from_window(window.into(), cx);
        assert!(vcx.debug_bounds("record-sheet").is_some());
        assert!(vcx.debug_bounds("record-inspector").is_none());
    }

    // The window becomes wide: the same record goes beside the table.
    cx.simulate_window_resize(window.into(), size(px(1920.), px(1080.)));
    draw(cx, window.into());
    screen.read_with(cx, |screen, cx| {
        let opened = screen.opened.as_ref().expect("open");
        assert_eq!(opened.detail, detail);
        assert_eq!(
            opened.detail.read(cx).presentation(),
            Presentation::Inspector
        );
    });

    // From the covers it is a sheet again, and still the same record.
    screen.update(cx, |screen, cx| screen.set_view(View::Wall, cx));
    draw(cx, window.into());
    screen.read_with(cx, |screen, cx| {
        let opened = screen.opened.as_ref().expect("open");
        assert_eq!(opened.detail, detail);
        assert_eq!(opened.detail.read(cx).presentation(), Presentation::Sheet);
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    assert!(vcx.debug_bounds("record-sheet").is_some());

    // The record says that it closed, and the sheet goes.
    detail.update(&mut vcx, |_, cx| cx.emit(DetailEvent::Closed));
    vcx.run_until_parked();
    assert_eq!(opened(&screen, &mut vcx), None);
}

#[gpui::test]
fn a_record_whose_game_left_the_library_closes(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let (window, screen, data) = screen_with(four(), cx);
    let celeste = screen.read_with(cx, |screen, cx| screen.shown_ids(cx)[0]);
    window
        .update(cx, |screen, window, cx| screen.open(celeste, window, cx))
        .expect("the window");
    data.update(cx, |data, cx| {
        data.rows.retain(|row| row.game_id != celeste);
        data.revision += 1;
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(opened(&screen, cx), None);
    assert_eq!(titles(&screen, cx).len(), 3);
    draw(cx, window.into());
}

/// The batch through the true use case, over a library in a database: one
/// call, the status on each game, and the rating and the notes unchanged.
#[gpui::test]
fn the_batch_writes_the_status_and_does_not_delete_the_text(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let (state, runtime) = cx.update(|cx| (Backend::state(cx), Backend::runtime(cx)));
    // Three owned copies, grouped by their title into records: with no IGDB
    // key the matching makes a record of each title. Wishes by hand would be
    // records that are only wished, which "What I have" does not show.
    let rows: Vec<LibraryRow> = runtime.block_on(async {
        let account_id = StoreAccountRepository(&state.db)
            .upsert(&StoreAccount {
                id: StoreAccountId::new(),
                store: StoreId::Steam,
                account_ref: "steam-account".to_owned(),
                display_name: None,
                connected_at: time::OffsetDateTime::now_utc(),
                last_sync_at: None,
            })
            .await
            .expect("an account");
        let entries: Vec<StoreEntry> = ["Celeste", "Hades", "Prey"]
            .iter()
            .enumerate()
            .map(|(at, title)| StoreEntry {
                id: StoreEntryId::new(),
                account_id,
                store: StoreId::Steam,
                store_app_id: at.to_string(),
                kind: EntryKind::Owned,
                title: (*title).to_owned(),
                playtime_minutes: None,
                acquired_at: None,
                cover_url: None,
                store_url: None,
                raw: serde_json::Value::Null,
            })
            .collect();
        StoreEntryRepository(&state.db)
            .upsert_many(&entries)
            .await
            .expect("the copies");
        commands::resolve_identities(&state, &|_| {})
            .await
            .expect("the records");
        let mut rows = LibraryRepository(&state.db).all().await.expect("the rows");
        rows.sort_by(|a, b| a.title.cmp(&b.title));
        let celeste = rows[0].game_id.as_uuid().to_string();
        rows[0] = commands::set_user_state(
            &state,
            celeste,
            None,
            Some(9),
            Some("short and complete".to_owned()),
        )
        .await
        .expect("the state of Celeste");
        rows
    });

    let (window, screen, data) = screen_with(rows, cx);
    assert_eq!(titles(&screen, cx), ["Celeste", "Hades", "Prey"]);
    screen.update(cx, |screen, cx| {
        screen.mark(0, false, cx);
        screen.mark(1, true, cx);
    });
    draw(cx, window.into());
    let status = screen.read_with(cx, |screen, _| screen.bulk.status.clone());
    status.update(cx, |status, cx| status.set_value("abandoned", cx));
    screen.update(cx, |screen, cx| screen.apply_bulk(cx));
    screen.read_with(cx, |screen, _| assert!(screen.bulk.busy));

    wait_until(cx, |cx| screen.read_with(cx, |screen, _| !screen.bulk.busy));
    screen.read_with(cx, |screen, _| {
        assert_eq!(screen.bulk.error, None);
        assert!(screen.selection.is_empty());
    });
    data.read_with(cx, |data, _| {
        let by_title = |title: &str| {
            data.rows
                .iter()
                .find(|row| row.title == title)
                .expect("the row")
                .clone()
        };
        let celeste = by_title("Celeste");
        assert_eq!(celeste.status, Some(PlayStatus::Abandoned));
        assert_eq!(celeste.rating, Some(9));
        assert_eq!(celeste.notes.as_deref(), Some("short and complete"));
        assert_eq!(by_title("Hades").status, Some(PlayStatus::Abandoned));
        assert_eq!(by_title("Prey").status, None);
    });
    draw(cx, window.into());
}

#[gpui::test]
fn the_screen_opens_at_the_wall(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let (window, screen, _) = open_screen(four(), cx);
    screen.read_with(cx, |screen, _| assert_eq!(screen.view(), View::Wall));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    assert!(vcx.debug_bounds("library-wall").is_some());
    assert!(vcx.debug_bounds("library-facets").is_some());
    assert!(vcx.debug_bounds("library-table").is_none());
}

#[gpui::test]
fn the_facet_column_does_not_scroll_and_the_wall_does(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let rows: Vec<LibraryRow> = (0..80).map(|n| row(&format!("Game {n:02}"))).collect();
    let (window, screen, _) = open_screen(rows, cx);
    draw(cx, window.into());
    cx.run_until_parked();
    draw(cx, window.into());

    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    let facets = vcx.debug_bounds("library-facets").expect("the facets");
    let wall = vcx.debug_bounds("library-wall").expect("the wall");
    // The two are side by side, and the facets are not inside the wall.
    assert!(facets.right() <= wall.left());

    screen.update(&mut vcx, |screen, _| {
        screen.wall_scroll.scroll_to_item(10, ScrollStrategy::Top);
    });
    draw(&mut vcx, window.into());
    let scrolled = screen.read_with(&vcx, |screen, _| {
        screen.wall_scroll.0.borrow().base_handle.offset()
    });
    assert!(scrolled.y < px(0.), "the wall scrolls: {scrolled:?}");
    assert_eq!(
        vcx.debug_bounds("library-facets").expect("the facets"),
        facets,
        "the facets stay where they were"
    );
}

#[gpui::test]
fn a_facet_changes_the_one_state_of_the_two_views(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let mut rows = four();
    rows[1].owned_stores = vec!["gog".to_owned(), "steam".to_owned()];
    let (window, screen, _) = open_screen(rows, cx);

    screen.read_with(cx, |screen, _| {
        assert_eq!(screen.facets.duplicates, 1);
        // Outer Wilds is the one game that Steam says was never played.
        assert_eq!(screen.facets.played, [3, 1, 0]);
    });
    screen.update(cx, |screen, cx| {
        screen.change_filters(cx, |filters| filters.played = Some(Played::NeverPlayed))
    });
    assert_eq!(titles(&screen, cx), ["Outer Wilds"]);
    screen.update(cx, |screen, cx| screen.set_view(View::Table, cx));
    draw(cx, window.into());
    assert_eq!(titles(&screen, cx), ["Outer Wilds"]);

    screen.update(cx, |screen, cx| {
        screen.change_filters(cx, |filters| {
            filters.played = None;
            filters.duplicates = true;
        })
    });
    assert_eq!(titles(&screen, cx), ["Hades"]);
}

#[gpui::test]
fn a_record_that_becomes_wished_only_closes(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let (window, screen, data) = screen_with(four(), cx);
    let celeste = screen.read_with(cx, |screen, cx| screen.shown_ids(cx)[0]);
    window
        .update(cx, |screen, window, cx| screen.open(celeste, window, cx))
        .expect("the window");
    assert_eq!(opened(&screen, cx).as_deref(), Some("Celeste"));

    // Its owned copy left the store, and a wish by hand stays: it is wished
    // only, and it lives in "On sale".
    data.update(cx, |data, cx| {
        let row = data
            .rows
            .iter_mut()
            .find(|row| row.game_id == celeste)
            .expect("the row");
        row.owned_stores.clear();
        let wish = manual_wish(row, domain::PlatformFamily::Pc, "PC");
        row.manual_wishes = vec![wish];
        data.revision += 1;
        cx.notify();
    });
    cx.run_until_parked();

    assert_eq!(opened(&screen, cx), None);
    assert_eq!(titles(&screen, cx), ["Hades", "Outer Wilds", "Prey"]);
    draw(cx, window.into());
}
