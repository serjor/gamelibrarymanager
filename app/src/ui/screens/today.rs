//! What to play today.
//!
//! It is not a third view mode of the library, thus it does not read the
//! library filters: the table and the wall share a contract — you filter and
//! the two show the filtered games — while this screen makes its own
//! divisions. Over shelves that a rule selected, "genre = RPG" would mean
//! nothing.
//!
//! The game record always opens as a sheet: there is no list beside it to keep
//! in view here, and what you look at is the art.
//!
//! The rules are in `crate::view::shelves`. A record with no live owned copy
//! is not proposed: see `docs/ui/record-with-no-live-copy.md`.

use std::time::{SystemTime, UNIX_EPOCH};

use domain::GameId;
use gpui::{
    AnyElement, Context, Entity, FocusHandle, FontWeight, Subscription, Window, div, prelude::*,
    px, relative,
};
use storage::repositories::LibraryRow;

use crate::ui::app::Escape;
use crate::ui::data::Data;
use crate::ui::game::game_art;
use crate::ui::kit::{self, Button};
use crate::ui::screens::game_detail::{DetailEvent, GameDetail, Presentation};
use crate::ui::theme::{E_1, E_2, E_3, E_4, E_5, E_6, E_7, T_L, T_M, T_S, T_XL, T_XS, theme};
use crate::view::artwork::ArtworkSurface;
use crate::view::shelves::{Featured, Shelf, featured, shelves};
use crate::view::status::status_label;

/// The size of a tile of a shelf. They are the sizes of a cover of the wall:
/// a game looks the same on the two screens.
const TILE_WIDTH: f32 = 150.;
const COVER_HEIGHT: f32 = 200.;
/// The cover of the featured game, larger than a tile and with the same 3:4
/// ratio.
const FEATURED_WIDTH: f32 = 168.;
const FEATURED_HEIGHT: f32 = 224.;
/// The featured game gains nothing at 1920 px: it ends with the text far from
/// its cover.
const FEATURED_MAX_WIDTH: f32 = 1024.;

/// The featured game, copied out of the rows for one draw, with its reason.
type Proposal = (LibraryRow, &'static str);
/// A shelf, copied out of the rows for one draw: its positions point into the
/// games beside it.
type ShelfRows = (Shelf, Vec<LibraryRow>);

/// What the screen shows: one proposal and the shelves below it. All of the
/// games are positions in the rows that [`plan`] received.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Plan {
    featured: Featured,
    shelves: Vec<Shelf>,
}

/// The proposal and the shelves, or `None` when there is no owned game to
/// propose.
///
/// The featured game does not appear again below: to see it two times on the
/// same screen makes you think that they are two games. If a shelf becomes
/// empty because of that, it is not shown, which is what already occurs with
/// any other empty shelf.
fn plan(rows: &[LibraryRow], now: i64) -> Option<Plan> {
    let proposal = featured(rows, now)?;
    // The rules take a slice, thus the other rows go to a list of their own,
    // and the positions that come back are moved to the positions in `rows`.
    let (positions, others): (Vec<usize>, Vec<LibraryRow>) = rows
        .iter()
        .enumerate()
        .filter(|(at, _)| *at != proposal.game)
        .map(|(at, row)| (at, row.clone()))
        .unzip();
    let mut found = shelves(&others, now);
    for shelf in &mut found {
        for game in &mut shelf.games {
            *game = positions[*game];
        }
    }
    Some(Plan {
        featured: proposal,
        shelves: found,
    })
}

/// The line under the title of the featured game: the year, the genres, the
/// stores and the status.
fn featured_facts(game: &LibraryRow) -> String {
    let mut facts = match game.release_year {
        Some(year) => year.to_string(),
        None => "year unknown".to_owned(),
    };
    if !game.genres.is_empty() {
        facts.push_str(" · ");
        facts.push_str(&game.genres.join(", "));
    }
    facts.push_str(" · ");
    facts.push_str(&game.owned_stores.join(", "));
    if let Some(status) = game.status {
        facts.push_str(" · ");
        facts.push_str(status_label(status));
    }
    facts
}

fn seconds_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| i64::try_from(elapsed.as_secs()).ok())
        .unwrap_or_default()
}

pub struct TodayScreen {
    data: Entity<Data>,
    /// The revision of the data that `plan` was made from.
    revision: u64,
    plan: Option<Plan>,
    /// The record that is open as a sheet, and the game that it shows.
    opened: Option<(GameId, Entity<GameDetail>)>,
    focus: FocusHandle,
    _opened_subscription: Option<Subscription>,
    _data_subscription: Subscription,
}

impl TodayScreen {
    pub fn new(data: Entity<Data>, _window: &mut Window, cx: &mut Context<Self>) -> Self {
        let subscription = cx.observe(&data, |this, _, cx| {
            if this.data.read(cx).revision != this.revision {
                this.recalculate(cx);
            }
            cx.notify();
        });
        let mut this = Self {
            data,
            revision: 0,
            plan: None,
            opened: None,
            focus: cx.focus_handle(),
            _opened_subscription: None,
            _data_subscription: subscription,
        };
        this.recalculate(cx);
        this
    }

    /// Makes the proposal and the shelves again from the rows of this moment.
    ///
    /// The clock is read one time for each calculation: the shelves divide at
    /// "six months ago", and a clock that moves between the proposal and the
    /// shelves would make two parts of the same screen disagree.
    fn recalculate(&mut self, cx: &mut Context<Self>) {
        let data = self.data.read(cx);
        self.revision = data.revision;
        self.plan = plan(&data.rows, seconds_now());
        // A record that is no longer in the library has nothing to show.
        if let Some((game_id, _)) = &self.opened
            && data.row(*game_id).is_none()
        {
            self.close(cx);
        }
    }

    /// Opens the record of a game as a sheet. A different game gets a record
    /// of its own: the record keeps what the user is writing, and that must
    /// not go to the next game.
    fn open(&mut self, game_id: GameId, window: &mut Window, cx: &mut Context<Self>) {
        let data = self.data.clone();
        let detail = cx.new(|cx| GameDetail::new(game_id, Presentation::Sheet, data, window, cx));
        self._opened_subscription = Some(cx.subscribe(&detail, |this, _, event, cx| match event {
            DetailEvent::Closed => this.close(cx),
        }));
        self.opened = Some((game_id, detail));
        // The screen takes the focus, thus Escape reaches it also when the
        // record has no field with the focus.
        window.focus(&self.focus);
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.opened = None;
        self._opened_subscription = None;
        cx.notify();
    }

    fn render_empty(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = theme(cx);
        div()
            .debug_selector(|| "today-empty".into())
            .flex()
            .flex_col()
            .flex_none()
            .justify_center()
            .gap(E_3)
            .w_full()
            .max_w(px(672.))
            .min_h(px(192.))
            .p(E_7)
            .rounded(theme.radius_l)
            .border_1()
            .border_color(theme.colours.border)
            .bg(theme.colours.surface_raised)
            .child(
                div()
                    .text_size(T_L)
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme.colours.text)
                    .child("Nothing to play yet"),
            )
            .child(
                div()
                    .text_size(T_M)
                    .line_height(relative(1.5))
                    .text_color(theme.colours.text_muted)
                    .child(
                        "There is not yet an owned game to propose. Synchronise a store and \
                         this screen will show what to play.",
                    ),
            )
            .into_any_element()
    }

    fn render_featured(
        &self,
        game: &LibraryRow,
        reason: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = theme(cx).clone();
        let colours = &theme.colours;
        let game_id = game.game_id;
        let has_backdrop = game.store_cover_url.is_some();

        let mut text = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(240.))
            .gap(E_2)
            .child(kit::hint(reason, cx).text_size(T_M))
            .child(
                div()
                    .font_family(theme.font_display.clone())
                    .text_size(T_XL)
                    .line_height(relative(1.15))
                    .font_weight(FontWeight::BOLD)
                    .text_color(colours.text)
                    .child(game.title.clone()),
            )
            .child(kit::hint(featured_facts(game), cx).text_size(T_M));
        if let Some(summary) = &game.summary {
            text = text.child(
                div()
                    .text_size(T_M)
                    .line_height(relative(1.5))
                    .text_color(colours.text)
                    .child(summary.clone()),
            );
        }
        text =
            text.child(div().flex().child(
                Button::new("open-featured", "Open the record").on_click(
                    cx.listener(move |this, _, window, cx| this.open(game_id, window, cx)),
                ),
            ));

        let mut card = div()
            .debug_selector(|| "today-featured".into())
            .relative()
            // "Today" is the scroll region. Its children must keep the height
            // of their content and overflow through that region: without
            // this, the shelves can compress the proposal to a narrow strip.
            .flex_none()
            .flex()
            .flex_wrap()
            .items_start()
            .gap(E_5)
            .w_full()
            .max_w(px(FEATURED_MAX_WIDTH))
            .p(E_5)
            .rounded(theme.radius_l)
            .border_1()
            .border_color(colours.border)
            .bg(if has_backdrop {
                colours.surface_sunken
            } else {
                colours.surface_raised
            })
            .overflow_hidden();
        if has_backdrop {
            // The wide image of the store behind the card, weak enough that
            // the text stays legible over it.
            card = card.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .opacity(0.18)
                    .child(game_art(game, ArtworkSurface::Wide, cx)),
            );
        }
        card.child(
            div()
                .flex_none()
                .w(px(FEATURED_WIDTH))
                .h(px(FEATURED_HEIGHT))
                .rounded(theme.radius_m)
                .overflow_hidden()
                .child(game_art(game, ArtworkSurface::Portrait, cx)),
        )
        .child(text)
        .into_any_element()
    }

    fn render_shelf(
        &self,
        shelf: &Shelf,
        rows: &[LibraryRow],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = theme(cx).clone();
        let colours = &theme.colours;

        // A row that scrolls horizontally in its box: the tiles that fit are
        // there and the others wait at one side, and do not break the row and
        // disorder the shelf.
        let mut tiles = div()
            .id(("shelf", shelf.id as usize))
            .flex()
            .gap(E_4)
            .pb(E_2)
            .overflow_x_scroll();
        // The wheel over a shelf moves the screen and not the shelf. Without
        // this, a shelf takes the vertical movement for itself, and the
        // screen stops under the pointer each time that it goes over a row
        // of covers.
        tiles.style().restrict_scroll_to_axis = Some(true);

        for &at in &shelf.games {
            let Some(row) = rows.get(at) else { continue };
            let game_id = row.game_id;
            tiles = tiles.child(
                div()
                    .id((shelf.id.as_str(), at))
                    .flex()
                    .flex_col()
                    .flex_none()
                    .w(px(TILE_WIDTH))
                    .gap(E_1)
                    .cursor_pointer()
                    .child(
                        div()
                            .w_full()
                            .h(px(COVER_HEIGHT))
                            .rounded(theme.radius_m)
                            .overflow_hidden()
                            .child(game_art(row, ArtworkSurface::Portrait, cx)),
                    )
                    .child(
                        // Two lines and no more: the row has its size and a
                        // long title cannot push what is below it.
                        div()
                            .text_size(T_S)
                            .line_height(relative(1.2))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(colours.text)
                            .line_clamp(2)
                            .child(row.title.clone()),
                    )
                    .child(
                        div()
                            .text_size(T_XS)
                            .text_color(colours.text_muted)
                            .truncate()
                            .child(row.owned_stores.join(" · ")),
                    )
                    .on_click(
                        cx.listener(move |this, _, window, cx| this.open(game_id, window, cx)),
                    ),
            );
        }

        div()
            .flex()
            .flex_col()
            .flex_none()
            .child(kit::heading(shelf.title, cx))
            .child(kit::hint(shelf.reason, cx).text_size(T_M).mt(E_1).mb(E_3))
            .child(tiles)
            .into_any_element()
    }
}

impl Render for TodayScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let data = self.data.clone();
        // The rows are read for the time of one draw. The art of a game wants
        // the application, thus the rows that the screen shows are copied
        // out: one proposal and twelve games for each shelf at most.
        let (proposal, shelf_rows): (Option<Proposal>, Vec<ShelfRows>) = {
            let rows = &data.read(cx).rows;
            match &self.plan {
                None => (None, Vec::new()),
                Some(plan) => (
                    rows.get(plan.featured.game)
                        .map(|row| (row.clone(), plan.featured.reason)),
                    plan.shelves
                        .iter()
                        .map(|shelf| {
                            let games: Vec<LibraryRow> = shelf
                                .games
                                .iter()
                                .filter_map(|&at| rows.get(at).cloned())
                                .collect();
                            let local = Shelf {
                                games: (0..games.len()).collect(),
                                ..shelf.clone()
                            };
                            (local, games)
                        })
                        .collect(),
                ),
            }
        };

        // The one region that scrolls. It has no maximum width: the pieces
        // set their own, thus the wheel answers also over the space that they
        // leave at the side.
        let mut region = div()
            .id("today")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap(E_6)
            .pb(E_6)
            .overflow_y_scroll();
        region = match proposal {
            None => region.child(self.render_empty(cx)),
            Some((game, reason)) => {
                let mut region = region.child(self.render_featured(&game, reason, cx));
                for (shelf, games) in &shelf_rows {
                    region = region.child(self.render_shelf(shelf, games, cx));
                }
                region
            }
        };

        div()
            .key_context("Today")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Escape, _, cx| {
                if this.opened.is_some() {
                    this.close(cx);
                } else {
                    cx.propagate();
                }
            }))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .child(region)
            .children(self.opened.as_ref().map(|(_, detail)| detail.clone()))
    }
}

#[cfg(test)]
mod tests {
    use domain::PlayStatus;
    use gpui::TestAppContext;

    use super::*;
    use crate::ui::testing::{draw, init};
    use crate::view::fixtures::{row, wished};

    /// A fixed moment: the rules divide at "six months ago".
    const NOW: i64 = 1_760_000_000;

    fn playing(title: &str) -> LibraryRow {
        LibraryRow {
            status: Some(PlayStatus::Playing),
            ..row(title)
        }
    }

    #[test]
    fn a_library_with_no_owned_game_has_no_plan() {
        assert_eq!(plan(&[], NOW), None);
        assert_eq!(plan(&[wished("Hades")], NOW), None);
    }

    /// See `docs/ui/record-with-no-live-copy.md`.
    #[test]
    fn a_record_with_no_live_copy_is_not_proposed_and_is_on_no_shelf() {
        let gone = LibraryRow {
            owned_stores: Vec::new(),
            status: Some(PlayStatus::Playing),
            ..row("Gone")
        };
        let rows = [gone, row("Celeste")];
        let plan = plan(&rows, NOW).expect("a plan");
        assert_eq!(rows[plan.featured.game].title, "Celeste");
        for shelf in &plan.shelves {
            for &at in &shelf.games {
                assert_ne!(rows[at].title, "Gone", "{:?}", shelf.id);
            }
        }
    }

    #[test]
    fn the_featured_game_is_on_no_shelf_and_the_positions_are_those_of_the_rows() {
        // The featured game is in the middle, thus the positions after it
        // would be one less if they were not moved back.
        let rows = [
            row("Alpha"),
            playing("Hades"),
            playing("Zelda"),
            row("Omega"),
        ];
        let plan = plan(&rows, NOW).expect("a plan");
        let featured_title = rows[plan.featured.game].title.clone();
        assert!(["Hades", "Zelda"].contains(&featured_title.as_str()));

        let mut shown: Vec<&str> = plan
            .shelves
            .iter()
            .flat_map(|shelf| shelf.games.iter().map(|&at| rows[at].title.as_str()))
            .collect();
        assert!(!shown.contains(&featured_title.as_str()));
        shown.sort_unstable();
        shown.dedup();
        let mut expected: Vec<&str> = rows
            .iter()
            .map(|row| row.title.as_str())
            .filter(|title| *title != featured_title)
            .collect();
        expected.sort_unstable();
        assert_eq!(shown, expected);
    }

    #[test]
    fn the_only_owned_game_is_featured_and_no_shelf_stays() {
        let rows = [playing("Hades")];
        let plan = plan(&rows, NOW).expect("a plan");
        assert_eq!(plan.featured.game, 0);
        assert_eq!(plan.shelves, []);
    }

    #[test]
    fn the_facts_of_the_featured_game_leave_out_what_is_absent() {
        let bare = row("Hades");
        assert_eq!(featured_facts(&bare), "year unknown · steam");

        let full = LibraryRow {
            release_year: Some(2020),
            genres: vec!["Roguelike".to_owned(), "Action".to_owned()],
            owned_stores: vec!["steam".to_owned(), "gog".to_owned()],
            status: Some(PlayStatus::Playing),
            ..row("Hades")
        };
        assert_eq!(
            featured_facts(&full),
            "2020 · Roguelike, Action · steam, gog · Playing"
        );
    }

    fn screen_with(
        rows: Vec<LibraryRow>,
        cx: &mut TestAppContext,
    ) -> (gpui::WindowHandle<TodayScreen>, Entity<Data>) {
        let data = cx.new(|_| {
            let mut data = Data::default();
            data.rows = rows;
            data.revision = 1;
            data
        });
        let for_screen = data.clone();
        let window = cx.add_window(|window, cx| TodayScreen::new(for_screen, window, cx));
        (window, data)
    }

    #[gpui::test]
    fn an_empty_library_shows_the_empty_message(cx: &mut TestAppContext) {
        let _dir = init(cx);
        let (window, _data) = screen_with(Vec::new(), cx);
        draw(cx, window.into());
        let mut cx = gpui::VisualTestContext::from_window(window.into(), cx);
        assert!(cx.debug_bounds("today-empty").is_some());
        assert!(cx.debug_bounds("today-featured").is_none());
    }

    #[gpui::test]
    fn the_proposal_keeps_its_height_above_the_shelves(cx: &mut TestAppContext) {
        let _dir = init(cx);
        let mut rows = vec![playing("Hades")];
        rows.extend((0..30).map(|n| row(&format!("Game {n}"))));
        let (window, _data) = screen_with(rows, cx);
        let screen = window.root(cx).expect("the screen");
        draw(cx, window.into());
        screen.read_with(cx, |screen, _| {
            let plan = screen.plan.as_ref().expect("a plan");
            assert!(!plan.shelves.is_empty());
        });
        let mut cx = gpui::VisualTestContext::from_window(window.into(), cx);
        let featured = cx.debug_bounds("today-featured").expect("the proposal");
        // The cover and the padding of the card: the shelves below must not
        // compress it.
        assert!(
            featured.size.height >= px(FEATURED_HEIGHT),
            "{:?}",
            featured.size
        );
        assert!(featured.size.width <= px(FEATURED_MAX_WIDTH));
    }

    #[gpui::test]
    fn a_click_opens_one_record_and_another_game_replaces_it(cx: &mut TestAppContext) {
        let _dir = init(cx);
        let rows = vec![playing("Hades"), row("Celeste")];
        let (hades, celeste) = (rows[0].game_id, rows[1].game_id);
        let (window, data) = screen_with(rows, cx);
        let screen = window.root(cx).expect("the screen");

        window
            .update(cx, |screen, window, cx| screen.open(hades, window, cx))
            .expect("the window");
        draw(cx, window.into());
        let first = screen.read_with(cx, |screen, _| {
            let (game, detail) = screen.opened.clone().expect("an open record");
            assert_eq!(game, hades);
            detail
        });

        window
            .update(cx, |screen, window, cx| screen.open(celeste, window, cx))
            .expect("the window");
        screen.read_with(cx, |screen, _| {
            let (game, detail) = screen.opened.clone().expect("an open record");
            assert_eq!(game, celeste);
            assert_ne!(detail, first, "a record of its own for each game");
        });

        // The record says that it closed, and the sheet goes.
        let detail = screen.read_with(cx, |screen, _| screen.opened.clone().expect("open").1);
        detail.update(cx, |_, cx| cx.emit(DetailEvent::Closed));
        cx.run_until_parked();
        screen.read_with(cx, |screen, _| assert!(screen.opened.is_none()));

        // A record whose game left the library closes alone.
        window
            .update(cx, |screen, window, cx| screen.open(celeste, window, cx))
            .expect("the window");
        data.update(cx, |data, cx| {
            data.rows.retain(|row| row.game_id != celeste);
            data.revision += 1;
            cx.notify();
        });
        cx.run_until_parked();
        screen.read_with(cx, |screen, _| assert!(screen.opened.is_none()));
        draw(cx, window.into());
    }
}
