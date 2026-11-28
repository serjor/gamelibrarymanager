//! The root of the interface: the shell, the strip of activity, Utilities, and
//! which screen the workspace shows.
//!
//! At the left, the rail with the four places of the product. At the right,
//! the workspace: its header and one screen, and the screen owns the region
//! that scrolls (`docs/ui/one-region-that-scrolls.md`).

use std::path::PathBuf;

use domain::StoreId;
use gpui::{
    AnyElement, App, Context, Entity, FocusHandle, Focusable, FontWeight, PromptLevel,
    SharedString, Subscription, Window, WindowAppearance, actions, div, prelude::*, px, relative,
};

use crate::commands::export::ExportFormat;
use crate::commands::luna::LunaView;
use crate::commands::{AccountView, skins};
use crate::i18n::{self, LanguagePreference};
use crate::login::SteamFamilyView;
use crate::skin::{
    Preferences, SkinKey, SkinNotice, ThemePreference, UserSkinSet, load_user_skins,
    missing_skin_notice, skin_choices,
};
use crate::ui::backend::Backend;
use crate::ui::data::{Data, Operation, seconds_now, store_name};
use crate::ui::kit::{
    self, Button, Select, SelectEvent, SelectOption, card, heading, hint, kicker, modal,
};
use crate::ui::language::{self, ActiveLanguage};
use crate::ui::screens::ask::{AskEvent, AskScreen};
use crate::ui::screens::library::LibraryScreen;
use crate::ui::screens::review::ReviewScreen;
use crate::ui::screens::setup::{SetupEvent, SetupScreen, SetupTarget, UnlockEvent, UnlockScreen};
use crate::ui::screens::wishlist::{WishlistEvent, WishlistScreen};
use crate::ui::theme::{E_1, E_2, E_3, E_4, E_5, E_6, E_7, T_BASE, T_M, T_S, T_XS, Theme, theme};
use crate::view::activity::{Activity, ActivityInput, ActivityState, activity, working};
use crate::view::family::family_label;
use crate::view::filters::have_summary;
use crate::view::format::date_time;
use crate::view::freshness::CHECK_EVERY;
use crate::view::luna::luna_catalogue_label;

actions!(shell, [Escape, FocusNext, FocusPrevious, FocusQuestion]);

/// The stores that the application can read, with what connects each.
const STORES: [(StoreId, SetupTarget); 3] = [
    (StoreId::Steam, SetupTarget::Steam),
    (StoreId::Gog, SetupTarget::Gog),
    (StoreId::Epic, SetupTarget::Epic),
];

/// The places of the product.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Ask,
    OnSale,
    Have,
    Review,
}

impl Tab {
    const ALL: [Tab; 4] = [Tab::Ask, Tab::OnSale, Tab::Have, Tab::Review];

    /// The text of the tab, in the active language.
    pub fn label(self) -> String {
        match self {
            Tab::Ask => t!("shell-tab-ask"),
            Tab::OnSale => t!("shell-tab-on-sale"),
            Tab::Have => t!("shell-tab-have"),
            Tab::Review => t!("shell-tab-review"),
        }
    }

    /// The name of the element of the tab, the same in each language: the
    /// tests find the tab by it.
    const fn element_name(self) -> &'static str {
        match self {
            Tab::Ask => "Do I have it?",
            Tab::OnSale => "On sale",
            Tab::Have => "What I have",
            Tab::Review => "Review",
        }
    }
}

pub struct AppView {
    data: Entity<Data>,
    /// It starts at "Do I have it?", with the focus in the field. The moment
    /// that costs money is the moment before a purchase, and the question is
    /// that moment (plan 0012, which reopens "the window opens at the
    /// library" of plan 0002 for this purpose only). The reason of 0002 not
    /// to open at the screen that proposed a game stays true and is respected:
    /// the home recommends no game, it answers a question that the user asks.
    tab: Tab,
    /// The field of the question got the focus the first time that the
    /// workspace was drawn.
    question_focused: bool,
    /// The first ask of the automatic start happened, after the first read.
    started_once: bool,
    /// A setup screen opened on top of the library. None of them blocks the
    /// application: you go to them when you want.
    setup: Option<Entity<SetupScreen>>,
    /// The first screen of an empty application: Steam, the one store with an
    /// official method.
    first_setup: Entity<SetupScreen>,
    unlock: Entity<UnlockScreen>,
    /// The user chose to start with a wishlist written by hand, and no store.
    local_start: bool,
    utilities_open: bool,
    ask: Entity<AskScreen>,
    library: Entity<LibraryScreen>,
    wishlist: Entity<WishlistScreen>,
    review: Entity<ReviewScreen>,
    preferences: Preferences,
    user_skins: UserSkinSet,
    skins_folder: Option<PathBuf>,
    skin_notice: Option<String>,
    theme_select: Entity<Select>,
    skin_select: Entity<Select>,
    language_select: Entity<Select>,
    luna_country: Entity<Select>,
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl AppView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let data = cx.new(|_| Data::default());
        data.update(cx, |data, cx| data.load(cx));

        let data_dir = Backend::state(cx).data_dir().to_path_buf();
        let preferences = Preferences::load(&data_dir);
        // Before the screens: a screen writes some of its text when it is
        // made.
        language::apply(&preferences.language, cx);

        let ask = cx.new(|cx| AskScreen::new(data.clone(), window, cx));
        let library = cx.new(|cx| LibraryScreen::new(data.clone(), window, cx));
        let wishlist = cx.new(|cx| WishlistScreen::new(data.clone(), window, cx));
        let review = cx.new(|cx| ReviewScreen::new(data.clone(), window, cx));
        let first_setup = cx.new(|cx| SetupScreen::new(SetupTarget::Steam, false, window, cx));
        let unlock = cx.new(|cx| UnlockScreen::new(window, cx));

        let theme_select =
            cx.new(|_| Select::new(theme_options(), theme_key(preferences.theme)).named("theme"));
        let language_select = cx.new(|_| {
            Select::new(language_options(), preferences.language.key().to_owned()).named("language")
        });
        let skin_select =
            cx.new(|_| Select::new(Vec::new(), preferences.skin.clone()).named("skin"));
        let luna_country = cx.new(|_| Select::new(Vec::new(), "").named("luna-country"));

        let subscriptions = vec![
            cx.observe(&data, |this, _, cx| {
                this.data_changed(cx);
                cx.notify();
            }),
            cx.subscribe_in(&first_setup, window, |this, _, event, _, cx| {
                if *event == SetupEvent::Connected {
                    this.data.update(cx, |data, cx| data.load(cx));
                }
            }),
            cx.subscribe(&unlock, |this, _, _: &UnlockEvent, cx| {
                this.data.update(cx, |data, cx| data.load(cx));
            }),
            cx.subscribe_in(
                &ask,
                window,
                |this, _, event: &AskEvent, window, cx| match event {
                    AskEvent::Review(entry) => {
                        this.set_tab(Tab::Review, cx);
                        this.review
                            .update(cx, |review, cx| review.focus_entry(entry, cx));
                    }
                    AskEvent::OnSale => this.set_tab(Tab::OnSale, cx),
                    AskEvent::AddWish(title) => {
                        this.set_tab(Tab::OnSale, cx);
                        this.wishlist.update(cx, |wishlist, cx| {
                            wishlist.open_form_with(title, window, cx)
                        });
                    }
                },
            ),
            cx.subscribe_in(
                &wishlist,
                window,
                |this, _, event, window, cx| match event {
                    WishlistEvent::SetupItad => this.open_setup(SetupTarget::Itad, window, cx),
                },
            ),
            cx.subscribe_in(&theme_select, window, |this, _, event, window, cx| {
                let SelectEvent::Changed(value) = event;
                if let Some(preference) = theme_from_key(value) {
                    this.preferences.theme = preference;
                    this.save_preferences(cx);
                    this.apply_theme(window, cx);
                }
            }),
            cx.subscribe_in(&skin_select, window, |this, _, event, window, cx| {
                let SelectEvent::Changed(value) = event;
                if let Some(key) = SkinKey::parse(value) {
                    this.preferences.set_skin(&key);
                    this.save_preferences(cx);
                    this.skin_notice = missing_skin_notice(&key, &this.user_skins);
                    this.apply_theme(window, cx);
                }
            }),
            cx.subscribe(&language_select, |this, _, event, cx| {
                let SelectEvent::Changed(value) = event;
                this.preferences.language = LanguagePreference::parse(value);
                this.save_preferences(cx);
                language::apply(&this.preferences.language, cx);
            }),
            // The text that the selectors keep, in the new language.
            cx.observe_global::<ActiveLanguage>(|this, cx| this.relabel(cx)),
            cx.subscribe(&luna_country, |_, _, _: &SelectEvent, cx| cx.notify()),
            cx.observe_window_appearance(window, |this, window, cx| {
                this.apply_theme(window, cx);
            }),
        ];

        let mut this = Self {
            data,
            tab: Tab::Ask,
            question_focused: false,
            started_once: false,
            setup: None,
            first_setup,
            unlock,
            local_start: false,
            utilities_open: false,
            ask,
            library,
            wishlist,
            review,
            preferences,
            user_skins: UserSkinSet::default(),
            skins_folder: None,
            skin_notice: None,
            theme_select,
            skin_select,
            language_select,
            luna_country,
            focus: cx.focus_handle(),
            _subscriptions: subscriptions,
        };
        this.reload_skins(window, cx);
        // Each hour while the window is open, the same question. The timer
        // waits on the executor of GPUI; the use cases still go through
        // `backend::run`.
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(CHECK_EVERY).await;
                if this.update(cx, |this, cx| this.check_stale(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
        this
    }

    /// What the root keeps in step with the data: the countries of Luna, and
    /// the read of a Luna catalogue that got old.
    fn data_changed(&mut self, cx: &mut Context<Self>) {
        let luna = self.data.read(cx).luna.clone();
        if let Some(luna) = luna {
            self.luna_country.update(cx, |select, cx| {
                select.set_options(
                    luna.countries
                        .iter()
                        .map(|code| SelectOption::new(*code, *code))
                        .collect(),
                    cx,
                );
                if select.value().is_empty() {
                    let first = luna
                        .settings
                        .as_ref()
                        .map(|settings| settings.country.clone())
                        .or_else(|| luna.countries.first().map(|code| (*code).to_owned()))
                        .unwrap_or_default();
                    select.set_value(first, cx);
                }
            });
        }
        let busy = self.data.read(cx).busy.is_some();
        for select in [&self.theme_select, &self.skin_select, &self.language_select] {
            select.update(cx, |select, cx| select.set_disabled(false, cx));
        }
        self.luna_country
            .update(cx, |select, cx| select.set_disabled(busy, cx));
        // After the first read, the data that is old updates itself.
        let read = self
            .data
            .read(cx)
            .info
            .as_ref()
            .is_some_and(|info| info.unlocked);
        if read && !self.started_once {
            self.started_once = true;
            self.check_stale(cx);
        }
    }

    /// Asks whether something is old, and starts it: at the first read and
    /// then each hour while the window is open.
    fn check_stale(&mut self, cx: &mut Context<Self>) {
        let auto_sync = self.preferences.auto_sync;
        self.data.update(cx, |data, cx| {
            data.start_if_stale(seconds_now(), auto_sync, cx)
        });
    }

    /// The switch of Utilities: "Synchronise and update the prices when they
    /// are old". It is kept in `preferences.json`, as the theme.
    fn set_auto_sync(&mut self, on: bool, cx: &mut Context<Self>) {
        self.preferences.auto_sync = on;
        self.save_preferences(cx);
        if on {
            self.check_stale(cx);
        }
        cx.notify();
    }

    fn set_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        // The copies put for later in Review come back at the next visit.
        if tab == Tab::Review && self.tab != Tab::Review {
            self.review.update(cx, |review, cx| review.reopened(cx));
        }
        self.tab = tab;
        cx.notify();
    }

    /// Ctrl L: the question, from any screen, with the focus in its field.
    pub fn focus_question(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.utilities_open = false;
        self.set_tab(Tab::Ask, cx);
        let field = self.ask.read(cx).field.read(cx).focus_handle(cx);
        window.focus(&field);
    }

    fn open_setup(&mut self, target: SetupTarget, window: &mut Window, cx: &mut Context<Self>) {
        let screen = cx.new(|cx| SetupScreen::new(target, true, window, cx));
        cx.subscribe_in(&screen, window, |this, _, event, _, cx| {
            this.setup = None;
            if *event == SetupEvent::Connected {
                this.data.update(cx, |data, cx| data.load(cx));
            }
            cx.notify();
        })
        .detach();
        self.setup = Some(screen);
        self.utilities_open = false;
        cx.notify();
    }

    // ---- The theme and the skins ------------------------------------------

    fn save_preferences(&mut self, cx: &mut Context<Self>) {
        let data_dir = Backend::state(cx).data_dir().to_path_buf();
        if let Err(error) = self.preferences.save(&data_dir) {
            self.skin_notice = Some(t!(
                "utilities-preferences-not-saved",
                error = error.to_string()
            ));
        }
    }

    /// Gives the tokens their values: the mode from the preference and from
    /// the system, and the skin on top.
    fn apply_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dark = matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );
        let next = self.preferences.theme(&self.user_skins, dark);
        if cx.try_global::<Theme>() != Some(&next) {
            cx.set_global(next);
            cx.refresh_windows();
        }
    }

    /// Reads the skins folder again. A file that is refused does not stop the
    /// others, and the list under the selector says which file and why.
    fn reload_skins(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let data_dir = Backend::state(cx).data_dir().to_path_buf();
        match skins::list_user_skins(&data_dir) {
            Ok(files) => {
                self.skins_folder = Some(PathBuf::from(&files.dir));
                self.user_skins = load_user_skins(&files);
                self.skin_notice =
                    missing_skin_notice(&self.preferences.skin_key(), &self.user_skins);
            }
            Err(error) => {
                self.skins_folder = None;
                self.user_skins = UserSkinSet::default();
                self.skin_notice = Some(error.to_string());
            }
        }

        self.set_skin_options(cx);
        self.apply_theme(window, cx);
        cx.notify();
    }

    /// The text of the selectors of Utilities, in the active language.
    fn relabel(&mut self, cx: &mut Context<Self>) {
        self.theme_select
            .update(cx, |select, cx| select.set_options(theme_options(), cx));
        self.language_select
            .update(cx, |select, cx| select.set_options(language_options(), cx));
        self.set_skin_options(cx);
        cx.notify();
    }

    fn set_skin_options(&mut self, cx: &mut Context<Self>) {
        let choices = skin_choices(&self.user_skins);
        let mut options: Vec<SelectOption> = Vec::new();
        let grouped = !choices.user.is_empty();
        for (index, choice) in choices.included.iter().enumerate() {
            let option = SelectOption::new(choice.key.to_string(), choice.name.clone());
            options.push(if grouped && index == 0 {
                option.starts_group(t!("utilities-skin-group-included"))
            } else {
                option
            });
        }
        for (index, choice) in choices.user.iter().enumerate() {
            let option = SelectOption::new(choice.key.to_string(), choice.name.clone());
            options.push(if index == 0 {
                option.starts_group(t!("utilities-skin-group-folder"))
            } else {
                option
            });
        }
        let selected = self.preferences.skin.clone();
        self.skin_select.update(cx, |select, cx| {
            select.set_options(options, cx);
            select.set_value(selected, cx);
        });
    }

    fn open_skins_folder(&mut self, cx: &mut Context<Self>) {
        // The folder that this program made, and nothing that a file names.
        if let Some(folder) = &self.skins_folder {
            cx.open_with_system(folder);
        }
    }

    // ---- The actions that ask before they act -----------------------------

    /// Asks one question, and runs `confirmed` on the data if the answer is
    /// the first button.
    fn confirm(
        &mut self,
        message: &str,
        detail: &str,
        action: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
        confirmed: impl FnOnce(&mut Data, &mut Context<Data>) + 'static,
    ) {
        let cancel = t!("shell-cancel");
        let answer = window.prompt(
            PromptLevel::Warning,
            message,
            Some(detail),
            &[action, cancel.as_str()],
            cx,
        );
        let data = self.data.clone();
        cx.spawn(async move |_, cx| {
            if answer.await == Ok(0) {
                let _ = data.update(cx, confirmed);
            }
        })
        .detach();
    }

    fn disconnect(&mut self, account: &AccountView, window: &mut Window, cx: &mut Context<Self>) {
        let Some(store) = STORES
            .into_iter()
            .map(|(store, _)| store)
            .find(|store| store.as_str() == account.store)
        else {
            return;
        };
        let name = store_name(account.store);
        let account_ref = account.account_ref.clone();
        self.confirm(
            &t!("shell-confirm-disconnect", store = &name),
            &t!("shell-confirm-disconnect-detail"),
            &t!("shell-confirm-disconnect-action"),
            window,
            cx,
            move |data, cx| data.disconnect(store, account_ref, cx),
        );
    }

    fn disable_luna(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.confirm(
            &t!("shell-confirm-luna-off"),
            &t!("shell-confirm-luna-off-detail"),
            &t!("shell-confirm-switch-off"),
            window,
            cx,
            |data, cx| data.disable_luna(cx),
        );
    }

    fn disable_family(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.confirm(
            &t!("shell-confirm-family-off"),
            &t!("shell-confirm-family-off-detail"),
            &t!("shell-confirm-switch-off"),
            window,
            cx,
            |data, cx| data.disable_steam_family(cx),
        );
    }

    /// Asks where to write the copy, and writes it. The application receives
    /// a path from the dialog and does not choose a directory by itself.
    fn export(&mut self, format: ExportFormat, cx: &mut Context<Self>) {
        let (extension, name) = match format {
            ExportFormat::Json => ("json", "game-library.json"),
            ExportFormat::Csv => ("csv", "game-library.csv"),
        };
        let directory = dirs::document_dir()
            .or_else(dirs::home_dir)
            .unwrap_or_else(|| PathBuf::from("."));
        let chosen = cx.prompt_for_new_path(&directory, Some(name));
        let data = self.data.clone();
        cx.spawn(async move |_, cx| {
            let path = match chosen.await {
                Ok(Ok(Some(path))) => path,
                Ok(Ok(None)) | Err(_) => return,
                Ok(Err(error)) => {
                    let _ = data.update(cx, |data, cx| {
                        data.set_error(
                            t!("shell-export-dialog-failed", error = error.to_string()),
                            cx,
                        )
                    });
                    return;
                }
            };
            // A name with no extension gets the extension of the format.
            let path = if path.extension().is_none() {
                path.with_extension(extension)
            } else {
                path
            };
            let _ = data.update(cx, |data, cx| data.export(path, format, cx));
        })
        .detach();
    }

    // ---- What the window shows --------------------------------------------

    /// A page that stands alone in the window: the unlock, a setup, the first
    /// screen.
    fn setup_page(&self, content: impl IntoElement, cx: &App) -> AnyElement {
        div()
            .id("setup-page")
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .overflow_y_scroll()
            .p(E_7)
            .gap(E_5)
            .bg(theme(cx).colours.background)
            .child(content)
            .into_any_element()
    }

    fn render_rail(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let theme = theme(cx).clone();
        let colours = &theme.colours;
        let data = self.data.read(cx);
        let wished = data.wished_records();
        // The same rule as the screen, so that the tab says what the screen
        // shows: the owned records and the records that left every store.
        let have = have_summary(&data.rows).shown();
        let to_review = data.queue.len();

        let mut navigation = div().flex().flex_col().gap(E_1);
        for tab in Tab::ALL {
            let count = match tab {
                Tab::OnSale => wished,
                Tab::Have => have,
                Tab::Review => to_review,
                _ => 0,
            };
            let active = self.tab == tab;
            let hover = colours.surface_accent;
            navigation = navigation.child(
                div()
                    .id(SharedString::from(format!("nav-{}", tab.element_name())))
                    .debug_selector(move || format!("nav-{}", tab.element_name()))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(E_3)
                    .px(E_4)
                    .py(E_3)
                    .rounded(theme.radius_m)
                    .text_size(T_BASE)
                    .text_color(colours.text)
                    .when(active, |item| {
                        item.bg(colours.surface_selected)
                            .font_weight(FontWeight::SEMIBOLD)
                    })
                    .when(!active, |item| item.hover(move |style| style.bg(hover)))
                    .cursor_pointer()
                    .child(tab.label())
                    .when(count > 0, |item| {
                        item.child(
                            div()
                                .px(E_2)
                                .rounded(theme.radius_s)
                                .bg(colours.archive_surface)
                                .text_size(T_XS)
                                .text_color(colours.archive_accent_strong)
                                .child(count.to_string()),
                        )
                    })
                    .on_click(cx.listener(move |this, _, _, cx| this.set_tab(tab, cx))),
            );
        }

        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(220.))
            .h_full()
            .p(E_4)
            .gap(E_6)
            .border_r_1()
            .border_color(colours.border)
            .bg(colours.surface)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(E_3)
                    .child(brand_mark(cx))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .font_family(theme.font_display.clone())
                                    .font_weight(FontWeight::BOLD)
                                    .text_size(T_BASE)
                                    .child(t!("shell-brand")),
                            )
                            .child(hint(t!("shell-brand-hint"), cx)),
                    ),
            )
            .child(navigation)
            .child(self.render_data_of(cx))
            .child(div().flex_1())
            .child(
                Button::new("open-utilities", t!("shell-open-utilities")).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.utilities_open = true;
                        cx.notify();
                    },
                )),
            )
    }

    /// The block "Data of" of the rail: the four ages of what the answers
    /// read. It is always there, also when the data is fresh, and it takes
    /// the colour of a warning when an age is old or a store failed.
    fn render_data_of(&self, cx: &App) -> impl IntoElement + use<> {
        let colours = &theme(cx).colours;
        let now = seconds_now();
        let line = self.data.read(cx).date_line(now);
        let colour = if line.old {
            colours.status_backlog
        } else {
            colours.text_muted
        };
        let row = |name: String, age: String| {
            div()
                .flex()
                .justify_between()
                .gap(E_3)
                .child(div().text_color(colours.text).child(name))
                .child(div().text_color(colour).child(age))
        };
        let mut block = div()
            .debug_selector(|| "rail-data-of".into())
            .flex()
            .flex_col()
            .gap(E_1)
            .px(E_4)
            .text_size(T_XS)
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colours.text_muted)
                    .child(t!("shell-data-of")),
            )
            .child(row(t!("shell-data-of-library"), line.library.label(now)))
            .child(row(t!("shell-data-of-prices"), line.prices.label(now)))
            .child(row(t!("shell-data-of-family"), line.family.label(now)))
            .child(row("Luna".to_owned(), line.luna.label(now)));
        for failed in &line.failed {
            block = block.child(div().text_color(colour).child(failed.clone()));
        }
        block
    }

    fn render_header(&self, cx: &App) -> impl IntoElement + use<> {
        let data = self.data.read(cx);
        let summary = data.summary.map(|summary| {
            if summary.pending_review > 0 {
                t!(
                    "shell-header-summary-review",
                    games = summary.games,
                    owned = summary.owned,
                    wishlist = summary.wishlist,
                    review = summary.pending_review
                )
            } else {
                t!(
                    "shell-header-summary",
                    games = summary.games,
                    owned = summary.owned,
                    wishlist = summary.wishlist
                )
            }
        });
        div()
            .flex()
            .flex_none()
            .items_end()
            .justify_between()
            .gap(E_5)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(kicker(t!("shell-header-kicker"), cx))
                    .child(kit::title(self.tab.label(), cx)),
            )
            .when_some(summary, |header, text| header.child(hint(text, cx)))
    }

    fn render_activity(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let shown = self.activity(cx)?;
        let theme = theme(cx).clone();
        let colours = &theme.colours;
        let (surface, edge) = match shown.state {
            ActivityState::Progress => (colours.surface_accent, colours.command_accent),
            ActivityState::Error => (colours.surface_error, colours.error),
            ActivityState::Stopped | ActivityState::Warning => {
                (colours.surface_backlog, colours.status_backlog)
            }
            ActivityState::Success => (colours.surface, colours.price_low),
        };
        let strong = |text: SharedString| div().font_weight(FontWeight::SEMIBOLD).child(text);
        let line = || div().flex().flex_wrap().items_center().gap(E_3);

        let mut strip = div()
            .id(SharedString::from(format!(
                "activity-{}",
                shown.state.as_str()
            )))
            .flex()
            .flex_col()
            .flex_none()
            .gap(E_2)
            .px(E_6)
            .py(E_3)
            .border_b_1()
            .border_l_4()
            .border_color(edge)
            .bg(surface)
            .text_size(T_M)
            .text_color(colours.text);

        if let Some(operation) = &shown.operation {
            let mut row = line()
                .child(strong(operation.label.clone().into()))
                .child(hint(t!("shell-activity-in-progress"), cx));
            row = match &operation.progress {
                Some(progress) => row
                    .child(
                        div()
                            .w(px(160.))
                            .h(px(6.))
                            .rounded(px(3.))
                            .bg(colours.surface_sunken)
                            .child(
                                div()
                                    .h_full()
                                    .w(relative(f32::from(progress.percent) / 100.))
                                    .rounded(px(3.))
                                    .bg(colours.command_accent),
                            ),
                    )
                    .child(div().child(progress.label.clone())),
                None => row.child(hint(working(), cx)),
            };
            if shown.can_cancel {
                row = row.child(
                    Button::new("activity-cancel", t!("shell-cancel"))
                        .link()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.data.update(cx, |data, cx| data.cancel(cx))
                        })),
                );
            }
            strip = strip.child(row);
        }
        if let Some(text) = &shown.started_by_itself {
            strip = strip.child(hint(text.clone(), cx));
        }
        if let Some(text) = &shown.pass_stopped {
            strip = strip.child(
                line()
                    .child(strong(t!("shell-activity-pass-stopped").into()))
                    .child(div().child(text.clone())),
            );
        }
        if let Some(report) = &shown.report {
            let mut row = line()
                .child(strong(report.heading.clone().into()))
                .child(div().child(report.summary.clone()));
            if let Some(unmatched) = &report.unmatched {
                row = row.child(div().child(unmatched.clone())).child(
                    Button::new("activity-match", t!("shell-activity-match"))
                        .link()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.data.update(cx, |data, cx| data.match_after_report(cx))
                        })),
                );
            }
            strip = strip.child(row);
        }
        if let Some(error) = &shown.error {
            strip = strip.child(
                line()
                    .text_color(colours.error)
                    .child(strong(t!("shell-activity-error").into()))
                    .child(div().child(error.clone())),
            );
        }
        for text in shown.failures.iter().chain(&shown.skipped) {
            strip = strip.child(div().child(text.clone()));
        }
        if let Some(reason) = &shown.family_skipped {
            strip = strip.child(div().child(reason.clone()));
        }
        for problem in &shown.provider_problems {
            strip = strip.child(
                line()
                    .child(strong(problem.store.clone().into()))
                    .child(div().child(problem.text.clone())),
            );
        }
        if let Some(exported) = &shown.exported {
            strip = strip.child(
                line()
                    .child(strong(t!("shell-activity-export-complete").into()))
                    .child(div().child(exported.clone())),
            );
        }
        if shown.can_dismiss {
            strip = strip.child(
                div().flex().child(
                    Button::new("activity-dismiss", t!("shell-activity-dismiss"))
                        .link()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.data.update(cx, |data, cx| data.dismiss(cx))
                        })),
                ),
            );
        }
        Some(strip)
    }

    /// What the strip shows at this moment, or `None` for no strip.
    pub fn activity(&self, cx: &App) -> Option<Activity> {
        let data = self.data.read(cx);
        let problems = data.provider_problems();
        let unmatched = match (&data.report, data.matched_after_sync) {
            (Some(report), false) => report.unmatched,
            _ => 0,
        };
        activity(
            &ActivityInput {
                operation: data.busy.map(Operation::key),
                progress: data.progress.as_ref(),
                error: data.error.as_deref(),
                report: data.report.as_ref(),
                stopped_pass: data.stopped_pass.as_deref(),
                provider_problems: &problems,
                exported_path: data.exported_path.as_deref(),
                unmatched,
                started_by_itself: data.started_by_itself.as_deref(),
            },
            &|store| store_name(store),
        )
    }

    fn render_workspace(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let colours = theme(cx).colours.clone();
        let screen: AnyElement = match self.tab {
            Tab::Ask => self.ask.clone().into_any_element(),
            Tab::Have => self.library.clone().into_any_element(),
            Tab::OnSale => self.wishlist.clone().into_any_element(),
            Tab::Review => self.review.clone().into_any_element(),
        };
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(colours.background)
            .children(self.render_activity(cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .px(E_6)
                    .pt(E_5)
                    .gap(E_4)
                    .child(self.render_header(cx))
                    // The screen takes the height that stays, and it owns the
                    // one region that scrolls.
                    .child(div().flex().flex_col().flex_1().min_h_0().child(screen)),
            )
    }

    // ---- Utilities --------------------------------------------------------

    fn section(&self, kicker_text: String, title: String, cx: &App) -> gpui::Div {
        let colours = &theme(cx).colours;
        div()
            .flex()
            .flex_col()
            .gap(E_3)
            .pt(E_5)
            .border_t_1()
            .border_color(colours.border)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(kicker(kicker_text, cx))
                    .child(heading(title, cx)),
            )
    }

    /// A row of Utilities: what it is at the left, what you can do at the
    /// right.
    fn status_row(&self, copy: impl IntoElement, actions: impl IntoElement) -> gpui::Div {
        div()
            .flex()
            .items_start()
            .justify_between()
            .gap(E_5)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(E_1)
                    .child(copy),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .flex_wrap()
                    .items_center()
                    .justify_end()
                    .gap(E_3)
                    .child(actions),
            )
    }

    fn render_utilities(&self, cx: &mut Context<Self>) -> AnyElement {
        let data = self.data.read(cx);
        let busy = data.busy;
        let is_busy = busy.is_some();
        let accounts = data.accounts.clone();
        let connectors = data.connectors.clone();
        let has_igdb = data.has_igdb;
        let has_itad = data.has_itad;
        let summary = data.summary;
        let luna = data.luna.clone();
        let steam_family = data.steam_family.clone();
        let name = |text: &str| {
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(text.to_owned())
        };

        // Operations.
        let operations = self
            .section(
                t!("utilities-operations-kicker"),
                t!("utilities-operations"),
                cx,
            )
            .when_some(summary, |section, summary| {
                section.child(hint(t!("utilities-records", count = summary.games), cx))
            })
            .child(
                kit::row()
                    .child(
                        Button::new(
                            "sync",
                            if busy == Some(Operation::Sync) {
                                t!("utilities-sync-running")
                            } else {
                                t!("utilities-sync")
                            },
                        )
                        .primary()
                        .disabled(is_busy)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.data.update(cx, |data, cx| data.synchronise(cx))
                        })),
                    )
                    .child(
                        Button::new(
                            "match",
                            if busy == Some(Operation::Identity) {
                                t!("utilities-match-running")
                            } else {
                                t!("utilities-match")
                            },
                        )
                        .disabled(is_busy)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.data.update(cx, |data, cx| data.match_identities(cx))
                        })),
                    ),
            )
            .child(hint(t!("utilities-operations-hint"), cx))
            .child(kit::checkbox(
                "auto-sync",
                self.preferences.auto_sync,
                t!("utilities-auto-sync"),
                cx,
                cx.listener(|this, _, _, cx| {
                    let on = !this.preferences.auto_sync;
                    this.set_auto_sync(on, cx);
                }),
            ))
            .child(hint(t!("utilities-auto-sync-hint"), cx));

        // Appearance.
        let mut appearance = self
            .section(
                t!("utilities-appearance-kicker"),
                t!("utilities-appearance"),
                cx,
            )
            .child(
                kit::row()
                    .child(kit::field_label(t!("utilities-theme"), cx))
                    .child(self.theme_select.clone())
                    .child(kit::field_label(t!("utilities-skin"), cx))
                    .child(self.skin_select.clone())
                    .child(kit::field_label(t!("utilities-language"), cx))
                    .child(self.language_select.clone()),
            )
            .child(hint(t!("utilities-appearance-hint"), cx))
            .child(hint(t!("utilities-language-hint"), cx));
        if let Some(notice) = &self.skin_notice {
            appearance = appearance.child(kit::error_text(notice.clone(), cx));
        }
        appearance = appearance.child(
            kit::row()
                .child(
                    Button::new("reload-skins", t!("utilities-reload-skins"))
                        .on_click(cx.listener(|this, _, window, cx| this.reload_skins(window, cx))),
                )
                .child(
                    Button::new("open-skins", t!("utilities-open-skins"))
                        .disabled(self.skins_folder.is_none())
                        .on_click(cx.listener(|this, _, _, cx| this.open_skins_folder(cx))),
                ),
        );
        if let Some(folder) = &self.skins_folder {
            appearance = appearance.child(hint(
                t!(
                    "utilities-skins-folder-hint",
                    folder = folder.display().to_string()
                ),
                cx,
            ));
        }
        let notices = |list: &[SkinNotice], refused: bool| -> Vec<gpui::Div> {
            list.iter()
                .map(|notice| {
                    hint(
                        if refused {
                            t!(
                                "skin-refused-notice",
                                file = &notice.file,
                                message = &notice.message
                            )
                        } else {
                            t!(
                                "skin-warning-notice",
                                file = &notice.file,
                                message = &notice.message
                            )
                        },
                        cx,
                    )
                })
                .collect()
        };
        appearance = appearance
            .children(notices(&self.user_skins.refused, true))
            .children(notices(&self.user_skins.warnings, false));

        // Accounts.
        let mut account_section = self
            .section(
                t!("utilities-accounts-kicker"),
                t!("utilities-accounts"),
                cx,
            )
            .child(hint(
                t!("utilities-accounts-connected", count = accounts.len()),
                cx,
            ));
        if accounts.is_empty() {
            account_section = account_section.child(hint(t!("utilities-no-account"), cx));
        }
        for (index, account) in accounts.iter().enumerate() {
            let store = store_name(account.store);
            let synced = match account.last_sync_at {
                None => t!("utilities-not-synchronised"),
                Some(at) => t!("utilities-last-synchronised", date = date_time(at)),
            };
            let for_click = account.clone();
            account_section = account_section.child(
                self.status_row(
                    div()
                        .flex()
                        .flex_col()
                        .child(name(&store))
                        .child(
                            div().text_size(T_M).child(
                                account
                                    .display_name
                                    .clone()
                                    .unwrap_or_else(|| account.account_ref.clone()),
                            ),
                        )
                        .child(hint(synced, cx)),
                    Button::new(
                        ("disconnect", index),
                        t!("utilities-disconnect", store = &store),
                    )
                    .link()
                    .disabled(is_busy)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.disconnect(&for_click, window, cx)
                    })),
                ),
            );
        }
        let missing: Vec<_> = STORES
            .into_iter()
            .filter(|(store, _)| {
                !accounts
                    .iter()
                    .any(|account| account.store == store.as_str())
            })
            .collect();
        if !missing.is_empty() {
            let mut add = kit::row().flex_wrap();
            for (store, target) in missing {
                add = add.child(
                    Button::new(
                        SharedString::from(format!("connect-{}", store.as_str())),
                        t!("utilities-connect", store = store_name(store.as_str())),
                    )
                    .link()
                    .disabled(is_busy)
                    .on_click(
                        cx.listener(move |this, _, window, cx| this.open_setup(target, window, cx)),
                    ),
                );
            }
            account_section = account_section
                .child(kit::field_label(t!("utilities-add-store"), cx))
                .child(add);
        }

        // Providers.
        let mut providers = self
            .section(
                t!("utilities-providers-kicker"),
                t!("utilities-providers"),
                cx,
            )
            .child(
                self.status_row(
                    div()
                        .flex()
                        .flex_col()
                        .child(name(&t!("utilities-igdb")))
                        .child(hint(
                            if has_igdb {
                                t!("utilities-configured")
                            } else {
                                t!("utilities-igdb-missing")
                            },
                            cx,
                        )),
                    Button::new(
                        "setup-igdb",
                        if has_igdb {
                            t!("utilities-igdb-reconfigure")
                        } else {
                            t!("utilities-igdb-configure")
                        },
                    )
                    .link()
                    .disabled(is_busy)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_setup(SetupTarget::Igdb, window, cx)
                    })),
                ),
            )
            .child(
                self.status_row(
                    div()
                        .flex()
                        .flex_col()
                        .child(name(&t!("utilities-itad")))
                        .child(hint(
                            if has_itad {
                                t!("utilities-configured")
                            } else {
                                t!("utilities-itad-missing")
                            },
                            cx,
                        )),
                    Button::new(
                        "setup-itad",
                        if has_itad {
                            t!("utilities-itad-reconfigure")
                        } else {
                            t!("utilities-itad-configure")
                        },
                    )
                    .link()
                    .disabled(is_busy)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_setup(SetupTarget::Itad, window, cx)
                    })),
                ),
            );
        if let Some(luna) = &luna {
            providers = providers.child(self.render_luna_row(luna, busy, cx));
        }
        if let Some(family) = &steam_family {
            let has_steam = accounts
                .iter()
                .any(|account| account.store == StoreId::Steam.as_str());
            providers = providers.child(self.render_family_row(family, has_steam, busy, cx));
        }

        // Connectors.
        let mut connector_section = self.section(
            t!("utilities-connectors-kicker"),
            t!("utilities-connectors"),
            cx,
        );
        if connectors.is_empty() {
            connector_section =
                connector_section.child(hint(t!("utilities-connectors-all-normal"), cx));
        }
        for connector in &connectors {
            let store = connector.store;
            let enabled = connector.enabled;
            let store_text = store_name(store.as_str());
            let state = if enabled {
                connector
                    .last_error
                    .clone()
                    .unwrap_or_else(|| t!("utilities-connector-normal"))
            } else {
                t!("utilities-connector-off")
            };
            connector_section = connector_section.child(
                self.status_row(
                    div()
                        .flex()
                        .flex_col()
                        .child(name(&store_text))
                        .child(hint(state, cx)),
                    Button::new(
                        SharedString::from(format!("connector-{}", store.as_str())),
                        if enabled {
                            t!("utilities-connector-switch-off", store = &store_text)
                        } else {
                            t!("utilities-connector-switch-on", store = &store_text)
                        },
                    )
                    .link()
                    .disabled(is_busy)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.data.update(cx, |data, cx| {
                            data.set_connector_enabled(store, !enabled, cx)
                        })
                    })),
                ),
            );
        }

        // Export.
        let export = self
            .section(t!("utilities-export-kicker"), t!("utilities-export"), cx)
            .child(hint(t!("utilities-export-hint"), cx))
            .child(
                kit::row()
                    .child(
                        Button::new(
                            "export-json",
                            if busy == Some(Operation::ExportJson) {
                                t!("utilities-export-json-running")
                            } else {
                                t!("utilities-export-json")
                            },
                        )
                        .disabled(is_busy)
                        .on_click(
                            cx.listener(|this, _, _, cx| this.export(ExportFormat::Json, cx)),
                        ),
                    )
                    .child(
                        Button::new(
                            "export-csv",
                            if busy == Some(Operation::ExportCsv) {
                                t!("utilities-export-csv-running")
                            } else {
                                t!("utilities-export-csv")
                            },
                        )
                        .disabled(is_busy)
                        .on_click(cx.listener(|this, _, _, cx| this.export(ExportFormat::Csv, cx))),
                    ),
            );

        let panel = card(cx)
            .w(px(720.))
            .max_w_full()
            .max_h_full()
            .gap(E_4)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_start()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(kicker(t!("utilities-kicker"), cx))
                            .child(kit::title(t!("utilities-title"), cx)),
                    )
                    .child(
                        Button::new("close-utilities", t!("utilities-close"))
                            .link()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.utilities_open = false;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .id("utility-content")
                    .debug_selector(|| "utility-content".to_owned())
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .gap(E_5)
                    .pr(E_3)
                    .child(operations)
                    .child(appearance)
                    .child(account_section)
                    .child(providers)
                    .child(connector_section)
                    .child(export),
            );

        let this = cx.entity().downgrade();
        modal("utility-dialog", panel, cx, move |_, cx| {
            let _ = this.update(cx, |this, cx| {
                this.utilities_open = false;
                cx.notify();
            });
        })
    }

    /// Amazon Luna: the catalogue that Prime includes, to mark the wishes that
    /// you can already play.
    ///
    /// There is no key and no account: Luna gives this catalogue with no
    /// session. The only thing to select is the country, which decides the
    /// Luna web page that the links open. The catalogue itself is the one of
    /// your connection.
    fn render_luna_row(
        &self,
        luna: &LunaView,
        busy: Option<Operation>,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let is_busy = busy.is_some();
        let working = busy == Some(Operation::Luna);
        let country = self.luna_country.read(cx).value().to_string();
        let state = match &luna.settings {
            None => t!("utilities-luna-off-state"),
            Some(settings) => luna_catalogue_label(settings),
        };

        let mut actions = kit::row()
            .flex_wrap()
            .justify_end()
            .child(kit::field_label(t!("utilities-country"), cx))
            .child(self.luna_country.clone());
        let set_country = |this: &mut Self, cx: &mut Context<Self>| {
            let country = this.luna_country.read(cx).value().to_string();
            this.data
                .update(cx, |data, cx| data.set_luna_country(country, cx));
        };
        match &luna.settings {
            None => {
                actions = actions.child(
                    Button::new(
                        "luna-on",
                        if working {
                            t!("utilities-luna-reading")
                        } else {
                            t!("utilities-luna-on")
                        },
                    )
                    .disabled(is_busy || country.is_empty())
                    .on_click(cx.listener(move |this, _, _, cx| set_country(this, cx))),
                );
            }
            Some(settings) => {
                if country != settings.country && !country.is_empty() {
                    actions = actions.child(
                        Button::new(
                            "luna-change",
                            t!("utilities-luna-change", country = &country),
                        )
                        .disabled(is_busy)
                        .on_click(cx.listener(move |this, _, _, cx| set_country(this, cx))),
                    );
                }
                actions = actions
                    .child(
                        Button::new(
                            "luna-update",
                            if working {
                                t!("utilities-luna-reading")
                            } else {
                                t!("utilities-luna-update")
                            },
                        )
                        .disabled(is_busy)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.data.update(cx, |data, cx| data.refresh_luna(cx))
                        })),
                    )
                    .child(
                        Button::new("luna-off", t!("utilities-luna-off"))
                            .link()
                            .disabled(is_busy)
                            .on_click(
                                cx.listener(|this, _, window, cx| this.disable_luna(window, cx)),
                            ),
                    );
            }
        }

        self.status_row(
            div()
                .flex()
                .flex_col()
                .gap(E_1)
                .child(div().font_weight(FontWeight::SEMIBOLD).child("Amazon Luna"))
                .child(hint(state, cx))
                .child(hint(t!("utilities-luna-hint"), cx)),
            actions,
        )
    }

    /// Steam Family: the games that the other members of your Steam family can
    /// lend, to mark the wishes that you can already play.
    ///
    /// It is the one part of Steam that does not accept the API key: it needs
    /// a sign in to the Steam store, on the page of Steam. The row says that,
    /// and says where the session stays, because the session is more than the
    /// key: it is the store, and the key only reads. The family is read again
    /// at each synchronisation, thus there is no button to update it.
    fn render_family_row(
        &self,
        family: &SteamFamilyView,
        has_steam: bool,
        busy: Option<Operation>,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let is_busy = busy.is_some();
        let state = match &family.settings {
            Some(settings) => family_label(settings),
            None if has_steam => t!("utilities-family-off-state"),
            None => t!("utilities-family-needs-steam"),
        };
        let action = match &family.settings {
            None => Button::new(
                "family-on",
                if busy == Some(Operation::SteamFamily) {
                    t!("utilities-family-reading")
                } else {
                    t!("utilities-family-on")
                },
            )
            .disabled(is_busy || !has_steam)
            .on_click(cx.listener(|this, _, _, cx| {
                this.data
                    .update(cx, |data, cx| data.enable_steam_family(cx))
            })),
            Some(_) => Button::new("family-off", t!("utilities-family-off"))
                .link()
                .disabled(is_busy)
                .on_click(cx.listener(|this, _, window, cx| this.disable_family(window, cx))),
        };
        self.status_row(
            div()
                .flex()
                .flex_col()
                .gap(E_1)
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(t!("utilities-family")),
                )
                .child(hint(state, cx))
                .child(hint(t!("utilities-family-hint"), cx)),
            action,
        )
    }
}

fn theme_key(preference: ThemePreference) -> &'static str {
    match preference {
        ThemePreference::Light => "light",
        ThemePreference::Dark => "dark",
        ThemePreference::System => "system",
    }
}

/// Light, Dark and System, with their text in the active language.
fn theme_options() -> Vec<SelectOption> {
    [
        ThemePreference::Light,
        ThemePreference::Dark,
        ThemePreference::System,
    ]
    .into_iter()
    .map(|preference| SelectOption::new(theme_key(preference), preference.label()))
    .collect()
}

/// "System", then each language of the binary by its own name: a user who
/// cannot read the active language still finds theirs.
fn language_options() -> Vec<SelectOption> {
    std::iter::once(SelectOption::new(
        LanguagePreference::System.key().to_owned(),
        t!("utilities-language-system"),
    ))
    .chain(
        i18n::languages()
            .iter()
            .map(|catalogue| SelectOption::new(catalogue.tag(), catalogue.name())),
    )
    .collect()
}

fn theme_from_key(key: &str) -> Option<ThemePreference> {
    match key {
        "light" => Some(ThemePreference::Light),
        "dark" => Some(ThemePreference::Dark),
        "system" => Some(ThemePreference::System),
        _ => None,
    }
}

/// The mark of the product: three cards in a frame. It is made of boxes and
/// of the tokens of the icon, thus a skin colours it and no file is needed.
pub fn brand_mark(cx: &App) -> impl IntoElement + use<> {
    let theme = theme(cx);
    let colours = &theme.colours;
    let card = |colour: gpui::Rgba| div().w(px(7.)).h(px(20.)).rounded(px(2.)).bg(colour);
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap(px(2.))
        .size(px(36.))
        .rounded(theme.radius_m)
        .border_2()
        .border_color(colours.icon_frame)
        .child(card(colours.icon_card_a))
        .child(card(colours.icon_card_b))
        .child(card(colours.icon_card_c))
}

/// What the end-to-end tests read of the root: the state that a frame of the
/// tests cannot show (see `ui::e2e`).
#[cfg(test)]
impl AppView {
    pub(crate) fn data_entity(&self) -> Entity<Data> {
        self.data.clone()
    }

    pub(crate) fn tab(&self) -> Tab {
        self.tab
    }

    pub(crate) fn utilities_open(&self) -> bool {
        self.utilities_open
    }

    pub(crate) fn preferences(&self) -> &Preferences {
        &self.preferences
    }

    /// The text of the choices of the theme selector, as the window draws it.
    pub(crate) fn theme_labels(&self, cx: &App) -> Vec<SharedString> {
        self.theme_select.read(cx).labels()
    }

    /// The text of the tab, as the window draws it.
    pub(crate) fn tab_label(&self) -> String {
        self.tab.label()
    }

    /// Whether a screen shows a record now, as a sheet or as an inspector.
    pub(crate) fn record_open(&self, cx: &App) -> bool {
        self.ask.read(cx).record_open()
            || self.library.read(cx).record_open()
            || self.wishlist.read(cx).record_open()
    }

    pub(crate) fn wish_form_open(&self, cx: &App) -> bool {
        self.wishlist.read(cx).form_open()
    }
}

impl Render for AppView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme(cx).clone();
        let data = self.data.read(cx);
        let info = data.info.clone();
        let error = data.error.clone();
        let empty = data.accounts.is_empty() && data.rows.is_empty();

        let root = div()
            .id("app")
            .key_context("Shell")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Escape, _, cx| {
                if this.utilities_open {
                    this.utilities_open = false;
                    cx.notify();
                } else {
                    cx.propagate();
                }
            }))
            .on_action(
                cx.listener(|this, _: &FocusQuestion, window, cx| this.focus_question(window, cx)),
            )
            .on_action(|_: &FocusNext, window, _| window.focus_next())
            .on_action(|_: &FocusPrevious, window, _| window.focus_prev())
            .size_full()
            .flex()
            .bg(theme.colours.background)
            .text_color(theme.colours.text)
            .font_family(theme.font.clone())
            .text_size(T_BASE);

        // Until the first read ends there is nothing to show, and if it failed
        // the user must see why and have a way to try again.
        let Some(info) = info else {
            let mut page = card(cx)
                .w(px(480.))
                .child(kit::title(t!("shell-brand"), cx));
            page = match error {
                Some(error) => page.child(kit::error_text(error, cx)).child(
                    kit::row().child(Button::new("retry", t!("shell-retry")).primary().on_click(
                        cx.listener(|this, _, _, cx| {
                            this.data.update(cx, |data, cx| {
                                data.dismiss(cx);
                                data.load(cx);
                            })
                        }),
                    )),
                ),
                None => page.child(hint(t!("shell-opening-library"), cx)),
            };
            return root.child(self.setup_page(page, cx));
        };

        // With no open store you cannot keep a key, thus it is the first
        // thing to resolve.
        if !info.unlocked {
            return root.child(self.setup_page(self.unlock.clone(), cx));
        }

        if let Some(setup) = &self.setup {
            return root.child(self.setup_page(setup.clone(), cx));
        }

        // You must start at some store, and Steam is the only store with an
        // official method. But a user with no Steam cannot be in a dead end,
        // and that applies to all of the other stores: the list comes from
        // STORES so that a new store does not forget this screen.
        if empty && !self.local_start {
            let mut others = kit::row().flex_wrap().child(
                Button::new("start-local", t!("shell-start-local"))
                    .link()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.local_start = true;
                        this.set_tab(Tab::OnSale, cx);
                    })),
            );
            for (store, target) in STORES.into_iter().filter(|(s, _)| *s != StoreId::Steam) {
                others = others.child(
                    Button::new(
                        SharedString::from(format!("start-{}", store.as_str())),
                        t!("shell-start-with", store = store_name(store.as_str())),
                    )
                    .link()
                    .on_click(
                        cx.listener(move |this, _, window, cx| this.open_setup(target, window, cx)),
                    ),
                );
            }
            let alternatives = div()
                .flex()
                .flex_col()
                .items_center()
                .gap(E_3)
                .child(
                    div()
                        .text_size(T_S)
                        .text_color(theme.colours.text_muted)
                        .child(t!("shell-start-another")),
                )
                .child(others);
            return root.child(
                self.setup_page(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(E_5)
                        .child(self.first_setup.clone())
                        .child(alternatives),
                    cx,
                ),
            );
        }

        // The first time that the workspace shows, the cursor goes to the
        // field of the question.
        if !self.question_focused {
            self.question_focused = true;
            if self.tab == Tab::Ask {
                let ask = self.ask.clone();
                cx.defer_in(window, move |_, window, cx| {
                    let field = ask.read(cx).field.read(cx).focus_handle(cx);
                    window.focus(&field);
                });
            }
        }
        let rail = self.render_rail(cx);
        let workspace = self.render_workspace(cx);
        root.child(rail)
            .child(workspace)
            .when(self.utilities_open, |root| {
                root.child(self.render_utilities(cx))
            })
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;
    use crate::ui::testing::{draw, init, wait_until};

    /// The counts of the header select the plural of the language, and the
    /// element of a tab keeps its name in each language.
    #[test]
    fn the_header_counts_take_the_plural_of_the_language() {
        crate::i18n::set("es-ES");
        let text = t!(
            "shell-header-summary-review",
            games = 1,
            owned = 1412,
            wishlist = 2,
            review = 3
        );
        assert_eq!(
            text,
            "1 ficha · 1412 copias en propiedad · 2 deseadas · 3 por revisar"
        );
        assert_eq!(Tab::Ask.label(), "¿Lo tengo?");
        assert_eq!(Tab::Ask.element_name(), "Do I have it?");
        crate::i18n::set("en");
    }

    #[gpui::test]
    fn an_empty_library_starts_at_the_steam_setup_and_has_a_way_out(cx: &mut TestAppContext) {
        let _dir = init(cx);
        let window = cx.add_window(AppView::new);
        let view = window.root(cx).expect("the root view");

        wait_until(cx, |cx| {
            view.read_with(cx, |view, cx| view.data.read(cx).info.is_some())
        });
        draw(cx, window.into());
        view.read_with(cx, |view, cx| {
            let data = view.data.read(cx);
            assert!(data.accounts.is_empty() && data.rows.is_empty());
            assert!(!view.local_start);
            assert!(view.activity(cx).is_none(), "nothing ran: no strip");
        });

        // "Continue with a manual wishlist" is the way out with no store.
        view.update(cx, |view, cx| {
            view.local_start = true;
            view.set_tab(Tab::OnSale, cx);
        });
        draw(cx, window.into());
        view.read_with(cx, |view, _| assert_eq!(view.tab, Tab::OnSale));
    }

    #[gpui::test]
    fn utilities_draws_each_section_and_escape_is_not_needed_to_close_it(cx: &mut TestAppContext) {
        let _dir = init(cx);
        let window = cx.add_window(AppView::new);
        let view = window.root(cx).expect("the root view");
        wait_until(cx, |cx| {
            view.read_with(cx, |view, cx| view.data.read(cx).luna.is_some())
        });

        view.update(cx, |view, cx| {
            view.local_start = true;
            view.utilities_open = true;
            cx.notify();
        });
        draw(cx, window.into());
        view.read_with(cx, |view, cx| {
            // The countries of Luna came from the data into the selector.
            assert!(!view.luna_country.read(cx).value().is_empty());
        });
    }

    #[gpui::test]
    fn an_error_of_an_operation_shows_in_the_strip_and_can_go(cx: &mut TestAppContext) {
        let _dir = init(cx);
        let window = cx.add_window(AppView::new);
        let view = window.root(cx).expect("the root view");
        wait_until(cx, |cx| {
            view.read_with(cx, |view, cx| view.data.read(cx).info.is_some())
        });

        view.update(cx, |view, cx| {
            view.local_start = true;
            view.data.update(cx, |data, cx| {
                data.set_error("the store did not answer", cx)
            });
        });
        draw(cx, window.into());
        view.read_with(cx, |view, cx| {
            let shown = view.activity(cx).expect("a strip");
            assert_eq!(shown.state, ActivityState::Error);
            assert!(shown.can_dismiss);
        });

        view.update(cx, |view, cx| {
            view.data.update(cx, |data, cx| data.dismiss(cx))
        });
        view.read_with(cx, |view, cx| assert!(view.activity(cx).is_none()));
    }

    /// Whether the field of the question has the focus of the window.
    fn field_focused(
        view: &Entity<AppView>,
        window: gpui::WindowHandle<AppView>,
        cx: &mut TestAppContext,
    ) -> bool {
        let field = view.read_with(cx, |view, cx| {
            view.ask.read(cx).field.read(cx).focus_handle(cx)
        });
        window
            .update(cx, |_, window, _| field.is_focused(window))
            .expect("the window")
    }

    #[gpui::test]
    fn the_window_opens_at_the_question_with_the_focus_in_the_field(cx: &mut TestAppContext) {
        let _dir = init(cx);
        let window = cx.add_window(AppView::new);
        let view = window.root(cx).expect("the root view");
        wait_until(cx, |cx| {
            view.read_with(cx, |view, cx| view.data.read(cx).info.is_some())
        });
        // An empty library shows the setup of Steam first; the way out of it
        // shows the workspace.
        view.update(cx, |view, cx| {
            view.local_start = true;
            cx.notify();
        });
        draw(cx, window.into());
        cx.run_until_parked();

        view.read_with(cx, |view, _| assert_eq!(view.tab, Tab::Ask));
        assert_eq!(Tab::ALL[0], Tab::Ask);
        assert!(field_focused(&view, window, cx));
    }

    #[gpui::test]
    fn ctrl_l_brings_the_focus_back_from_another_tab(cx: &mut TestAppContext) {
        let _dir = init(cx);
        cx.update(|cx| {
            cx.bind_keys([gpui::KeyBinding::new("secondary-l", FocusQuestion, None)]);
        });
        let window = cx.add_window(AppView::new);
        let view = window.root(cx).expect("the root view");
        wait_until(cx, |cx| {
            view.read_with(cx, |view, cx| view.data.read(cx).info.is_some())
        });
        view.update(cx, |view, cx| {
            view.local_start = true;
            view.set_tab(Tab::OnSale, cx);
        });
        draw(cx, window.into());
        window
            .update(cx, |view, window, _| window.focus(&view.focus))
            .expect("the window");
        assert!(!field_focused(&view, window, cx));

        let mut vcx = gpui::VisualTestContext::from_window(window.into(), cx);
        vcx.simulate_keystrokes("secondary-l");
        draw(&mut vcx, window.into());

        view.read_with(&vcx, |view, _| assert_eq!(view.tab, Tab::Ask));
        assert!(field_focused(&view, window, &mut vcx));
    }
}
