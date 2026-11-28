//! The whole window, driven as the user drives it.
//!
//! A test opens `AppView` over a library on disk in a temporary directory,
//! with the real use cases on Tokio and the encrypted store of secrets. It
//! clicks where an element is drawn, types into the field that has the focus
//! and presses keys. It reads the result in what the window draws and in the
//! database.
//!
//! GPUI 0.2.2 does not clear the bounds of a selector between two frames: an
//! element that a frame drew stays in the map after it goes. Thus a test finds
//! an element that it waits for by its selector, and it asserts that an element
//! went on the state of the screen or on the database.

use std::future::Future;
use std::time::{Duration, Instant};

use domain::{
    EntryKind, Game, GameId, GameLink, LinkMethod, StoreAccount, StoreAccountId, StoreEntry,
    StoreEntryId, StoreId,
};
use gpui::{
    AppContext, Bounds, Entity, Modifiers, Pixels, ScrollDelta, ScrollWheelEvent, TestAppContext,
    VisualTestContext, WindowHandle, px, size,
};
use storage::Database;
use storage::repositories::{
    GameLinkRepository, GameRepository, StoreAccountRepository, StoreEntryRepository,
};
use time::OffsetDateTime;

use crate::ui::app::AppView;
use crate::ui::backend::Backend;
use crate::ui::data::Data;
use crate::ui::testing::init;

/// The size of the window of the tests. Taller than the window of the
/// application, so that a record shows its save button with no scroll.
const WINDOW: (f32, f32) = (1400., 1600.);

/// How long a test waits for a state before it fails.
const PATIENCE: Duration = Duration::from_secs(20);

pub struct E2e {
    pub cx: VisualTestContext,
    pub window: WindowHandle<AppView>,
    pub view: Entity<AppView>,
    pub db: Database,
    runtime: tokio::runtime::Handle,
    _dir: tempfile::TempDir,
}

impl E2e {
    /// Opens the window over a library that `seed` writes first. The window
    /// is drawn when the first read of the library ended.
    pub fn start<F, Fut>(cx: &mut TestAppContext, seed: F) -> Self
    where
        F: FnOnce(Database) -> Fut,
        Fut: Future<Output = ()>,
    {
        let dir = init(cx);
        cx.update(crate::ui::bind_keys);
        let (db, runtime) = cx.update(|cx| (Backend::state(cx).db.clone(), Backend::runtime(cx)));
        runtime.block_on(seed(db.clone()));

        let window = cx.add_window(AppView::new);
        let view = window.root(cx).expect("the root view");
        let cx = VisualTestContext::from_window(window.into(), cx);
        cx.simulate_resize(size(px(WINDOW.0), px(WINDOW.1)));
        let mut e2e = Self {
            cx,
            window,
            view,
            db,
            runtime,
            _dir: dir,
        };
        e2e.wait_for("the first read of the library", |e2e| {
            e2e.data(|data| data.info.is_some())
        });
        e2e.draw();
        e2e
    }

    /// Draws one frame. A panic in a `render`, a layout or a paint shows here.
    pub fn draw(&mut self) {
        self.cx.run_until_parked();
        self.cx
            .update_window(self.window.into(), |_, window, cx| {
                window.draw(cx).clear();
            })
            .expect("the window is open");
        self.cx.run_until_parked();
    }

    /// The bounds of an element that the window drew.
    pub fn bounds(&mut self, selector: &'static str) -> Bounds<Pixels> {
        self.draw();
        self.cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("the window did not draw `{selector}`"))
    }

    /// Whether a frame drew the element. See the module: true stays true.
    pub fn drew(&mut self, selector: &'static str) -> bool {
        self.draw();
        self.cx.debug_bounds(selector).is_some()
    }

    /// Clicks the centre of an element, and draws the frame after it.
    pub fn click(&mut self, selector: &'static str) {
        let at = self.bounds(selector).center();
        let viewport = self.cx.update(|window, _| window.viewport_size());
        assert!(
            at.x < viewport.width && at.y < viewport.height,
            "`{selector}` is out of the window at {at:?}: scroll to it first"
        );
        self.cx.simulate_click(at, Modifiers::none());
        self.draw();
    }

    /// Turns the wheel over `region` until `target` is inside it: a control
    /// at the end of a panel that scrolls.
    pub fn scroll_to(&mut self, target: &'static str, region: &'static str) {
        for _ in 0..50 {
            let place = self.bounds(region);
            let at = self.bounds(target).center();
            if place.contains(&at) {
                return;
            }
            let down = at.y > place.bottom();
            self.cx.simulate_event(ScrollWheelEvent {
                position: place.center(),
                delta: ScrollDelta::Pixels(gpui::point(
                    px(0.),
                    px(if down { -120. } else { 120. }),
                )),
                ..Default::default()
            });
            self.draw();
        }
        panic!("`{target}` did not come into `{region}`");
    }

    /// Clicks a point that no element of the content holds: the top left
    /// corner of the window, on the scrim of a modal.
    pub fn click_corner(&mut self) {
        self.cx
            .simulate_click(gpui::point(px(2.), px(2.)), Modifiers::none());
        self.draw();
    }

    /// Clicks a field and writes in it, as with the keyboard.
    pub fn type_into(&mut self, selector: &'static str, text: &str) {
        self.click(selector);
        self.cx.simulate_input(text);
        self.draw();
    }

    /// Presses keys, as `simulate_keystrokes` writes them: `"escape"`,
    /// `"down enter"`.
    pub fn press(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
        self.draw();
    }

    /// Opens the list of choices `name` and takes the choice `option`. The
    /// selectors are the ones of `Select::named`.
    pub fn choose(&mut self, trigger: &'static str, option: &'static str) {
        self.click(trigger);
        self.click(option);
    }

    /// Lets the use cases on Tokio end and their results reach the window,
    /// until `done` is true.
    pub fn wait_for(&mut self, what: &str, mut done: impl FnMut(&mut Self) -> bool) {
        let started = Instant::now();
        loop {
            self.cx.run_until_parked();
            if done(self) {
                return;
            }
            assert!(started.elapsed() < PATIENCE, "{what} did not come");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Waits until the window drew the element.
    pub fn wait_to_draw(&mut self, selector: &'static str) {
        self.wait_for(selector, |e2e| e2e.drew(selector));
    }

    /// Reads the data that the screens share.
    pub fn data<T>(&mut self, read: impl FnOnce(&Data) -> T) -> T {
        let data = self.view.read_with(&self.cx, |view, _| view.data_entity());
        data.read_with(&self.cx, |data, _| read(data))
    }

    /// Reads the root view.
    pub fn app<T>(&mut self, read: impl FnOnce(&AppView, &gpui::App) -> T) -> T {
        self.view.read_with(&self.cx, read)
    }

    /// Runs a future on the runtime of the application: a question to the
    /// database after a click.
    pub fn block_on<T>(&self, future: impl Future<Output = T>) -> T {
        self.runtime.block_on(future)
    }
}

/// A Steam account, read now: the automatic synchronisation does not start.
pub async fn steam_account(db: &Database) -> StoreAccountId {
    StoreAccountRepository(db)
        .upsert(&StoreAccount {
            id: StoreAccountId::new(),
            store: StoreId::Steam,
            account_ref: "76561190000000000".to_owned(),
            display_name: Some("Player".to_owned()),
            connected_at: OffsetDateTime::now_utc(),
            last_sync_at: Some(OffsetDateTime::now_utc()),
        })
        .await
        .expect("an account")
}

/// One game of a seeded Steam library.
pub struct Seed {
    pub app_id: &'static str,
    pub title: &'static str,
    pub kind: EntryKind,
    pub genres: &'static [&'static str],
}

pub const fn owned(
    app_id: &'static str,
    title: &'static str,
    genres: &'static [&'static str],
) -> Seed {
    Seed {
        app_id,
        title,
        kind: EntryKind::Owned,
        genres,
    }
}

pub const fn wished(app_id: &'static str, title: &'static str) -> Seed {
    Seed {
        app_id,
        title,
        kind: EntryKind::Wishlist,
        genres: &[],
    }
}

/// Records with one copy each in the Steam account, linked for sure. The
/// links are written in one call: `rebuild_auto` replaces all of the
/// automatic links.
pub async fn steam_library(db: &Database, account: StoreAccountId, games: &[Seed]) -> Vec<GameId> {
    let mut ids = Vec::new();
    let mut entries = Vec::new();
    let mut links = Vec::new();
    for game in games {
        let record = Game {
            id: GameId::new(),
            canonical_title: game.title.to_owned(),
            sort_title: game.title.to_lowercase(),
            igdb_id: None,
            cover_url: None,
            summary: None,
            released_at: None,
            genres: game
                .genres
                .iter()
                .map(|genre| (*genre).to_owned())
                .collect(),
        };
        GameRepository(db).upsert(&record).await.expect("a record");
        let entry = StoreEntry {
            id: StoreEntryId::new(),
            account_id: account,
            store: StoreId::Steam,
            store_app_id: game.app_id.to_owned(),
            kind: game.kind,
            title: game.title.to_owned(),
            playtime_minutes: (game.kind == EntryKind::Owned).then_some(90),
            acquired_at: None,
            cover_url: None,
            store_url: None,
            raw: serde_json::json!({}),
        };
        links.push(GameLink {
            game_id: record.id,
            store_entry_id: entry.id,
            confidence: 1.0,
            method: LinkMethod::Auto,
        });
        entries.push(entry);
        ids.push(record.id);
    }
    StoreEntryRepository(db)
        .upsert_many(&entries)
        .await
        .expect("the copies");
    GameLinkRepository(db)
        .rebuild_auto(&links)
        .await
        .expect("the links");
    ids
}
