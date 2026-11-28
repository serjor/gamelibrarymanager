use domain::PlatformFamily;
use gpui::{AppContext, TestAppContext, VisualTestContext, WindowHandle};
use storage::repositories::{LibraryRow, PriceRow};

use super::form::{
    Source, Target, candidate_label, cut_to, game_options, model_label, model_placeholder,
    target_of, wish_input,
};
use super::*;
use crate::commands::LibrarySummary;
use crate::ui::testing::{draw, init, wait_until};
use crate::view::fixtures::{price, row, wished};
use crate::view::wishlist::SaleGroup;

// ---- The pure rules of the screen ------------------------------------------

#[test]
fn a_device_is_named_by_its_model_and_else_by_its_family() {
    assert_eq!(device_label(PlatformFamily::Playstation, "PS5"), "PS5");
    assert_eq!(device_label(PlatformFamily::Playstation, ""), "PlayStation");
    assert_eq!(device_label(PlatformFamily::Pc, ""), "PC");
    assert_eq!(device_label(PlatformFamily::Other, ""), "Other");
}

#[test]
fn each_family_value_goes_back_to_its_family() {
    for (family, _) in FAMILIES {
        assert_eq!(family_from(family.as_str()), family);
    }
    assert_eq!(family_from("a toaster"), PlatformFamily::Pc);
}

#[test]
fn copies_with_no_record_are_not_an_empty_wishlist() {
    assert_eq!(empty_title(0), "Wishlist is empty");
    assert!(empty_text(0).starts_with("There is no game in your wishlist."));
    assert_eq!(empty_title(84), "Records need matching");
    let text = empty_text(84);
    assert!(text.contains("84 wished-for copies"));
    assert!(text.contains("Click \"Match\""));
}

#[test]
fn the_line_of_the_stores_says_when_you_already_have_the_game() {
    let mut game = wished("Tunic");
    assert_eq!(stores_line(&game), "Store wishlist: steam");
    game.wishlist_stores.push("gog".to_owned());
    game.owned_stores = vec!["epic".to_owned(), "amazon".to_owned()];
    assert_eq!(
        stores_line(&game),
        "Store wishlist: steam · gog · you already have it in epic, amazon"
    );
}

#[test]
fn the_form_has_a_target_only_when_the_source_gives_one() {
    assert_eq!(target_of(Source::Existing, "", Some(1), "Hades"), None);
    assert_eq!(
        target_of(Source::Existing, "an-id", None, ""),
        Some(Target::Existing {
            game_id: "an-id".to_owned()
        })
    );
    assert_eq!(target_of(Source::Igdb, "an-id", None, "Hades"), None);
    assert_eq!(
        target_of(Source::Igdb, "", Some(42), ""),
        Some(Target::Igdb { igdb_id: 42 })
    );
    assert_eq!(target_of(Source::Title, "", None, "   "), None);
    assert_eq!(
        target_of(Source::Title, "", None, "  Celeste "),
        Some(Target::Title {
            title: "Celeste".to_owned()
        })
    );
}

#[test]
fn the_input_of_the_use_case_reads_each_target() {
    for target in [
        Target::Existing {
            game_id: "00000000-0000-0000-0000-000000000000".to_owned(),
        },
        Target::Igdb { igdb_id: 42 },
        Target::Title {
            title: "Celeste".to_owned(),
        },
    ] {
        for (family, _) in FAMILIES {
            assert!(wish_input(&target, family, "a model").is_ok());
        }
    }
}

#[test]
fn only_other_needs_a_model() {
    assert_eq!(model_label(PlatformFamily::Other), "Model (required)");
    assert_eq!(model_label(PlatformFamily::Xbox), "Model (optional)");
    assert_eq!(model_placeholder(PlatformFamily::Playstation), "PS5");
    assert_eq!(model_placeholder(PlatformFamily::Nintendo), "Switch");
    assert_eq!(model_placeholder(PlatformFamily::Xbox), "Series X");
    assert_eq!(model_placeholder(PlatformFamily::Pc), "PC");
    assert_eq!(model_placeholder(PlatformFamily::Other), "Device model");
}

#[test]
fn a_result_of_igdb_has_its_year_when_igdb_gives_it() {
    let mut candidate = domain::Candidate {
        igdb_id: 42,
        name: "Hades".to_owned(),
        alternative_names: Vec::new(),
        release_year: None,
        cover_url: None,
        slug: None,
    };
    assert_eq!(candidate_label(&candidate), "Hades");
    candidate.release_year = Some(2020);
    assert_eq!(candidate_label(&candidate), "Hades (2020)");
}

#[test]
fn the_list_of_the_library_narrows_with_the_search_and_stops_at_thirty() {
    let rows: Vec<LibraryRow> = (0..40).map(|at| row(&format!("Game {at}"))).collect();
    let all = game_options(&rows, "");
    assert_eq!(all.len(), 31, "the empty choice and thirty records");
    assert_eq!(all[0].label.as_ref(), "Choose a game");

    let some = game_options(&rows, " game 3");
    let labels: Vec<&str> = some.iter().skip(1).map(|o| o.label.as_ref()).collect();
    assert_eq!(
        labels,
        [
            "Game 3", "Game 30", "Game 31", "Game 32", "Game 33", "Game 34", "Game 35", "Game 36",
            "Game 37", "Game 38", "Game 39"
        ]
    );
}

#[test]
fn a_field_stops_at_its_maximum_in_characters() {
    assert_eq!(cut_to("abc", 3), None);
    assert_eq!(cut_to("abcd", 3), Some("abc".to_owned()));
    assert_eq!(cut_to("ééé", 2), Some("éé".to_owned()));
}

// ---- The screen in a window ------------------------------------------------

/// Three wished-for games: two with a price, one with none. "Silksong" is at
/// its all-time low.
fn fixture() -> (Vec<LibraryRow>, Vec<PriceRow>) {
    let rows = vec![wished("Blasphemous"), wished("Silksong"), wished("Tunic")];
    let prices = vec![
        PriceRow {
            cut: 40,
            amount: 2399,
            ..price(&rows[0])
        },
        PriceRow {
            cut: 75,
            amount: 899,
            shop: "Steam".to_owned(),
            ..price(&rows[1])
        },
    ];
    (rows, prices)
}

fn open(cx: &mut TestAppContext, data: Data) -> (WindowHandle<WishlistScreen>, Entity<Data>) {
    let data = cx.new(|_| data);
    let shared = data.clone();
    let window = cx.add_window(move |window, cx| WishlistScreen::new(shared, window, cx));
    draw(cx, window.into());
    (window, data)
}

fn titles(cx: &mut TestAppContext, window: WindowHandle<WishlistScreen>) -> Vec<String> {
    window
        .read_with(cx, |view, cx| {
            let rows = &view.data.read(cx).rows;
            view.visible
                .iter()
                .map(|wish| wish.game(rows).title.clone())
                .collect()
        })
        .expect("the window is open")
}

/// Whether a frame of the window drew the element with this selector.
///
/// GPUI 0.2.2 does not clear these bounds between two frames: an element that
/// a frame drew stays in the map after it goes. Thus an absence is a fact only
/// before the element was ever drawn, and after that the tests look at the
/// state of the screen.
fn shows(
    cx: &mut TestAppContext,
    window: WindowHandle<WishlistScreen>,
    selector: &'static str,
) -> bool {
    VisualTestContext::from_window(window.into(), cx)
        .debug_bounds(selector)
        .is_some()
}

#[gpui::test]
fn an_owned_game_does_not_come_into_the_wishlist(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let (mut rows, prices) = fixture();
    rows.push(row("Hades"));
    let mut data = Data::default();
    data.rows = rows;
    data.prices = prices;
    let (window, _) = open(cx, data);
    assert_eq!(titles(cx, window), ["Silksong", "Blasphemous", "Tunic"]);
    window
        .read_with(cx, |view, cx| {
            let rows = &view.data.read(cx).rows;
            assert!(
                view.list
                    .iter()
                    .all(|wish| wish.game(rows).title != "Hades")
            );
        })
        .expect("the window is open");
    // With no key the list continues, and the way to the setup is there.
    assert!(shows(cx, window, "wishlist-setup-itad"));
}

#[gpui::test]
fn with_no_wish_the_bar_stays_and_the_empty_card_says_why(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let mut data = Data::default();
    data.summary = Some(LibrarySummary {
        owned: 0,
        wishlist: 84,
        games: 0,
        pending_review: 84,
    });
    let (window, _) = open(cx, data);
    assert!(shows(cx, window, "wishlist-empty"));
    // The only door to the ITAD key is in the bar, also with no list.
    assert!(shows(cx, window, "wishlist-summary"));
    assert!(shows(cx, window, "wishlist-setup-itad"));
    assert!(!shows(cx, window, "wishlist-rows"), "no list with no wish");
}

#[gpui::test]
fn the_form_says_what_is_missing_before_it_asks_for_anything(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let (window, _) = open(cx, Data::default());
    window
        .update(cx, |view, window, cx| view.open_form(window, cx))
        .expect("the window is open");
    draw(cx, window.into());
    assert!(shows(cx, window, "manual-wish-form"));

    let form = window
        .read_with(cx, |view, _| view.form.clone().expect("the form is open"))
        .expect("the window is open");
    // With an empty library the only source is a new title.
    form.read_with(cx, |form, _| assert_eq!(form.source(), Source::Title));

    form.update(cx, |form, cx| form.send(cx));
    form.read_with(cx, |form, _| {
        assert_eq!(form.error(), Some("Choose a game or enter a title."));
    });

    let (query, _, _) = form.read_with(cx, |form, _| form.fields());
    query.update(cx, |query, cx| query.set_text("Celeste", cx));
    form.update(cx, |form, cx| {
        form.choose_family(PlatformFamily::Other, cx);
        form.send(cx);
    });
    form.read_with(cx, |form, _| {
        assert_eq!(form.error(), Some("Enter a model for Other."));
    });

    // Escape closes the form, as "Cancel" does: the cursor is in the form.
    cx.dispatch_action(window.into(), Escape);
    cx.run_until_parked();
    window
        .read_with(cx, |view, _| assert!(view.form.is_none()))
        .expect("the window is open");
    draw(cx, window.into());
}

#[gpui::test]
fn a_wish_by_hand_is_added_changed_and_removed(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let (window, data) = open(cx, Data::default());
    window
        .update(cx, |view, window, cx| view.open_form(window, cx))
        .expect("the window is open");
    let form = window
        .read_with(cx, |view, _| view.form.clone().expect("the form is open"))
        .expect("the window is open");
    let (query, _, model) = form.read_with(cx, |form, _| form.fields());
    query.update(cx, |query, cx| query.set_text("Celeste", cx));
    form.update(cx, |form, cx| {
        form.choose_family(PlatformFamily::Nintendo, cx)
    });
    // The field of the model was made again with the placeholder of the
    // family, thus it is read again.
    let (_, _, new_model) = form.read_with(cx, |form, _| form.fields());
    assert_ne!(model, new_model);
    new_model.update(cx, |model, cx| model.set_text("Switch", cx));
    form.update(cx, |form, cx| form.send(cx));

    // The wish comes back as a row, and the form closes itself.
    wait_until(cx, |cx| {
        window
            .read_with(cx, |view, _| view.form.is_none())
            .expect("the window is open")
    });
    draw(cx, window.into());
    assert_eq!(titles(cx, window), ["Celeste"]);
    let wish = data.read_with(cx, |data, _| data.rows[0].manual_wishes[0].clone());
    assert_eq!(wish.family, PlatformFamily::Nintendo);
    assert_eq!(wish.model, "Switch");
    // A wish for a console only has no price: it is in the folded group "No
    // price", and "Show" opens it.
    window
        .update(cx, |view, _, cx| view.toggle_group(SaleGroup::NoPrice, cx))
        .expect("the window is open");
    draw(cx, window.into());
    assert!(shows(cx, window, "wish-row-0"));

    // Edit it: the two fields show in its place, and "Save" sends them.
    window
        .update(cx, |view, window, cx| view.start_edit(&wish, window, cx))
        .expect("the window is open");
    draw(cx, window.into());
    window
        .update(cx, |view, _, cx| {
            let editing = view.editing.as_ref().expect("the wish is in edit");
            assert_eq!(editing.model.read(cx).text(), "Switch");
            editing
                .model
                .update(cx, |model, cx| model.set_text("Switch 2", cx));
            view.save_edit(wish.id, cx);
        })
        .expect("the window is open");
    wait_until(cx, |cx| {
        data.read_with(cx, |data, _| {
            data.rows[0].manual_wishes[0].model == "Switch 2"
        })
    });
    window
        .read_with(cx, |view, _| {
            assert!(
                view.editing.is_none(),
                "a save that ends well closes the fields"
            );
            assert!(!view.saving);
            assert!(view.error.is_none());
        })
        .expect("the window is open");

    // Remove it: the record stays in the library, and it is no longer a wish.
    window
        .update(cx, |view, _, cx| view.remove(wish.id, cx))
        .expect("the window is open");
    wait_until(cx, |cx| {
        data.read_with(cx, |data, _| data.rows[0].manual_wishes.is_empty())
    });
    draw(cx, window.into());
    assert!(titles(cx, window).is_empty());
    window
        .read_with(cx, |view, cx| {
            assert!(view.list.is_empty(), "the screen shows its empty card");
            assert_eq!(view.data.read(cx).rows.len(), 1, "the record stays");
        })
        .expect("the window is open");
}

/// Five wishes, one in each of five groups, and one wish with no price.
fn grouped_fixture() -> (Vec<LibraryRow>, Vec<PriceRow>) {
    let now = crate::ui::data::seconds_now();
    let yours = LibraryRow {
        owned_stores: vec!["gog".to_owned()],
        ..wished("Saltmarsh")
    };
    let luna = LibraryRow {
        luna: Some(domain::LunaMark {
            title: "Lanterns of Oru".to_owned(),
            url: "https://luna.amazon.es/game/lanterns".to_owned(),
        }),
        ..wished("Lanterns of Oru")
    };
    let rows = vec![
        wished("Northbound Ferry"),
        wished("Kestrel Point"),
        yours,
        luna,
        wished("Gloam Atlas"),
        wished("Tunic"),
    ];
    let at = |game: &LibraryRow, amount: i64, cut: i64, low: i64| PriceRow {
        amount,
        cut,
        low_all_time: Some(low),
        captured_at: now - 60,
        ..price(game)
    };
    let prices = vec![
        at(&rows[0], 1339, 50, 803),
        at(&rows[1], 749, 70, 749),
        at(&rows[4], 3999, 0, 1999),
    ];
    (rows, prices)
}

fn groups(cx: &mut TestAppContext, window: WindowHandle<WishlistScreen>) -> Vec<SaleGroup> {
    window
        .read_with(cx, |view, _| view.groups.iter().map(|g| g.group).collect())
        .expect("the window is open")
}

#[gpui::test]
fn the_wishes_come_in_their_groups_in_a_fixed_order(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let (rows, prices) = grouped_fixture();
    let mut data = Data::default();
    data.rows = rows;
    data.prices = prices;
    data.has_itad = true;
    let (window, _) = open(cx, data);

    assert_eq!(
        groups(cx, window),
        [
            SaleGroup::AlreadyYours,
            SaleGroup::WithoutBuying,
            SaleGroup::LowestNow,
            SaleGroup::Discounted,
            SaleGroup::FullPrice,
            SaleGroup::NoPrice,
        ]
    );
    assert_eq!(
        titles(cx, window),
        [
            "Saltmarsh",
            "Lanterns of Oru",
            "Kestrel Point",
            "Northbound Ferry",
            "Gloam Atlas",
            "Tunic"
        ]
    );
    assert!(shows(cx, window, "wishlist-summary"));
    assert!(shows(cx, window, "sale-group-AlreadyYours"));
    assert!(shows(cx, window, "wish-row-0"));
    assert!(
        !shows(cx, window, "wishlist-setup-itad"),
        "with a key, no setup link"
    );
    // There is no filter and no column that sorts.
    assert!(!shows(cx, window, "wish-sort-0"));
}

#[gpui::test]
fn the_two_last_groups_are_folded_and_open(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let (rows, prices) = grouped_fixture();
    let mut data = Data::default();
    data.rows = rows;
    data.prices = prices;
    let (window, _) = open(cx, data);

    let shown_wishes = |cx: &mut TestAppContext| {
        window
            .read_with(cx, |view, _| {
                view.items
                    .iter()
                    .filter(|item| matches!(item, Item::Wish(_)))
                    .count()
            })
            .expect("the window is open")
    };
    // "Full price" and "No price" are folded: their headers show, their rows
    // do not.
    assert_eq!(shown_wishes(cx), 4);
    assert!(!shows(cx, window, "wish-row-4"));
    assert!(!shows(cx, window, "wish-row-5"));

    window
        .update(cx, |view, _, cx| view.toggle_group(SaleGroup::NoPrice, cx))
        .expect("the window is open");
    draw(cx, window.into());
    assert_eq!(shown_wishes(cx), 5);
    assert!(shows(cx, window, "wish-row-5"));

    window
        .update(cx, |view, _, cx| view.toggle_group(SaleGroup::NoPrice, cx))
        .expect("the window is open");
    assert_eq!(shown_wishes(cx), 4);
}

#[gpui::test]
fn a_click_on_a_wish_opens_its_record_as_a_sheet(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let (rows, prices) = grouped_fixture();
    let game_id = rows[5].game_id;
    let mut data = Data::default();
    data.rows = rows;
    data.prices = prices;
    let (window, _) = open(cx, data);

    window
        .update(cx, |view, window, cx| view.open_record(game_id, window, cx))
        .expect("the window is open");
    draw(cx, window.into());

    assert!(shows(cx, window, "record-sheet"));
    window
        .read_with(cx, |view, _| {
            assert_eq!(view.opened.as_ref().map(|(id, _)| *id), Some(game_id));
        })
        .expect("the window is open");

    cx.dispatch_action(window.into(), Escape);
    cx.run_until_parked();
    window
        .read_with(cx, |view, _| assert!(view.opened.is_none()))
        .expect("the window is open");
}

#[gpui::test]
fn the_search_narrows_the_groups(cx: &mut TestAppContext) {
    let _dir = init(cx);
    let (rows, prices) = grouped_fixture();
    let mut data = Data::default();
    data.rows = rows;
    data.prices = prices;
    let (window, _) = open(cx, data);

    window
        .update(cx, |view, _, cx| {
            view.search.update(cx, |search, cx| {
                search.set_text("ORU", cx);
                cx.emit(InputEvent::Changed);
            });
        })
        .expect("the window is open");
    assert_eq!(groups(cx, window), [SaleGroup::WithoutBuying]);
    assert_eq!(titles(cx, window), ["Lanterns of Oru"]);

    window
        .update(cx, |view, _, cx| {
            view.search.update(cx, |search, cx| {
                search.set_text("zzz", cx);
                cx.emit(InputEvent::Changed);
            });
        })
        .expect("the window is open");
    draw(cx, window.into());
    assert!(titles(cx, window).is_empty());
    assert!(shows(cx, window, "wishlist-no-match"));
}

#[test]
fn the_header_says_how_many_wishes_and_the_age_of_the_prices() {
    let game = wished("A");
    let prices = [PriceRow {
        captured_at: 1_000 - 3 * 3600,
        ..price(&game)
    }];
    assert_eq!(
        header_line(38, &prices, Some(Some(1_000 - 60)), None, 1_000),
        "38 wishes, sorted by what to do with them. Prices 3 h ago · Luna 1 min ago"
    );
    assert_eq!(
        header_line(1, &[], None, Some(None), 1_000),
        "1 wish, sorted by what to do with it. Prices not read yet · family not read yet"
    );
    assert!(starts_folded(SaleGroup::FullPrice) && starts_folded(SaleGroup::NoPrice));
    assert!(!starts_folded(SaleGroup::LowestNow));
}
