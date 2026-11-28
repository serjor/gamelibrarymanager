//! The wished-for games, sorted by discount unless the user selects another
//! column, and with filters of their own.
//!
//! It is the only screen that speaks not about what you have but about what it
//! would cost to have it, and thus it is not a third view mode of the library:
//! it does not read the library filters and it makes its own division, as
//! "Today" does.
//!
//! What it shows about each game is what is necessary to decide a purchase and
//! nothing else: what it costs today, where, and whether that is really
//! inexpensive. A −60 % tells you nothing alone; beside its all-time low, it
//! does.
//!
//! The link goes to the page of the game in ITAD and not to the offer. That is
//! not an unnecessary step: the offer points to a store that can be any store
//! — Fanatical, Humble, any of them — and the window can open only the
//! addresses that the allow-list has. The ITAD page lists all of them and it
//! is one host.
//!
//! "On Luna" is the other half of the decision: a game that Prime already
//! includes on Luna is a game that you do not need to buy to play. "Steam
//! Family" is the same half: a member of your family owns it and can lend it.
//! The marks come in the row from the storage, and this screen only shows
//! them.

mod form;

use domain::{ManualWish, ManualWishId, PlatformFamily};
use gpui::{
    AnyElement, App, Context, Div, Entity, EventEmitter, Focusable, FontWeight, Pixels,
    ScrollStrategy, SharedString, Subscription, UniformListScrollHandle, Window, div, prelude::*,
    px, uniform_list,
};
use storage::repositories::{LibraryRow, PriceRow};

pub use form::{FormEvent, ManualWishForm};

use crate::commands::manual_wish::{remove_manual_wish, update_manual_wish};
use crate::error::AppError;
use crate::state::AppState;
use crate::ui::app::Escape;
use crate::ui::data::{Data, change_wish};
use crate::ui::game::{family_mark, luna_mark};
use crate::ui::kit::{
    Button, InputEvent, Select, SelectEvent, SelectOption, TextInput, error_text, hint, modal,
};
use crate::ui::links;
use crate::ui::theme::{E_1, E_2, E_3, E_4, E_5, E_7, T_L, T_M, T_S, T_XS, theme};
use crate::view::family::family_label;
use crate::view::format::date_time;
use crate::view::luna::luna_catalogue_label;
use crate::view::prices::{Wish, at_all_time_low, money, wishes};
use crate::view::wishlist::{
    LunaFilter, PriceFilter, WishFilters, WishSort, WishSortField, apply_wish_filters,
    apply_wish_sort, collect_wish_devices, collect_wish_stores, first_direction,
};

/// The base of the ITAD pages. It is written as a constant and the slug is
/// added to it, because the allow-list of the links is examined against the
/// start of the address.
const ITAD_GAME_URL: &str = "https://isthereanydeal.com/game/";

/// The families of devices, in the order in which a list shows them.
pub(crate) const FAMILIES: [(PlatformFamily, &str); 5] = [
    (PlatformFamily::Pc, "PC"),
    (PlatformFamily::Playstation, "PlayStation"),
    (PlatformFamily::Xbox, "Xbox"),
    (PlatformFamily::Nintendo, "Nintendo"),
    (PlatformFamily::Other, "Other"),
];

/// The columns that sort, with their width. The game has no width: it takes
/// what stays.
const COLUMNS: [(WishSortField, &str, Option<f32>); 5] = [
    (WishSortField::Title, "Game", None),
    (WishSortField::Price, "Best price", Some(144.)),
    (WishSortField::Discount, "Discount", Some(112.)),
    (WishSortField::Low, "All-time low", Some(144.)),
    (WishSortField::Year, "Low of the year", Some(128.)),
];

/// The width of the last column, which has the link to ITAD.
const LINK_COLUMN: f32 = 128.;

/// The maximum of the table: 96rem, as the table of the library. The table
/// has it and the list that scrolls does not, so that the space at the side
/// still answers the wheel.
const TABLE_MAX: f32 = 1536.;

/// The height of a row. All of the rows of a virtual list have one height:
/// the game has two lines, and a third one for the devices when a game of the
/// list has a wish that the user added by hand.
const ROW_HEIGHT: f32 = 56.;
const ROW_HEIGHT_WITH_DEVICES: f32 = 96.;

/// What the wishlist asks the application to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WishlistEvent {
    /// Open the setup screen of ITAD.
    SetupItad,
}

/// The name of a wish for a device: its model, or the name of its family when
/// the user gave no model.
pub fn device_label(family: PlatformFamily, model: &str) -> String {
    if !model.is_empty() {
        return model.to_owned();
    }
    FAMILIES
        .iter()
        .find(|(item, _)| *item == family)
        .map_or(family.as_str(), |(_, label)| label)
        .to_owned()
}

/// The family that a value of a list names. A value that names none is "PC",
/// the first of the list.
fn family_from(value: &str) -> PlatformFamily {
    FAMILIES
        .iter()
        .map(|(family, _)| *family)
        .find(|family| family.as_str() == value)
        .unwrap_or(PlatformFamily::Pc)
}

/// The families as the choices of a list.
fn family_options() -> Vec<SelectOption> {
    FAMILIES
        .iter()
        .map(|(family, label)| SelectOption::new(family.as_str(), *label))
        .collect()
}

/// The numbers of the line above the list.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Counts {
    wished: usize,
    with_price: usize,
    on_luna: usize,
    in_family: usize,
    /// Whether a wish can get a price: a wish of a store, or a wish by hand
    /// for a PC. The prices are prices of PC stores.
    has_price_targets: bool,
    /// When the prices were read. A price from one week ago is no longer a
    /// price, and with no date there is no way to know whether what you see
    /// still applies.
    captured: i64,
    /// Whether a game of the list has a wish that the user added by hand.
    has_devices: bool,
}

impl Counts {
    fn of(rows: &[LibraryRow], prices: &[PriceRow], list: &[Wish]) -> Self {
        let games = || list.iter().map(|wish| wish.game(rows));
        Self {
            wished: list.len(),
            with_price: list.iter().filter(|wish| wish.price.is_some()).count(),
            on_luna: games().filter(|game| game.luna.is_some()).count(),
            in_family: games().filter(|game| game.steam_family.is_some()).count(),
            has_price_targets: games().any(|game| {
                !game.wishlist_stores.is_empty()
                    || game
                        .manual_wishes
                        .iter()
                        .any(|wish| wish.family == PlatformFamily::Pc)
            }),
            captured: prices
                .iter()
                .map(|price| price.captured_at)
                .fold(0, i64::max),
            has_devices: games().any(|game| !game.manual_wishes.is_empty()),
        }
    }

    /// The line that says what the list has. `luna` and `family` say whether
    /// each of the two is switched on: with it off its number says nothing.
    fn line(&self, luna: bool, family: bool) -> String {
        let mut line = format!("{} wished for", self.wished);
        if self.with_price > 0 {
            line.push_str(&format!(" · {} with a price", self.with_price));
        }
        if luna {
            line.push_str(&format!(" · {} on Luna", self.on_luna));
        }
        if family {
            line.push_str(&format!(" · {} in your Steam family", self.in_family));
        }
        if self.captured > 0 {
            line.push_str(&format!(" · read on {}", date_time(self.captured)));
        }
        line
    }
}

/// The line under the title of a game: the stores that have it on a wishlist.
///
/// You have it and you still want it: that occurs when you want it in a
/// different store, and to see it here with no explanation looks like a
/// defect.
fn stores_line(game: &LibraryRow) -> String {
    let mut line = String::new();
    if !game.wishlist_stores.is_empty() {
        line.push_str(&format!(
            "Store wishlist: {}",
            game.wishlist_stores.join(" · ")
        ));
    }
    if !game.owned_stores.is_empty() {
        line.push_str(&format!(
            " · you already have it in {}",
            game.owned_stores.join(", ")
        ));
    }
    line
}

/// How many games the filters show, of how many.
fn filter_count(shown: usize, total: usize) -> String {
    if shown == total {
        format!("{total} games")
    } else {
        format!("{shown} of {total}")
    }
}

/// A click on the column that already sorts inverts the direction; a change
/// of column starts in the direction that the column is read in.
fn next_sort(current: WishSort, field: WishSortField) -> WishSort {
    WishSort {
        field,
        desc: if current.field == field {
            !current.desc
        } else {
            first_direction(field)
        },
    }
}

/// The title of the empty screen. The stores can give wished-for copies of
/// which none has a record yet, and that is not an empty wishlist.
fn empty_title(copies: i64) -> &'static str {
    if copies > 0 {
        "Records need matching"
    } else {
        "Wishlist is empty"
    }
}

fn empty_text(copies: i64) -> String {
    if copies > 0 {
        format!(
            "The stores gave {copies} wished-for copies, but none of them has a record yet: \
             this screen shows records, thus it is empty. Click \"Match\" and let it finish; \
             then come back here."
        )
    } else {
        "There is no game in your wishlist. Add a wanted game for a device, or synchronise a \
         store."
            .to_owned()
    }
}

/// The values of the list of the filter by price.
const PRICE_FILTERS: [(PriceFilter, &str, &str); 4] = [
    (PriceFilter::Priced, "priced", "With a price"),
    (PriceFilter::Discounted, "discounted", "Discounted"),
    (PriceFilter::Low, "low", "At its all-time low"),
    (PriceFilter::NoPrice, "none", "No price"),
];

fn price_filter_from(value: &str) -> Option<PriceFilter> {
    PRICE_FILTERS
        .iter()
        .find(|(_, name, _)| *name == value)
        .map(|(filter, _, _)| *filter)
}

fn luna_filter_from(value: &str) -> Option<LunaFilter> {
    match value {
        "on" => Some(LunaFilter::On),
        "off" => Some(LunaFilter::Off),
        _ => None,
    }
}

fn store_options(stores: &[String]) -> Vec<SelectOption> {
    std::iter::once(SelectOption::new("", "All of the stores"))
        .chain(
            stores
                .iter()
                .map(|store| SelectOption::new(store.clone(), store.clone())),
        )
        .collect()
}

/// The families that a wish of the list has, in the order of [`FAMILIES`].
fn device_options(devices: &[PlatformFamily]) -> Vec<SelectOption> {
    std::iter::once(SelectOption::new("", "Any device"))
        .chain(
            FAMILIES
                .iter()
                .filter(|(family, _)| devices.contains(family))
                .map(|(family, label)| SelectOption::new(family.as_str(), *label)),
        )
        .collect()
}

/// The wish that the user changes at this moment, and its two fields.
struct Editing {
    wish_id: ManualWishId,
    family: Entity<Select>,
    model: Entity<TextInput>,
    _subscriptions: [Subscription; 2],
}

pub struct WishlistScreen {
    data: Entity<Data>,
    /// The revision of the data that the lists below were made from.
    seen_revision: Option<u64>,
    /// All of the wishes, and the ones that the filters show, in order. They
    /// are positions in the rows and the prices of `seen_revision`.
    list: Vec<Wish>,
    visible: Vec<Wish>,
    stores: Vec<String>,
    devices: Vec<PlatformFamily>,
    counts: Counts,
    filters: WishFilters,
    sort: WishSort,
    search: Entity<TextInput>,
    store_select: Entity<Select>,
    device_select: Entity<Select>,
    price_select: Entity<Select>,
    luna_select: Entity<Select>,
    error: Option<String>,
    form: Option<Entity<ManualWishForm>>,
    form_subscription: Option<Subscription>,
    editing: Option<Editing>,
    saving: bool,
    scroll: UniformListScrollHandle,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<WishlistEvent> for WishlistScreen {}

impl WishlistScreen {
    pub fn new(data: Entity<Data>, _window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| TextInput::new(cx).placeholder("Search in the wishlist"));
        let store_select = cx.new(|_| Select::new(store_options(&[]), ""));
        let device_select = cx.new(|_| Select::new(device_options(&[]), ""));
        let price_select = cx.new(|_| {
            Select::new(
                std::iter::once(SelectOption::new("", "Any price"))
                    .chain(
                        PRICE_FILTERS
                            .iter()
                            .map(|(_, value, label)| SelectOption::new(*value, *label)),
                    )
                    .collect(),
                "",
            )
        });
        let luna_select = cx.new(|_| {
            Select::new(
                vec![
                    SelectOption::new("", "With or without Luna"),
                    SelectOption::new("on", "On Luna"),
                    SelectOption::new("off", "Not on Luna"),
                ],
                "",
            )
        });

        let subscriptions = vec![
            cx.observe(&data, |this, _, cx| {
                this.sync(cx);
                cx.notify();
            }),
            cx.subscribe(&search, |this, search, event: &InputEvent, cx| {
                if *event == InputEvent::Changed {
                    let text = search.read(cx).text().to_owned();
                    this.change_filters(cx, |filters| filters.search = text);
                }
            }),
            cx.subscribe(&store_select, |this, _, event: &SelectEvent, cx| {
                let SelectEvent::Changed(value) = event;
                let store = (!value.is_empty()).then(|| value.to_string());
                this.change_filters(cx, |filters| filters.store = store);
            }),
            cx.subscribe(&device_select, |this, _, event: &SelectEvent, cx| {
                let SelectEvent::Changed(value) = event;
                let device = (!value.is_empty()).then(|| family_from(value));
                this.change_filters(cx, |filters| filters.device = device);
            }),
            cx.subscribe(&price_select, |this, _, event: &SelectEvent, cx| {
                let SelectEvent::Changed(value) = event;
                let price = price_filter_from(value);
                this.change_filters(cx, |filters| filters.price = price);
            }),
            cx.subscribe(&luna_select, |this, _, event: &SelectEvent, cx| {
                let SelectEvent::Changed(value) = event;
                let luna = luna_filter_from(value);
                this.change_filters(cx, |filters| filters.luna = luna);
            }),
        ];

        let mut this = Self {
            data,
            seen_revision: None,
            list: Vec::new(),
            visible: Vec::new(),
            stores: Vec::new(),
            devices: Vec::new(),
            counts: Counts::default(),
            filters: WishFilters::default(),
            sort: WishSort::default(),
            search,
            store_select,
            device_select,
            price_select,
            luna_select,
            error: None,
            form: None,
            form_subscription: None,
            editing: None,
            saving: false,
            scroll: UniformListScrollHandle::new(),
            _subscriptions: subscriptions,
        };
        this.sync(cx);
        this
    }

    /// Makes the lists again if the rows or the prices changed. The lists
    /// hold positions, thus they are good for one revision only.
    fn sync(&mut self, cx: &mut Context<Self>) {
        let (revision, luna_on) = {
            let data = self.data.read(cx);
            (data.revision, luna_settings(data).is_some())
        };
        // With Luna switched off no game has the mark, and its list of choices
        // is not there: a filter that you cannot see must not stay.
        let luna_went = !luna_on && self.filters.luna.is_some();
        if self.seen_revision == Some(revision) && !luna_went {
            return;
        }
        self.seen_revision = Some(revision);

        {
            let data = self.data.read(cx);
            self.list = wishes(&data.rows, &data.prices);
            self.stores = collect_wish_stores(&data.rows, &self.list);
            self.devices = collect_wish_devices(&data.rows, &self.list);
            self.counts = Counts::of(&data.rows, &data.prices, &self.list);
        }

        // The same rule for a store and a device that the list no longer has.
        if self
            .filters
            .store
            .as_ref()
            .is_some_and(|store| !self.stores.contains(store))
        {
            self.filters.store = None;
            self.store_select
                .update(cx, |select, cx| select.set_value("", cx));
        }
        if self
            .filters
            .device
            .is_some_and(|device| !self.devices.contains(&device))
        {
            self.filters.device = None;
            self.device_select
                .update(cx, |select, cx| select.set_value("", cx));
        }
        if luna_went {
            self.filters.luna = None;
            self.luna_select
                .update(cx, |select, cx| select.set_value("", cx));
        }
        let stores = store_options(&self.stores);
        self.store_select
            .update(cx, |select, cx| select.set_options(stores, cx));
        let devices = device_options(&self.devices);
        self.device_select
            .update(cx, |select, cx| select.set_options(devices, cx));

        self.refresh_visible(cx);
    }

    fn refresh_visible(&mut self, cx: &App) {
        let data = self.data.read(cx);
        let filtered = apply_wish_filters(&data.rows, &data.prices, &self.list, &self.filters);
        self.visible = apply_wish_sort(&data.rows, &data.prices, &filtered, self.sort);
    }

    fn change_filters(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut WishFilters)) {
        change(&mut self.filters);
        self.refresh_visible(cx);
        // A different list starts at its start.
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
        cx.notify();
    }

    fn clear_filters(&mut self, cx: &mut Context<Self>) {
        self.search.update(cx, |search, cx| search.set_text("", cx));
        for select in [
            &self.store_select,
            &self.device_select,
            &self.price_select,
            &self.luna_select,
        ] {
            select.update(cx, |select, cx| select.set_value("", cx));
        }
        self.change_filters(cx, |filters| *filters = WishFilters::default());
    }

    fn sort_by(&mut self, field: WishSortField, cx: &mut Context<Self>) {
        self.sort = next_sort(self.sort, field);
        self.refresh_visible(cx);
        cx.notify();
    }

    fn open_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let data = self.data.clone();
        let form = cx.new(|cx| ManualWishForm::new(data, cx));
        self.form_subscription = Some(cx.subscribe(&form, |this, _, event: &FormEvent, cx| {
            let FormEvent::Closed = event;
            this.close_form(cx);
        }));
        form.read(cx).focus_first(window, cx);
        self.form = Some(form);
        cx.notify();
    }

    fn close_form(&mut self, cx: &mut Context<Self>) {
        self.form = None;
        self.form_subscription = None;
        cx.notify();
    }

    fn open_itad(&mut self, slug: &str, cx: &mut Context<Self>) {
        let url = format!("{ITAD_GAME_URL}{slug}/info/");
        if !links::open(&url, cx) {
            self.error = Some(format!(
                "Could not open {url}: it is not a page that the application opens"
            ));
            cx.notify();
        }
    }

    fn start_edit(&mut self, wish: &ManualWish, window: &mut Window, cx: &mut Context<Self>) {
        let family = cx.new(|_| Select::new(family_options(), wish.family.as_str()));
        let text = wish.model.clone();
        let model = cx.new(|cx| TextInput::new(cx).with_text(text));
        let wish_id = wish.id;
        let subscriptions = [
            // "Save" depends on the two fields, thus the row draws again when
            // one of them changes.
            cx.subscribe(&family, |_, _, _: &SelectEvent, cx| cx.notify()),
            cx.subscribe(
                &model,
                move |this, model, event: &InputEvent, cx| match event {
                    InputEvent::Changed => {
                        let cut = form::cut_to(model.read(cx).text(), form::MODEL_MAX);
                        if let Some(cut) = cut {
                            model.update(cx, |model, cx| model.set_text(cut, cx));
                        }
                        cx.notify();
                    }
                    InputEvent::Submitted => this.save_edit(wish_id, cx),
                    InputEvent::Up | InputEvent::Down => {}
                },
            ),
        ];
        window.focus(&model.focus_handle(cx));
        self.editing = Some(Editing {
            wish_id,
            family,
            model,
            _subscriptions: subscriptions,
        });
        self.error = None;
        cx.notify();
    }

    /// The family and the model of the fields, if `wish_id` is the wish that
    /// the user changes.
    fn edited(&self, wish_id: ManualWishId, cx: &App) -> Option<(PlatformFamily, String)> {
        let editing = self.editing.as_ref().filter(|e| e.wish_id == wish_id)?;
        Some((
            family_from(editing.family.read(cx).value()),
            editing.model.read(cx).text().to_owned(),
        ))
    }

    fn save_edit(&mut self, wish_id: ManualWishId, cx: &mut Context<Self>) {
        let Some((family, model)) = self.edited(wish_id, cx) else {
            return;
        };
        if self.saving || (family == PlatformFamily::Other && model.trim().is_empty()) {
            return;
        }
        let id = wish_id.as_uuid().to_string();
        self.change(cx, move |state| async move {
            update_manual_wish(&state, id, family, model).await
        });
    }

    fn remove(&mut self, wish_id: ManualWishId, cx: &mut Context<Self>) {
        if self.saving {
            return;
        }
        let id = wish_id.as_uuid().to_string();
        self.change(cx, move |state| async move {
            remove_manual_wish(&state, id).await
        });
    }

    /// Runs a change of a wish. While it runs no other change starts; when it
    /// ends well the fields close, and when it fails they stay with what the
    /// user wrote and the reason shows.
    fn change<Fut>(
        &mut self,
        cx: &mut Context<Self>,
        work: impl FnOnce(std::sync::Arc<AppState>) -> Fut,
    ) where
        Fut: Future<Output = Result<LibraryRow, AppError>> + Send + 'static,
    {
        self.saving = true;
        self.error = None;
        cx.notify();
        let data = self.data.clone();
        change_wish(&data, cx, work, |this: &mut Self, result, cx| {
            this.saving = false;
            match result {
                Ok(()) => this.editing = None,
                Err(error) => this.error = Some(error),
            }
            cx.notify();
        });
    }

    fn row_height(&self) -> Pixels {
        px(if self.counts.has_devices {
            ROW_HEIGHT_WITH_DEVICES
        } else {
            ROW_HEIGHT
        })
    }

    // ---- The pieces --------------------------------------------------------

    /// The bar is always shown, also with an empty list. It is where the only
    /// door to the ITAD key lives, and to hide it until there were wished-for
    /// games left a user who had not yet synchronised with no way to configure
    /// it.
    fn render_bar(&self, cx: &Context<Self>) -> Div {
        let data = self.data.read(cx);
        let luna = luna_settings(data);
        let family = data.steam_family.as_ref().and_then(|v| v.settings.as_ref());
        let busy = data.busy.is_some();

        let summary = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(256.))
            .child(
                hint(self.counts.line(luna.is_some(), family.is_some()), cx)
                    .debug_selector(|| "wishlist-summary".to_owned()),
            )
            .children(luna.map(|luna| hint(luna_catalogue_label(luna), cx)))
            // Why the automatic refresh of Luna failed. It is a hint and not
            // an error: the marks of the last catalogue stay, and the list
            // operates the same.
            .children(data.luna_notice.clone().map(|notice| hint(notice, cx)))
            .children(family.map(|family| hint(family_label(family), cx)));

        let mut actions = div().flex().items_center().justify_end().gap(E_3).child(
            Button::new(
                "wishlist-add",
                if self.form.is_some() {
                    "Close form"
                } else {
                    "Add wanted game"
                },
            )
            .disabled(busy || self.saving)
            .on_click(cx.listener(|this, _, window, cx| {
                if this.form.is_some() {
                    this.close_form(cx);
                } else {
                    this.open_form(window, cx);
                }
            })),
        );
        if data.has_itad {
            // With an empty list there is nothing to ask about, thus the
            // button does not appear: a button that can do nothing is a false
            // promise.
            if self.counts.has_price_targets {
                actions = actions.child(
                    Button::new(
                        "wishlist-refresh",
                        if busy {
                            "Reading prices…"
                        } else {
                            "Update the prices"
                        },
                    )
                    .disabled(busy)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.data.update(cx, |data, cx| data.refresh_prices(cx));
                    })),
                );
            }
        } else {
            // With no key the list operates in the same way, only with no
            // prices. The interface says that, and not as an error: it is not
            // an error, in the same way as no IGDB is not an error.
            actions = actions.child(
                div()
                    .flex()
                    .items_center()
                    .gap(E_1)
                    .child(hint(
                        "No prices: an ITAD key is necessary, and it is free.",
                        cx,
                    ))
                    .child(
                        div()
                            .text_size(T_S)
                            .debug_selector(|| "wishlist-setup-itad".to_owned())
                            .child(
                                Button::new("wishlist-setup-itad", "Configure ITAD")
                                    .link()
                                    .on_click(cx.listener(|_, _, _, cx| {
                                        cx.emit(WishlistEvent::SetupItad);
                                    })),
                            ),
                    ),
            );
        }

        toolbar(cx).child(summary).child(actions)
    }

    /// The filters of the wishlist. They look as the library filters look, so
    /// that the two bars are the same. A list that has nothing to choose does
    /// not appear: with no manual wish there is no device to filter by, and
    /// with Luna switched off no game has the mark.
    fn render_filters(&self, cx: &Context<Self>) -> Div {
        let luna_on = luna_settings(self.data.read(cx)).is_some();
        let field = |label: &'static str, select: &Entity<Select>| {
            div()
                .flex()
                .flex_col()
                .gap(E_1)
                .child(filter_label(label, cx))
                .child(select.clone())
        };

        let mut set = div().flex().flex_wrap().items_end().gap(E_3);
        if !self.stores.is_empty() {
            set = set.child(field("Store", &self.store_select));
        }
        if !self.devices.is_empty() {
            set = set.child(field("Device", &self.device_select));
        }
        set = set.child(field("Price", &self.price_select));
        if luna_on {
            set = set.child(field("Luna", &self.luna_select));
        }

        toolbar(cx)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(240.))
                    .gap(E_1)
                    .child(filter_label("Search", cx))
                    .child(self.search.clone()),
            )
            .child(set)
            .child(
                div()
                    .flex_none()
                    .py(E_2)
                    .text_size(T_S)
                    .text_color(theme(cx).colours.text_muted)
                    .debug_selector(|| "wishlist-filter-count".to_owned())
                    .child(filter_count(self.visible.len(), self.list.len())),
            )
    }

    /// The headers are buttons that sort, as in the library table.
    fn render_header(&self, cx: &Context<Self>) -> Div {
        let theme = theme(cx);
        let colours = &theme.colours;
        let hover = colours.surface_accent;
        let mut header = div()
            .flex()
            .flex_none()
            .w_full()
            .max_w(px(TABLE_MAX))
            .bg(colours.surface_sunken)
            .border_b_2()
            .border_color(colours.border_strong)
            .text_size(T_XS)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(colours.text_muted);
        for (index, (field, label, width)) in COLUMNS.into_iter().enumerate() {
            let sorted = self.sort.field == field;
            // The arrow says the direction, as the old header said it.
            let text = match (sorted, self.sort.desc) {
                (false, _) => label.to_uppercase(),
                (true, true) => format!("{} ↓", label.to_uppercase()),
                (true, false) => format!("{} ↑", label.to_uppercase()),
            };
            let cell = div()
                .id(("wish-sort", index))
                .debug_selector(move || format!("wish-sort-{index}"))
                .flex()
                .px(E_3)
                .py(E_2)
                .cursor_pointer()
                .hover(move |style| style.bg(hover))
                .when(sorted, |cell| cell.text_color(colours.text))
                .child(text)
                .on_click(cx.listener(move |this, _, _, cx| this.sort_by(field, cx)));
            header = header.child(match width {
                Some(width) => cell.flex_none().w(px(width)).justify_end(),
                None => cell.flex_1().min_w_0(),
            });
        }
        header.child(div().flex_none().w(px(LINK_COLUMN)))
    }

    fn render_row(&self, index: usize, cx: &Context<Self>) -> AnyElement {
        let theme = theme(cx);
        let colours = &theme.colours;
        let data = self.data.read(cx);
        let height = self.row_height();
        let frame = div()
            .id(("wish-row", index))
            .debug_selector(move || format!("wish-row-{index}"))
            .flex()
            .w_full()
            .h(height);
        // The lists are made before each draw, thus the positions are good.
        // A row that is not there draws an empty row and does not stop the
        // application.
        let Some((game, price)) = self.visible.get(index).and_then(|wish| {
            let game = data.rows.get(wish.game)?;
            Some((game, wish.price.and_then(|at| data.prices.get(at))))
        }) else {
            return frame.into_any_element();
        };

        let hover = colours.surface_accent;
        let mut title_line = div().flex().items_center().gap(E_1).child(
            div()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::SEMIBOLD)
                .child(game.title.clone()),
        );
        title_line = title_line
            .children(luna_mark(("wish-luna", index), game, &self.data, cx))
            .children(family_mark(("wish-family", index), game, &self.data, cx));

        let mut game_cell = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .p(E_3)
            .child(title_line)
            .child(detail(stores_line(game), cx).truncate());
        if !game.manual_wishes.is_empty() {
            game_cell = game_cell.child(self.render_devices(game, cx));
        }

        let cells: [Div; 5] = match price {
            None => [
                number_cell(COLUMNS[1].2).child(detail("no price", cx)),
                number_cell(COLUMNS[2].2).child(detail("—", cx)),
                number_cell(COLUMNS[3].2).child(detail("—", cx)),
                number_cell(COLUMNS[4].2).child(detail("—", cx)),
                number_cell(Some(LINK_COLUMN)),
            ],
            Some(price) => {
                let shop = if price.shops > 1 {
                    format!("{} · {} stores", price.shop, price.shops)
                } else {
                    price.shop.clone()
                };
                let best = number_cell(COLUMNS[1].2)
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(money(price.amount, &price.currency)),
                    )
                    .child(detail(shop, cx).max_w_full().truncate());
                // Each value with its detail below: the store below the
                // price, the price with no discount below the discount. On
                // the same line they do not fit and the block stops reading
                // as a number.
                let discount = if price.cut > 0 {
                    number_cell(COLUMNS[2].2)
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(format!("−{}%", price.cut)),
                        )
                        .child(detail(money(price.regular, &price.currency), cx))
                } else {
                    number_cell(COLUMNS[2].2).child(detail("no discount", cx))
                };
                let low = match price.low_all_time {
                    None => number_cell(COLUMNS[3].2).child(detail("never discounted", cx)),
                    Some(low) => number_cell(COLUMNS[3].2)
                        .child(money(low, &price.currency))
                        // Whether the price today is equal to the all-time
                        // low is the only question that a person who looks at
                        // this screen really asks, thus it is the only value
                        // in colour here.
                        .when(at_all_time_low(price), |cell| {
                            cell.child(
                                div()
                                    .text_size(T_XS)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(colours.price_low)
                                    .child("at its low"),
                            )
                        }),
                };
                let year = match price.low_year {
                    None => number_cell(COLUMNS[4].2).child(detail("—", cx)),
                    Some(low) => number_cell(COLUMNS[4].2).child(money(low, &price.currency)),
                };
                let link =
                    number_cell(Some(LINK_COLUMN)).children(price.itad_slug.clone().map(|slug| {
                        Button::new(("wish-itad", index), "See the prices ↗")
                            .link()
                            .on_click(cx.listener(move |this, _, _, cx| this.open_itad(&slug, cx)))
                    }));
                [best, discount, low, year, link]
            }
        };

        frame
            .child(
                div()
                    .flex()
                    .w_full()
                    .max_w(px(TABLE_MAX))
                    .h_full()
                    .overflow_hidden()
                    .border_b_1()
                    .border_color(colours.border)
                    .bg(colours.surface_raised)
                    .hover(move |style| style.bg(hover))
                    .text_size(T_M)
                    .line_height(px(20.))
                    .text_color(colours.text)
                    .child(game_cell)
                    .children(cells),
            )
            .into_any_element()
    }

    /// The devices that the user wants the game for, in one line: the row has
    /// one height. Each one can be changed and removed, and the one that the
    /// user changes shows its two fields in its place.
    fn render_devices(&self, game: &LibraryRow, cx: &Context<Self>) -> Div {
        let mut line = div()
            .flex()
            .items_center()
            .gap(E_4)
            .mt(E_1)
            .overflow_hidden();
        for wish in &game.manual_wishes {
            let wish_id = wish.id;
            let key = wish_id.as_uuid().to_string();
            let id = |part: &str| SharedString::from(format!("wish-{part}-{key}"));
            let mut device = div().flex().flex_none().items_center().gap(E_2);
            if let Some(editing) = self.editing.as_ref().filter(|e| e.wish_id == wish_id) {
                let incomplete = self.edited(wish_id, cx).is_none_or(|(family, model)| {
                    family == PlatformFamily::Other && model.trim().is_empty()
                });
                device = device
                    .child(editing.family.clone())
                    .child(div().w(px(112.)).child(editing.model.clone()))
                    .child(
                        Button::new(id("save"), "Save")
                            .disabled(self.saving || incomplete)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.save_edit(wish_id, cx);
                            })),
                    )
                    .child(
                        Button::new(id("cancel"), "Cancel")
                            .link()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.editing = None;
                                cx.notify();
                            })),
                    );
            } else {
                let wish = wish.clone();
                device = device
                    .child(device_label(wish.family, &wish.model))
                    .child(
                        Button::new(id("edit"), "Edit")
                            .link()
                            .disabled(self.saving)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.start_edit(&wish, window, cx);
                            })),
                    )
                    .child(
                        Button::new(id("remove"), "Remove")
                            .link()
                            .disabled(self.saving)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.remove(wish_id, cx);
                            })),
                    );
            }
            line = line.child(device);
        }
        line
    }

    fn render_empty(&self, cx: &Context<Self>) -> Div {
        let copies = self
            .data
            .read(cx)
            .summary
            .as_ref()
            .map_or(0, |summary| summary.wishlist);
        empty_state(empty_title(copies), cx)
            .debug_selector(|| "wishlist-empty".to_owned())
            .child(hint(empty_text(copies), cx))
    }

    fn render_no_match(&self, cx: &Context<Self>) -> Div {
        empty_state("No game matches the filters", cx)
            .debug_selector(|| "wishlist-no-match".to_owned())
            .child(
                div().flex().text_size(T_S).child(
                    Button::new("wishlist-clear-filters", "Clear the filters")
                        .link()
                        .on_click(cx.listener(|this, _, _, cx| this.clear_filters(cx))),
                ),
            )
    }
}

/// The settings of Luna, or `None` when Luna is switched off.
fn luna_settings(data: &Data) -> Option<&storage::repositories::LunaSettings> {
    data.luna.as_ref().and_then(|view| view.settings.as_ref())
}

/// The frame of a bar of commands: the summary bar and the filter bar.
fn toolbar(cx: &App) -> Div {
    let theme = theme(cx);
    div()
        .flex()
        .flex_none()
        .flex_wrap()
        .items_end()
        .justify_between()
        .gap(E_4)
        .px(E_5)
        .py(E_4)
        .rounded(theme.radius_l)
        .border_1()
        .border_color(theme.colours.border)
        .bg(theme.colours.surface_sunken)
}

/// The name of a filter, above its field.
fn filter_label(text: &'static str, cx: &App) -> Div {
    div()
        .text_size(T_XS)
        .font_weight(FontWeight::BOLD)
        .text_color(theme(cx).colours.text_muted)
        .child(text.to_uppercase())
}

/// The small text under a value of a row.
fn detail(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_size(T_XS)
        .line_height(px(16.))
        .text_color(theme(cx).colours.text_muted)
        .child(text.into())
}

/// A cell of numbers: at the right, and at the top of the row. The cell of
/// the game has two lines and the cells of numbers can have one, and in the
/// centre they would float at the middle height of the row.
fn number_cell(width: Option<f32>) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_none()
        .items_end()
        .w(px(width.unwrap_or(LINK_COLUMN)))
        .p(E_3)
        .whitespace_nowrap()
        .overflow_hidden()
}

/// The card that says why there is no list, and what to do next.
fn empty_state(title: &'static str, cx: &App) -> Div {
    let theme = theme(cx);
    div()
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
                .child(title),
        )
}

impl Render for WishlistScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The data can change between the notice and the draw. The lists hold
        // positions, thus they are checked again here.
        self.sync(cx);

        let mut root = div()
            .id("wishlist")
            .key_context("Wishlist")
            // Escape closes what is open in the row. With nothing open the
            // key goes on to the window.
            .on_action(cx.listener(|this, _: &Escape, _, cx| {
                if this.editing.is_some() {
                    this.editing = None;
                    cx.notify();
                } else {
                    cx.propagate();
                }
            }))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .gap(E_3)
            .child(self.render_bar(cx));

        if let Some(error) = self.error.clone() {
            root = root.child(error_text(error, cx).debug_selector(|| "wishlist-error".to_owned()));
        }

        if self.list.is_empty() {
            root = root.child(self.render_empty(cx));
        } else {
            root = root.child(self.render_filters(cx));
            if self.visible.is_empty() {
                root = root.child(self.render_no_match(cx));
            } else {
                // The one region that scrolls. The header is out of it, thus
                // it stays in its place as a sticky header did.
                root = root.child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .child(self.render_header(cx))
                        .child(
                            uniform_list(
                                "wishlist-rows",
                                self.visible.len(),
                                cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                                    range
                                        .map(|index| this.render_row(index, cx))
                                        .collect::<Vec<_>>()
                                }),
                            )
                            .track_scroll(self.scroll.clone())
                            .flex_1()
                            .min_h_0()
                            .w_full(),
                        ),
                );
            }
        }

        // The form goes on top of the list and does not push it: the list is
        // the one region that scrolls, and a form above it would leave it no
        // height in a low window.
        if let Some(form) = self.form.clone() {
            let this = cx.entity().downgrade();
            root = root.child(modal("manual-wish-modal", form, cx, move |_, cx| {
                let _ = this.update(cx, |this, cx| this.close_form(cx));
            }));
        }
        root
    }
}

#[cfg(test)]
mod tests;
