//! "On sale": the wishlist, sorted by what to do with each wish.
//!
//! The wishes come in fixed groups, in a fixed order: first what not to buy
//! (you own it in another store), then what is free to play (the Steam family
//! or Luna gives it), then the two kinds of discount, then the rest, folded.
//! The order is the decision. There is no filter to set and no column to sort:
//! the old filter bar asked the user to set up a view each time. One search by
//! title stays.
//!
//! It is the only screen that speaks not about what you have but about what it
//! would cost to have it, thus it is not a view mode of the library: it makes
//! its own divisions (`docs/ui/one-state-for-the-two-view-modes.md`). The
//! rules are in `crate::view::wishlist::sale_groups`.
//!
//! A wished-only record is in no other list, thus a click on its title opens
//! its record as a sheet: its status and its notes must stay reachable.
//!
//! The link goes to the page of the game in ITAD and not to the offer: the
//! offer points to a store that can be any store, and the window opens only
//! the addresses of the allow-list. The ITAD page lists all of them and it is
//! one host.

mod form;

use domain::{GameId, ManualWish, ManualWishId, PlatformFamily};
use gpui::{
    AnyElement, App, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, FontWeight,
    ListAlignment, ListState, SharedString, Subscription, Window, div, list, prelude::*, px,
};
use storage::repositories::{LibraryRow, PriceRow};

pub use form::{FormEvent, ManualWishForm};

use crate::commands::manual_wish::{remove_manual_wish, update_manual_wish};
use crate::error::AppError;
use crate::state::AppState;
use crate::ui::app::Escape;
use crate::ui::data::{Data, change_wish, seconds_now};
use crate::ui::game::{family_mark, luna_mark};
use crate::ui::kit::{
    Button, InputEvent, Select, SelectEvent, SelectOption, TextInput, error_text, hint, modal,
};
use crate::ui::language::ActiveLanguage;
use crate::ui::links;
use crate::ui::screens::game_detail::{DetailEvent, GameDetail, Presentation};
use crate::ui::theme::{E_1, E_2, E_3, E_4, E_5, E_7, T_L, T_M, T_S, T_XS, theme};
use crate::view::freshness::age_label;
use crate::view::prices::{PriceVerdict, Wish, money, price_verdict, wishes};
use crate::view::wishlist::{Group, SaleGroup, sale_groups};

/// The base of the ITAD pages. It is written as a constant and the slug is
/// added to it, because the allow-list of the links is examined against the
/// start of the address.
const ITAD_GAME_URL: &str = "https://isthereanydeal.com/game/";

/// The families of devices, in the order in which a list shows them.
pub(crate) const FAMILIES: [PlatformFamily; 5] = [
    PlatformFamily::Pc,
    PlatformFamily::Playstation,
    PlatformFamily::Xbox,
    PlatformFamily::Nintendo,
    PlatformFamily::Other,
];

/// The name of a family of devices. The names of the brands stay as they are;
/// only "Other" is translated.
fn family_label(family: PlatformFamily) -> String {
    match family {
        PlatformFamily::Pc => "PC".to_owned(),
        PlatformFamily::Playstation => "PlayStation".to_owned(),
        PlatformFamily::Xbox => "Xbox".to_owned(),
        PlatformFamily::Nintendo => "Nintendo".to_owned(),
        PlatformFamily::Other => t!("wishlist-family-other"),
    }
}

/// The maximum width of the list: the space at the side still answers the
/// wheel, because the region that scrolls has no maximum.
const LIST_MAX: f32 = 1152.;

/// The width of the block of the price, at the right of a row.
const PRICE_WIDTH: f32 = 240.;

/// What "On sale" asks the application to do.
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
    family_label(family)
}

/// The family that a value of a list names. A value that names none is "PC",
/// the first of the list.
fn family_from(value: &str) -> PlatformFamily {
    FAMILIES
        .iter()
        .copied()
        .find(|family| family.as_str() == value)
        .unwrap_or(PlatformFamily::Pc)
}

/// The families as the choices of a list, in the active language.
fn family_options() -> Vec<SelectOption> {
    FAMILIES
        .iter()
        .map(|family| SelectOption::new(family.as_str(), family_label(*family)))
        .collect()
}

/// The title of a group and why its wishes are in it.
pub(crate) fn group_title(group: SaleGroup) -> (String, String) {
    match group {
        SaleGroup::AlreadyYours => (
            t!("wishlist-group-already-yours"),
            t!("wishlist-group-already-yours-reason"),
        ),
        SaleGroup::WithoutBuying => (
            t!("wishlist-group-without-buying"),
            t!("wishlist-group-without-buying-reason"),
        ),
        SaleGroup::LowestNow => (
            t!("wishlist-group-lowest-now"),
            t!("wishlist-group-lowest-now-reason"),
        ),
        SaleGroup::Discounted => (
            t!("wishlist-group-discounted"),
            t!("wishlist-group-discounted-reason"),
        ),
        SaleGroup::FullPrice => (
            t!("wishlist-group-full-price"),
            t!("wishlist-group-full-price-reason"),
        ),
        SaleGroup::NoPrice => (
            t!("wishlist-group-no-price"),
            t!("wishlist-group-no-price-reason"),
        ),
    }
}

/// Whether a group starts folded: the two last ones, because they say "not
/// now".
pub(crate) fn starts_folded(group: SaleGroup) -> bool {
    matches!(group, SaleGroup::FullPrice | SaleGroup::NoPrice)
}

/// The line at the top: how many wishes, and how old the prices, Luna and the
/// family are.
pub(crate) fn header_line(
    wishes: usize,
    prices: &[PriceRow],
    luna: Option<Option<i64>>,
    family: Option<Option<i64>>,
    now: i64,
) -> String {
    let mut line = t!("wishlist-summary-wishes", count = wishes);
    let mut ages = Vec::new();
    let newest = prices.iter().map(|price| price.captured_at).max();
    ages.push(t!("wishlist-age-prices", age = age_label(newest, now)));
    if let Some(luna) = luna {
        ages.push(t!("wishlist-age-luna", age = age_label(luna, now)));
    }
    if let Some(family) = family {
        ages.push(t!("wishlist-age-family", age = age_label(family, now)));
    }
    line.push(' ');
    line.push_str(&ages.join(" · "));
    line
}

/// The line under the title of a game: the stores that have it on a wishlist.
///
/// You have it and you still want it: that occurs when you want it in a
/// different store, and to see it here with no explanation looks like a
/// defect.
fn stores_line(game: &LibraryRow) -> String {
    let mut line = String::new();
    if !game.wishlist_stores.is_empty() {
        line.push_str(&t!(
            "wishlist-store-wishlist",
            stores = game.wishlist_stores.join(" · ")
        ));
    }
    if !game.owned_stores.is_empty() {
        line.push_str(" · ");
        line.push_str(&t!(
            "wishlist-already-have-in",
            stores = game.owned_stores.join(", ")
        ));
    }
    line
}

/// The title of the empty screen. The stores can give wished-for copies of
/// which none has a record yet, and that is not an empty wishlist.
fn empty_title(copies: i64) -> String {
    if copies > 0 {
        t!("wishlist-empty-needs-matching")
    } else {
        t!("wishlist-empty-title")
    }
}

fn empty_text(copies: i64) -> String {
    if copies > 0 {
        t!("wishlist-empty-needs-matching-text", copies = copies)
    } else {
        t!("wishlist-empty-text")
    }
}

/// One line of the list: the title of a group, or a wish.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Group {
        group: SaleGroup,
        count: usize,
        folded: bool,
    },
    /// A position in [`WishlistScreen::visible`].
    Wish(usize),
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
    /// All of the wishes, in the order of `view::prices::wishes`.
    list: Vec<Wish>,
    /// The groups for the search of this moment.
    groups: Vec<Group>,
    /// The wishes of the groups, in the order in which they are shown, folded
    /// groups included. They are positions in the rows and the prices of
    /// `seen_revision`.
    visible: Vec<Wish>,
    /// The groups that the user opened, of the two that start folded.
    unfolded: Vec<SaleGroup>,
    items: Vec<Item>,
    search: Entity<TextInput>,
    /// The search field is made again when the language changes, and the
    /// subscription of the old field goes with it.
    search_subscription: Subscription,
    error: Option<String>,
    form: Option<Entity<ManualWishForm>>,
    form_subscription: Option<Subscription>,
    editing: Option<Editing>,
    saving: bool,
    /// The record of a wish, open as a sheet.
    opened: Option<(GameId, Entity<GameDetail>)>,
    _opened_subscription: Option<Subscription>,
    focus: FocusHandle,
    rows_state: ListState,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<WishlistEvent> for WishlistScreen {}

impl WishlistScreen {
    pub fn new(data: Entity<Data>, _window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (search, search_subscription) = Self::search_field("", cx);
        let subscriptions = vec![
            cx.observe(&data, |this, _, cx| {
                this.sync(cx);
                cx.notify();
            }),
            cx.observe_global::<ActiveLanguage>(|this, cx| this.relabel(cx)),
        ];

        let mut this = Self {
            data,
            seen_revision: None,
            list: Vec::new(),
            groups: Vec::new(),
            visible: Vec::new(),
            unfolded: Vec::new(),
            items: Vec::new(),
            search,
            search_subscription,
            error: None,
            form: None,
            form_subscription: None,
            editing: None,
            saving: false,
            opened: None,
            _opened_subscription: None,
            focus: cx.focus_handle(),
            rows_state: ListState::new(0, ListAlignment::Top, px(480.)),
            _subscriptions: subscriptions,
        };
        this.sync(cx);
        this
    }

    /// The search field, with `text` in it. A field cannot change its
    /// placeholder, thus a new language needs a new field.
    fn search_field(text: &str, cx: &mut Context<Self>) -> (Entity<TextInput>, Subscription) {
        let text = text.to_owned();
        let search = cx.new(|cx| {
            TextInput::new(cx)
                .placeholder(t!("wishlist-search-placeholder"))
                .with_text(text)
                .named("wishlist-search")
        });
        let subscription = cx.subscribe(&search, |this, _, event: &InputEvent, cx| {
            if *event == InputEvent::Changed {
                this.regroup(cx);
                cx.notify();
            }
        });
        (search, subscription)
    }

    /// The text that the screen keeps in its state, in the active language:
    /// the placeholder of the search and the families of the wish that the
    /// user changes.
    fn relabel(&mut self, cx: &mut Context<Self>) {
        let text = self.search.read(cx).text().to_owned();
        let (search, subscription) = Self::search_field(&text, cx);
        self.search = search;
        self.search_subscription = subscription;
        if let Some(editing) = &self.editing {
            editing
                .family
                .update(cx, |select, cx| select.set_options(family_options(), cx));
        }
        cx.notify();
    }

    /// Makes the lists again if the rows or the prices changed. The lists
    /// hold positions, thus they are good for one revision only.
    fn sync(&mut self, cx: &mut Context<Self>) {
        let revision = self.data.read(cx).revision;
        if self.seen_revision == Some(revision) {
            return;
        }
        self.seen_revision = Some(revision);
        {
            let data = self.data.read(cx);
            self.list = wishes(&data.rows, &data.prices);
        }
        self.regroup(cx);
        // A record that is no longer a wish has nothing to show here.
        if let Some((game_id, _)) = &self.opened
            && self.data.read(cx).row(*game_id).is_none()
        {
            self.close_record(cx);
        }
    }

    /// The groups again, for the search as it is now.
    fn regroup(&mut self, cx: &App) {
        let search = self.search.read(cx).text().to_owned();
        let data = self.data.read(cx);
        self.groups = sale_groups(&data.rows, &data.prices, &search, seconds_now());
        self.visible = self
            .groups
            .iter()
            .flat_map(|group| group.wishes.iter().copied())
            .collect();
        self.relayout();
    }

    /// The lines of the list, from the groups and the folds.
    fn relayout(&mut self) {
        let mut items = Vec::new();
        let mut at = 0;
        for group in &self.groups {
            let folded = starts_folded(group.group) && !self.unfolded.contains(&group.group);
            items.push(Item::Group {
                group: group.group,
                count: group.wishes.len(),
                folded,
            });
            for _ in &group.wishes {
                if !folded {
                    items.push(Item::Wish(at));
                }
                at += 1;
            }
        }
        self.items = items;
        self.rows_state
            .splice(0..self.rows_state.item_count(), self.items.len());
    }

    /// "Show" and "Hide" of a group that starts folded.
    pub(crate) fn toggle_group(&mut self, group: SaleGroup, cx: &mut Context<Self>) {
        if let Some(at) = self.unfolded.iter().position(|g| *g == group) {
            self.unfolded.remove(at);
        } else {
            self.unfolded.push(group);
        }
        self.relayout();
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

    /// The form of a wish by hand, with a title already in it: "Add a wish by
    /// hand" of the home.
    pub fn open_form_with(&mut self, title: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.open_form(window, cx);
        if let Some(form) = &self.form {
            form.update(cx, |form, cx| form.set_query(title, cx));
        }
    }

    fn close_form(&mut self, cx: &mut Context<Self>) {
        self.form = None;
        self.form_subscription = None;
        cx.notify();
    }

    /// Opens the record of a wish as a sheet.
    pub(crate) fn open_record(
        &mut self,
        game_id: GameId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let data = self.data.clone();
        let detail = cx.new(|cx| GameDetail::new(game_id, Presentation::Sheet, data, window, cx));
        self._opened_subscription = Some(cx.subscribe(&detail, |this, _, event, cx| match event {
            DetailEvent::Closed => this.close_record(cx),
        }));
        self.opened = Some((game_id, detail));
        window.focus(&self.focus);
        cx.notify();
    }

    fn close_record(&mut self, cx: &mut Context<Self>) {
        self.opened = None;
        self._opened_subscription = None;
        cx.notify();
    }

    fn open_itad(&mut self, slug: &str, cx: &mut Context<Self>) {
        let url = format!("{ITAD_GAME_URL}{slug}/info/");
        if !links::open(&url, cx) {
            self.error = Some(t!("wishlist-link-refused", url = url));
            cx.notify();
        }
    }

    fn start_edit(&mut self, wish: &ManualWish, window: &mut Window, cx: &mut Context<Self>) {
        let family = cx
            .new(|_| Select::new(family_options(), wish.family.as_str()).named("wish-edit-family"));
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

    // ---- The pieces --------------------------------------------------------

    /// The bar is always shown, also with an empty list. It is where the only
    /// door to the ITAD key lives, and to hide it until there were wished-for
    /// games left a user who had not yet synchronised with no way to configure
    /// it.
    fn render_bar(&self, cx: &Context<Self>) -> Div {
        let data = self.data.read(cx);
        let busy = data.busy.is_some();
        let luna = luna_settings(data).map(|settings| settings.refreshed_at);
        let family = data
            .steam_family
            .as_ref()
            .and_then(|view| view.settings.as_ref())
            .map(|settings| settings.refreshed_at);
        let line = header_line(self.list.len(), &data.prices, luna, family, seconds_now());

        let summary = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(256.))
            .gap(E_1)
            .child(hint(line, cx).debug_selector(|| "wishlist-summary".to_owned()))
            // Why the automatic read of Luna failed. It is a hint and not an
            // error: the marks of the last catalogue stay.
            .children(data.luna_notice.clone().map(|notice| hint(notice, cx)));

        let mut actions = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_end()
            .gap(E_3)
            .child(div().w(px(240.)).child(self.search.clone()))
            .child(
                Button::new(
                    "wishlist-add",
                    if self.form.is_some() {
                        t!("wishlist-close-form")
                    } else {
                        t!("wishlist-add-wanted-game")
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
            let has_targets = self
                .list
                .iter()
                .any(|wish| crate::view::prices::has_pc_price(wish.game(&data.rows)));
            if has_targets {
                actions = actions.child(
                    Button::new(
                        "wishlist-refresh",
                        if busy {
                            t!("wishlist-reading-prices")
                        } else {
                            t!("wishlist-update-prices")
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
            // prices. The interface says that, and not as an error.
            actions = actions.child(
                div()
                    .flex()
                    .items_center()
                    .gap(E_1)
                    .child(hint(t!("wishlist-no-itad-key"), cx))
                    .child(
                        div()
                            .text_size(T_S)
                            .debug_selector(|| "wishlist-setup-itad".to_owned())
                            .child(
                                Button::new("wishlist-setup-itad", t!("wishlist-configure-itad"))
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

    fn render_item(&self, index: usize, cx: &Context<Self>) -> AnyElement {
        match self.items.get(index) {
            Some(Item::Group {
                group,
                count,
                folded,
            }) => self.render_group(*group, *count, *folded, cx),
            Some(Item::Wish(at)) => self.render_row(*at, cx),
            None => div().into_any_element(),
        }
    }

    fn render_group(
        &self,
        group: SaleGroup,
        count: usize,
        folded: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let colours = &theme(cx).colours;
        let (title, reason) = group_title(group);
        let mut header = div()
            .id(SharedString::from(format!("sale-group-{group:?}")))
            .debug_selector(move || format!("sale-group-{group:?}"))
            .flex()
            .items_end()
            .justify_between()
            .gap(E_4)
            .w_full()
            .max_w(px(LIST_MAX))
            .pt(E_5)
            .pb(E_2)
            .border_b_1()
            .border_color(colours.border_strong)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(T_L)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(colours.text)
                            .child(format!("{title} · {count}")),
                    )
                    .child(hint(reason, cx)),
            );
        if starts_folded(group) {
            header = header.child(
                Button::new(
                    SharedString::from(format!("sale-fold-{group:?}")),
                    if folded {
                        t!("wishlist-group-show")
                    } else {
                        t!("wishlist-group-hide")
                    },
                )
                .link()
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_group(group, cx))),
            );
        }
        header.into_any_element()
    }

    fn render_row(&self, at: usize, cx: &Context<Self>) -> AnyElement {
        let theme = theme(cx);
        let colours = &theme.colours;
        let data = self.data.read(cx);
        let now = seconds_now();
        let frame = div()
            .id(("wish-row", at))
            .debug_selector(move || format!("wish-row-{at}"))
            .flex()
            .w_full()
            .max_w(px(LIST_MAX));
        let Some((game, price)) = self.visible.get(at).and_then(|wish| {
            let game = data.rows.get(wish.game)?;
            Some((game, wish.price.and_then(|at| data.prices.get(at))))
        }) else {
            return frame.into_any_element();
        };
        let game_id = game.game_id;

        let hover = colours.surface_accent;
        let mut title_line = div().flex().flex_wrap().items_center().gap(E_2).child(
            div()
                .id(("wish-title", at))
                .debug_selector(move || format!("wish-title-{at}"))
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::SEMIBOLD)
                .cursor_pointer()
                .hover(move |style| style.bg(hover))
                .child(game.title.clone())
                .on_click(
                    cx.listener(move |this, _, window, cx| this.open_record(game_id, window, cx)),
                ),
        );
        title_line = title_line
            .children(luna_mark(("wish-luna", at), game, &self.data, cx))
            .children(family_mark(("wish-family", at), game, &self.data, cx));

        let mut game_cell = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .p(E_3)
            .child(title_line)
            .child(detail(stores_line(game), cx));
        if !game.manual_wishes.is_empty() {
            game_cell = game_cell.child(self.render_devices(game, cx));
        }

        let mut price_cell = div()
            .flex()
            .flex_col()
            .flex_none()
            .items_end()
            .w(px(PRICE_WIDTH))
            .p(E_3);
        match price {
            None => price_cell = price_cell.child(detail(t!("wishlist-price-none"), cx)),
            Some(price) => {
                let mut amount = div().flex().items_center().gap(E_2).child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(money(price.amount, &price.currency)),
                );
                if price.cut > 0 {
                    amount = amount.child(detail(
                        t!(
                            "wishlist-price-cut",
                            cut = price.cut,
                            regular = money(price.regular, &price.currency)
                        ),
                        cx,
                    ));
                }
                let shop = if price.shops > 1 {
                    t!(
                        "wishlist-price-shops",
                        shop = &price.shop,
                        shops = price.shops
                    )
                } else {
                    t!("wishlist-price-shop", shop = &price.shop)
                };
                price_cell = price_cell.child(amount).child(detail(shop, cx));
                if let Some(low) = price.low_all_time {
                    price_cell = price_cell.child(detail(
                        t!(
                            "wishlist-price-lowest-ever",
                            low = money(low, &price.currency)
                        ),
                        cx,
                    ));
                }
                let word =
                    match price_verdict(price.amount, price.low_all_time, price.captured_at, now) {
                        PriceVerdict::Lowest => {
                            Some((t!("wishlist-verdict-lowest"), colours.price_low))
                        }
                        PriceVerdict::Wait { was } => Some((
                            t!("wishlist-verdict-wait", was = money(was, &price.currency)),
                            colours.text_muted,
                        )),
                        PriceVerdict::OnlyPrice => None,
                        PriceVerdict::Old { .. } => Some((
                            t!(
                                "wishlist-verdict-old",
                                age = age_label(Some(price.captured_at), now)
                            ),
                            colours.text_muted,
                        )),
                    };
                if let Some((word, colour)) = word {
                    price_cell = price_cell.child(
                        div()
                            .text_size(T_XS)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(colour)
                            .child(word),
                    );
                }
                if let Some(slug) = price.itad_slug.clone() {
                    price_cell = price_cell.child(
                        Button::new(("wish-itad", at), t!("wishlist-see-prices"))
                            .link()
                            .on_click(cx.listener(move |this, _, _, cx| this.open_itad(&slug, cx))),
                    );
                }
            }
        }

        frame
            .child(
                div()
                    .flex()
                    .w_full()
                    .border_b_1()
                    .border_color(colours.border)
                    .bg(colours.surface_raised)
                    .text_size(T_M)
                    .line_height(px(20.))
                    .text_color(colours.text)
                    .child(game_cell)
                    .child(price_cell),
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
                        Button::new(id("save"), t!("wishlist-device-save"))
                            .disabled(self.saving || incomplete)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.save_edit(wish_id, cx);
                            })),
                    )
                    .child(
                        Button::new(id("cancel"), t!("wishlist-device-cancel"))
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
                        Button::new(id("edit"), t!("wishlist-device-edit"))
                            .link()
                            .disabled(self.saving)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.start_edit(&wish, window, cx);
                            })),
                    )
                    .child(
                        Button::new(id("remove"), t!("wishlist-device-remove"))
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
        empty_state(t!("wishlist-no-match-title"), cx)
            .debug_selector(|| "wishlist-no-match".to_owned())
            .child(hint(t!("wishlist-no-match-text"), cx))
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

/// The small text under a value of a row.
fn detail(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_size(T_XS)
        .line_height(px(16.))
        .text_color(theme(cx).colours.text_muted)
        .child(text.into())
}

/// The card that says why there is no list, and what to do next.
fn empty_state(title: impl Into<SharedString>, cx: &App) -> Div {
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
                .child(title.into()),
        )
}

#[cfg(test)]
impl WishlistScreen {
    pub(crate) fn record_open(&self) -> bool {
        self.opened.is_some()
    }

    pub(crate) fn form_open(&self) -> bool {
        self.form.is_some()
    }
}

impl Render for WishlistScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The data can change between the notice and the draw. The lists hold
        // positions, thus they are checked again here.
        self.sync(cx);

        let mut root = div()
            .id("wishlist")
            .key_context("Wishlist")
            .track_focus(&self.focus)
            // Escape closes what is open: the record, then the row. With
            // nothing open the key goes on to the window.
            .on_action(cx.listener(|this, _: &Escape, _, cx| {
                if this.opened.is_some() {
                    this.close_record(cx);
                } else if this.editing.is_some() {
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
        } else if self.visible.is_empty() {
            root = root.child(self.render_no_match(cx));
        } else {
            // The one region that scrolls: the groups and their wishes. The
            // rows have different heights, thus it is a list and not a
            // uniform list.
            root = root.child(
                div()
                    .debug_selector(|| "wishlist-rows".to_owned())
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(
                        list(
                            self.rows_state.clone(),
                            cx.processor(|this, index: usize, _, cx| this.render_item(index, cx)),
                        )
                        .flex_1()
                        .min_h_0()
                        .w_full(),
                    ),
            );
        }

        // The form goes on top of the list and does not push it: the list is
        // the one region that scrolls.
        if let Some(form) = self.form.clone() {
            let this = cx.entity().downgrade();
            root = root.child(modal("manual-wish-modal", form, cx, move |_, cx| {
                let _ = this.update(cx, |this, cx| this.close_form(cx));
            }));
        }
        root.children(self.opened.as_ref().map(|(_, detail)| detail.clone()))
    }
}

#[cfg(test)]
mod tests;
