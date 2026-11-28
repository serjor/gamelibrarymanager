//! The first-use screens: connect a store, add a provider, open the encrypted
//! store of secrets.
//!
//! Each form keeps its own fields and its own use case. The frame only gives
//! them the same context: what step the user is on, why the application can
//! be trusted, and where Back goes when the form came from Utilities.
//!
//! The frame does not scroll itself. The page that the shell puts it on is
//! the one region that scrolls: a stacked form can be taller than a small
//! window, and its first and last controls must stay in reach.

use gpui::{
    AnyElement, App, Context, Entity, EventEmitter, FontWeight, HighlightStyle, SharedString,
    StyledText, Subscription, Window, div, prelude::*, px, relative,
};

use crate::commands;
use crate::login;
use crate::ui::app::brand_mark;
use crate::ui::backend;
use crate::ui::kit::{self, Button, InputEvent, TextInput};
use crate::ui::language::ActiveLanguage;
use crate::ui::links;
use crate::ui::theme::{E_1, E_2, E_3, E_4, E_5, E_7, E_8, T_2XL, T_BASE, T_M, T_XL, T_XS, theme};

/// What a setup screen connects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetupTarget {
    Steam,
    Gog,
    Epic,
    Igdb,
    Itad,
}

/// How a setup screen ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetupEvent {
    /// The credential is kept: the application reads everything again.
    Connected,
    /// The user went back with nothing changed.
    Back,
}

/// The words of the frame around a form.
struct FrameCopy {
    step: String,
    title: String,
    description: String,
    trust: String,
}

/// The words and the shape of the form of one target. The two fields are
/// always there: every provider asks for exactly two values.
struct FormCopy {
    heading: String,
    first_label: String,
    first_placeholder: String,
    first_masked: bool,
    second_label: String,
    second_placeholder: String,
    second_masked: bool,
    submit: String,
    /// What the button says while the request runs.
    submitting: String,
}

impl SetupTarget {
    fn frame(self) -> FrameCopy {
        match self {
            Self::Steam => FrameCopy {
                step: t!("setup-step-connect-store"),
                title: t!("setup-steam-title"),
                description: t!("setup-steam-description"),
                trust: t!("setup-steam-trust"),
            },
            Self::Gog => FrameCopy {
                step: t!("setup-step-connect-store"),
                title: t!("setup-login-title", store = "GOG"),
                description: t!("setup-gog-description"),
                trust: t!("setup-login-trust", store = "GOG"),
            },
            Self::Epic => FrameCopy {
                step: t!("setup-step-connect-store"),
                title: t!("setup-login-title", store = "Epic"),
                description: t!("setup-epic-description"),
                trust: t!("setup-login-trust", store = "Epic"),
            },
            Self::Igdb => FrameCopy {
                step: t!("setup-step-metadata"),
                title: t!("setup-igdb-title"),
                description: t!("setup-igdb-description"),
                trust: t!("setup-igdb-trust"),
            },
            Self::Itad => FrameCopy {
                step: t!("setup-step-prices"),
                title: t!("setup-itad-title"),
                description: t!("setup-itad-description"),
                trust: t!("setup-itad-trust"),
            },
        }
    }

    fn form(self) -> FormCopy {
        match self {
            Self::Steam => FormCopy {
                heading: t!("setup-connect-heading", store = "Steam"),
                first_label: t!("setup-steam-key-label"),
                first_placeholder: t!("setup-placeholder-characters", count = 32),
                first_masked: false,
                second_label: t!("setup-steam-id-label"),
                // The start of every SteamID: a value, not a word.
                second_placeholder: "7656119…".to_owned(),
                second_masked: false,
                submit: t!("setup-steam-connect"),
                submitting: t!("setup-steam-submitting"),
            },
            Self::Gog => FormCopy {
                heading: t!("setup-connect-heading", store = "GOG"),
                first_label: t!("setup-client-id"),
                // The Client ID of GOG Galaxy: a value, not a word.
                first_placeholder: "46899977096215655".to_owned(),
                first_masked: false,
                second_label: t!("setup-client-secret"),
                second_placeholder: t!("setup-placeholder-characters", count = 64),
                second_masked: false,
                submit: t!("setup-login-submit", store = "GOG"),
                submitting: t!("setup-login-submitting"),
            },
            Self::Epic => FormCopy {
                heading: t!("setup-connect-heading", store = "Epic"),
                first_label: t!("setup-client-id"),
                first_placeholder: t!("setup-placeholder-characters", count = 32),
                first_masked: false,
                second_label: t!("setup-client-secret"),
                second_placeholder: t!("setup-placeholder-characters", count = 32),
                second_masked: false,
                submit: t!("setup-login-submit", store = "Epic"),
                submitting: t!("setup-login-submitting"),
            },
            Self::Igdb => FormCopy {
                heading: t!("setup-igdb-heading"),
                first_label: t!("setup-client-id"),
                first_placeholder: String::new(),
                first_masked: false,
                second_label: t!("setup-igdb-client-secret"),
                second_placeholder: String::new(),
                second_masked: true,
                submit: t!("setup-save"),
                submitting: t!("setup-examining"),
            },
            Self::Itad => FormCopy {
                heading: t!("setup-itad-heading"),
                first_label: t!("setup-itad-key-label"),
                first_placeholder: String::new(),
                first_masked: true,
                second_label: t!("setup-itad-country-label"),
                second_placeholder: String::new(),
                second_masked: false,
                submit: t!("setup-save"),
                submitting: t!("setup-examining"),
            },
        }
    }
}

/// The country with which the prices are requested, taken from the language
/// of the system: the region of `es_ES.UTF-8` is `ES`.
///
/// It is a proposal, not a rule: the field stays editable because a user whose
/// system is in English does not necessarily buy in the United States, and a
/// user whose system is in Spanish does not necessarily buy in Spain.
fn country_of_locale(locale: &str) -> String {
    let name = locale.split(['.', '@']).next().unwrap_or_default();
    let Some((_, region)) = name.split_once(['_', '-']) else {
        return String::new();
    };
    if region.len() == 2 && region.chars().all(|c| c.is_ascii_alphabetic()) {
        region.to_ascii_uppercase()
    } else {
        String::new()
    }
}

/// The locale of the system, as the environment gives it. The first variable
/// that has a value decides, in the order in which the C library reads them.
fn system_country() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(|name| std::env::var(name).ok())
        .find(|value| !value.is_empty())
        .map(|locale| country_of_locale(&locale))
        .unwrap_or_default()
}

/// The first two characters of a country. The field takes no more than the
/// code has.
fn country_limit(text: &str) -> Option<String> {
    (text.chars().count() > 2).then(|| text.chars().take(2).collect())
}

/// The two fields of the form of `target`, with their text.
fn inputs(
    target: SetupTarget,
    first_text: String,
    second_text: String,
    cx: &mut App,
) -> (Entity<TextInput>, Entity<TextInput>) {
    let copy = target.form();
    let field = |placeholder: String, masked: bool, text: String, cx: &mut App| {
        cx.new(|cx| {
            let input = TextInput::new(cx).placeholder(placeholder).with_text(text);
            if masked { input.masked() } else { input }
        })
    };
    (
        field(copy.first_placeholder, copy.first_masked, first_text, cx),
        field(copy.second_placeholder, copy.second_masked, second_text, cx),
    )
}

/// The two values are there and no request runs.
fn can_submit(busy: bool, first: &str, second: &str) -> bool {
    !busy && !first.is_empty() && !second.is_empty()
}

/// A passphrase of fewer than eight characters opens nothing: the store
/// refuses it, thus the button does not offer it.
fn can_unlock(busy: bool, passphrase: &str) -> bool {
    !busy && passphrase.encode_utf16().count() >= 8
}

/// What the screen says when the interface refuses an address. If the browser
/// does not open, the user looks at a dead link and does not know why: it is
/// better to say it and show the URL, with the reason.
fn link_refused(url: &str) -> String {
    t!("setup-link-refused", url = url)
}

pub struct SetupScreen {
    target: SetupTarget,
    can_go_back: bool,
    first: Entity<TextInput>,
    second: Entity<TextInput>,
    busy: bool,
    error: Option<String>,
    /// The subscriptions to the two fields. The fields are made again when
    /// the language changes, and these with them.
    _subscriptions: Vec<Subscription>,
    _language: Subscription,
}

impl EventEmitter<SetupEvent> for SetupScreen {}

impl SetupScreen {
    /// `can_go_back` is `false` on the first screen of the application: there
    /// is nothing behind it.
    pub fn new(
        target: SetupTarget,
        can_go_back: bool,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let second_text = if target == SetupTarget::Itad {
            system_country()
        } else {
            String::new()
        };
        let (first, second) = inputs(target, String::new(), second_text, cx);
        let subscriptions = Self::subscribe(&first, &second, cx);
        // A placeholder is text that the field keeps: in a new language the
        // fields are made again, with what the user already wrote.
        let language = cx.observe_global::<ActiveLanguage>(|this, cx| this.relabel(cx));

        Self {
            target,
            can_go_back,
            first,
            second,
            busy: false,
            error: None,
            _subscriptions: subscriptions,
            _language: language,
        }
    }

    fn subscribe(
        first: &Entity<TextInput>,
        second: &Entity<TextInput>,
        cx: &mut Context<Self>,
    ) -> Vec<Subscription> {
        vec![
            cx.subscribe(first, |this, _, event, cx| match event {
                InputEvent::Changed => cx.notify(),
                InputEvent::Submitted => this.submit(cx),
                InputEvent::Up | InputEvent::Down => {}
            }),
            cx.subscribe(second, |this, input, event, cx| match event {
                InputEvent::Changed => {
                    if this.target == SetupTarget::Itad
                        && let Some(short) = country_limit(input.read(cx).text())
                    {
                        input.update(cx, |input, cx| input.set_text(short, cx));
                    }
                    cx.notify();
                }
                InputEvent::Submitted => this.submit(cx),
                InputEvent::Up | InputEvent::Down => {}
            }),
        ]
    }

    /// The placeholders in the active language.
    fn relabel(&mut self, cx: &mut Context<Self>) {
        let first_text = self.first.read(cx).text().to_owned();
        let second_text = self.second.read(cx).text().to_owned();
        let (first, second) = inputs(self.target, first_text, second_text, cx);
        self._subscriptions = Self::subscribe(&first, &second, cx);
        self.first = first;
        self.second = second;
        cx.notify();
    }

    fn can_submit(&self, cx: &App) -> bool {
        can_submit(
            self.busy,
            self.first.read(cx).text(),
            self.second.read(cx).text(),
        )
    }

    /// Sends the two values to the use case of the target. The use case
    /// examines them against the provider before it keeps them: you see a
    /// copy-and-paste error here and not as an empty library.
    fn submit(&mut self, cx: &mut Context<Self>) {
        if !self.can_submit(cx) {
            return;
        }
        self.busy = true;
        self.error = None;
        cx.notify();

        let first = self.first.read(cx).text().to_owned();
        let second = self.second.read(cx).text().to_owned();
        match self.target {
            SetupTarget::Steam => backend::run(
                cx,
                |state| async move {
                    commands::connect_steam(&state, first, second)
                        .await
                        .map(|_| ())
                        .map_err(|error| error.to_string())
                },
                Self::finished,
            ),
            // These two open the page of the store in a window of its own and
            // end when that window ends: the password of the store never
            // comes through this screen.
            SetupTarget::Gog => backend::run(
                cx,
                |state| async move {
                    login::connect_gog(&state, first, second)
                        .await
                        .map(|_| ())
                        .map_err(|error| error.to_string())
                },
                Self::finished,
            ),
            SetupTarget::Epic => backend::run(
                cx,
                |state| async move {
                    login::connect_epic(&state, first, second)
                        .await
                        .map(|_| ())
                        .map_err(|error| error.to_string())
                },
                Self::finished,
            ),
            SetupTarget::Igdb => backend::run(
                cx,
                |state| async move {
                    commands::set_igdb_credentials(&state, first, second)
                        .await
                        .map_err(|error| error.to_string())
                },
                Self::finished,
            ),
            SetupTarget::Itad => backend::run(
                cx,
                |state| async move {
                    commands::set_itad_credentials(&state, first, second)
                        .await
                        .map_err(|error| error.to_string())
                },
                Self::finished,
            ),
        }
    }

    fn finished(&mut self, result: Result<(), String>, cx: &mut Context<Self>) {
        self.busy = false;
        match result {
            Ok(()) => {
                // The values are in the store of secrets now. The screen has
                // no reason to keep a copy of them.
                self.first.update(cx, |input, cx| input.set_text("", cx));
                if self.target != SetupTarget::Itad {
                    self.second.update(cx, |input, cx| input.set_text("", cx));
                }
                cx.emit(SetupEvent::Connected);
            }
            Err(error) => self.error = Some(error),
        }
        cx.notify();
    }

    fn open_link(&mut self, url: &str, cx: &mut Context<Self>) {
        if !links::open(url, cx) {
            self.error = Some(link_refused(url));
            cx.notify();
        }
    }

    fn link(
        &self,
        id: &'static str,
        label: String,
        url: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // A link is as wide as its text, and not as wide as the form.
        div()
            .flex()
            .child(
                Button::new(id, label)
                    .link()
                    .on_click(cx.listener(move |this, _, _, cx| this.open_link(url, cx))),
            )
            .into_any_element()
    }

    /// The text above the fields: why the application asks for these values.
    fn introduction(&self, cx: &App) -> Vec<AnyElement> {
        match self.target {
            // To ask for two keys before the user sees one game is the largest
            // risk that they leave the product, thus this screen carries the
            // direct links, says what each value is for and examines the
            // values against the API immediately.
            SetupTarget::Steam => vec![paragraph(t!("setup-steam-intro"), cx)],
            // Different from Steam, this screen asks for no *personal* key:
            // the pair identifies the application, not the user. The
            // application asks for it so that the program does not have to
            // carry it inside, which is the only reason that this screen
            // exists and it is correct to say it clearly.
            SetupTarget::Gog => vec![
                paragraph(t!("setup-login-password", store = "GOG"), cx),
                paragraph(t!("setup-gog-client-pair"), cx),
            ],
            // The same screen as GOG and for the same reason. The warning
            // about Epic is not decoration: this is the store with no public
            // contract of any kind, so it is the one that can stop working
            // from one day to the next, and saying so before the user connects
            // is cheaper than explaining it afterwards.
            SetupTarget::Epic => vec![
                paragraph(t!("setup-login-password", store = "Epic"), cx),
                paragraph(t!("setup-epic-client-pair"), cx),
                paragraph(t!("setup-epic-private-api"), cx),
            ],
            // IGDB belongs to Twitch, and its developer agreement prohibits a
            // client secret inside a desktop application. Either you build a
            // server of your own, or each user registers their application.
            // This screen is the cost of no server.
            SetupTarget::Igdb => vec![
                paragraph(t!("setup-igdb-intro"), cx),
                // The Twitch form asks for three things that are not clear,
                // and a mistake in the third one leaves you with no secret and
                // with no reason why.
                paragraph(t!("setup-igdb-portal-asks"), cx),
                // The marked words are the words of the Twitch form, which is
                // in English: each language keeps them as they are.
                bullet(
                    t!("setup-igdb-redirect"),
                    &["OAuth Redirect URL"],
                    &["http://localhost"],
                    cx,
                ),
                bullet(
                    t!("setup-igdb-client-type"),
                    &["Client Type", "Confidential"],
                    &[],
                    cx,
                ),
                bullet(t!("setup-igdb-name"), &["Name"], &[], cx),
            ],
            // One more key, and for the same reason as the others: the
            // application carries no secret inside. Here the key is free and
            // you get it in one minute, thus the screen is short; what is not
            // clear is the country, and thus it has a field of its own and the
            // application does not assume it.
            SetupTarget::Itad => vec![
                paragraph(t!("setup-itad-intro"), cx),
                paragraph(t!("setup-itad-register"), cx),
            ],
        }
    }
}

impl Render for SetupScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let copy = self.target.form();
        let can_submit = self.can_submit(cx);

        let mut form = form_column()
            .child(form_heading(copy.heading, cx))
            .children(self.introduction(cx))
            .child(field(copy.first_label, &self.first, cx));
        if self.target == SetupTarget::Steam {
            form = form.child(self.link(
                "steam-key-link",
                t!("setup-steam-key-link"),
                links::STEAM_API_KEY,
                cx,
            ));
        }
        form = form.child(field(copy.second_label, &self.second, cx));
        form = match self.target {
            SetupTarget::Steam => form.child(self.link(
                "steam-id-link",
                t!("setup-steam-id-link"),
                links::STEAM_ID,
                cx,
            )),
            SetupTarget::Gog => form.child(self.link(
                "gog-client-link",
                t!("setup-gog-client-link"),
                links::GOG_CLIENT_SOURCE,
                cx,
            )),
            SetupTarget::Epic => form.child(self.link(
                "epic-client-link",
                t!("setup-epic-client-link"),
                links::EPIC_CLIENT_SOURCE,
                cx,
            )),
            SetupTarget::Igdb => form.child(self.link(
                "twitch-link",
                t!("setup-igdb-twitch-link"),
                links::TWITCH_APPS,
                cx,
            )),
            // With no country, ITAD answers with the stores and the currency
            // of a different market, and you do not see the error: you see
            // prices, only they are not your prices.
            SetupTarget::Itad => form
                .child(paragraph(t!("setup-itad-country-hint"), cx))
                .child(self.link("itad-link", t!("setup-itad-link"), links::ITAD_APPS, cx)),
        };
        if let Some(error) = &self.error {
            form = form.child(kit::error_text(error.clone(), cx));
        }
        form = form.child(submit_row(
            Button::new(
                "setup-submit",
                if self.busy {
                    copy.submitting
                } else {
                    copy.submit
                },
            )
            .primary()
            .disabled(!can_submit)
            .on_click(cx.listener(|this, _, _, cx| this.submit(cx))),
        ));

        let back = self.can_go_back.then(|| {
            Button::new("setup-back", t!("setup-back"))
                .link()
                .on_click(cx.listener(|_, _, _, cx| cx.emit(SetupEvent::Back)))
        });
        frame(&self.target.frame(), form, back, cx)
    }
}

/// How the unlock screen ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnlockEvent {
    Unlocked,
}

/// Asks for the passphrase of the encrypted store, on a machine with no
/// keyring.
///
/// It appears only on machines with no keyring: containers, minimal desktops,
/// remote sessions. To find that when you keep the first key would be the
/// worst moment to find it, thus the application detects it at the start.
pub struct UnlockScreen {
    passphrase: Entity<TextInput>,
    busy: bool,
    error: Option<String>,
    _subscription: Subscription,
}

impl EventEmitter<UnlockEvent> for UnlockScreen {}

impl UnlockScreen {
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        let passphrase = cx.new(|cx| TextInput::new(cx).masked());
        let subscription = cx.subscribe(&passphrase, |this, _, event, cx| match event {
            InputEvent::Changed => cx.notify(),
            InputEvent::Submitted => this.submit(cx),
            InputEvent::Up | InputEvent::Down => {}
        });
        Self {
            passphrase,
            busy: false,
            error: None,
            _subscription: subscription,
        }
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        let passphrase = self.passphrase.read(cx).text().to_owned();
        if !can_unlock(self.busy, &passphrase) {
            return;
        }
        self.busy = true;
        self.error = None;
        cx.notify();
        backend::run(
            cx,
            |state| async move {
                commands::unlock_secrets(&state, passphrase)
                    .await
                    .map_err(|error| error.to_string())
            },
            |this, result: Result<(), String>, cx| {
                this.busy = false;
                match result {
                    Ok(()) => {
                        // The passphrase is kept in no place, and that
                        // includes this field.
                        this.passphrase
                            .update(cx, |input, cx| input.set_text("", cx));
                        cx.emit(UnlockEvent::Unlocked);
                    }
                    Err(error) => this.error = Some(error),
                }
                cx.notify();
            },
        );
    }
}

impl Render for UnlockScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let can_unlock = can_unlock(self.busy, self.passphrase.read(cx).text());
        let mut form = form_column()
            .child(form_heading(t!("setup-unlock-heading"), cx))
            .child(paragraph(t!("setup-unlock-text"), cx))
            .child(field(t!("setup-unlock-field"), &self.passphrase, cx));
        if let Some(error) = &self.error {
            form = form.child(kit::error_text(error.clone(), cx));
        }
        form = form.child(submit_row(
            Button::new(
                "unlock-submit",
                if self.busy {
                    t!("setup-unlock-submitting")
                } else {
                    t!("setup-unlock-submit")
                },
            )
            .primary()
            .disabled(!can_unlock)
            .on_click(cx.listener(|this, _, _, cx| this.submit(cx))),
        ));

        frame(
            &FrameCopy {
                step: t!("setup-step-unlock"),
                title: t!("setup-unlock-title"),
                description: t!("setup-unlock-description"),
                trust: t!("setup-unlock-trust"),
            },
            form,
            None,
            cx,
        )
    }
}

// ---- The pieces that the two screens share ---------------------------------

/// The widest that the frame becomes. A form that follows a wide window ends
/// with its text far from its fields.
const FRAME_MAX_WIDTH: f32 = 1056.;
/// The widest that the form becomes.
const FORM_MAX_WIDTH: f32 = 512.;

/// The shared first-use surface: the context on the left, the form on the
/// right.
fn frame(copy: &FrameCopy, form: gpui::Div, back: Option<Button>, cx: &App) -> gpui::Div {
    let theme = theme(cx);
    let colours = &theme.colours;

    let brand = div()
        .flex()
        .items_center()
        .gap(E_3)
        .child(brand_mark(cx))
        .child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .gap(E_1)
                .child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .child("Game Library Manager"),
                )
                .child(
                    div()
                        .text_size(T_XS)
                        .text_color(colours.text_muted)
                        .child(t!("setup-brand-tagline")),
                ),
        );

    let trust = div()
        .flex()
        .items_start()
        .gap(E_3)
        .max_w(px(544.))
        .mt(E_7)
        .p(E_4)
        .rounded(theme.radius_m)
        .border_1()
        .border_color(colours.border)
        .bg(colours.surface_accent)
        .child(
            // The mark is a ring with a dot and not a tick: a font of a skin
            // can lack the glyph, and a box is always there.
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(24.))
                .rounded_full()
                .border_1()
                .border_color(colours.accent)
                .child(div().size(px(8.)).rounded_full().bg(colours.accent)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .gap(E_1)
                .child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .child(t!("setup-trust-heading")),
                )
                .child(
                    div()
                        .text_size(T_M)
                        .line_height(relative(1.5))
                        .text_color(colours.text_muted)
                        .child(copy.trust.clone()),
                ),
        );

    let context = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w(px(256.))
        .child(brand)
        .child(kit::kicker(copy.step.clone(), cx).mt(E_7).mb(E_2))
        .child(
            div()
                .max_w(px(448.))
                .font_family(theme.font_display.clone())
                .text_size(T_2XL)
                .line_height(relative(1.15))
                .font_weight(FontWeight::BOLD)
                .text_color(colours.text)
                .child(copy.title.clone()),
        )
        .child(
            div()
                .max_w(px(480.))
                .mt(E_4)
                .text_size(T_BASE)
                .line_height(relative(1.5))
                .text_color(colours.text_muted)
                .child(copy.description.clone()),
        )
        .child(trust);

    let mut surface = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .justify_center()
        .pl(E_7)
        .border_l_1()
        .border_color(colours.border)
        .child(form);
    if let Some(back) = back {
        surface = surface.child(div().flex().mt(E_5).child(back));
    }

    div()
        .flex()
        .flex_none()
        .w_full()
        .max_w(px(FRAME_MAX_WIDTH))
        .gap(E_8)
        .p(E_7)
        .rounded(theme.radius_l)
        .border_1()
        .border_color(colours.border)
        .bg(colours.surface_raised)
        .text_color(colours.text)
        .child(context)
        .child(surface)
}

fn form_column() -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .w_full()
        .max_w(px(FORM_MAX_WIDTH))
        .gap(E_3)
}

fn form_heading(text: String, cx: &App) -> gpui::Div {
    let theme = theme(cx);
    div()
        .font_family(theme.font_display.clone())
        .text_size(T_XL)
        .line_height(relative(1.15))
        .font_weight(FontWeight::BOLD)
        .text_color(theme.colours.text)
        .child(text)
}

/// A paragraph that explains. It wraps in the width of the form.
fn paragraph(text: String, cx: &App) -> AnyElement {
    div()
        .text_size(T_M)
        .line_height(relative(1.5))
        .text_color(theme(cx).colours.text_muted)
        .child(text)
        .into_any_element()
}

/// One point of a list, with some of its words strong and some of them as
/// code. Each of those words is found in the text: the text is written one
/// time and no position is counted by hand.
fn bullet(text: String, strong: &[&str], code: &[&str], cx: &App) -> AnyElement {
    let colours = &theme(cx).colours;
    let mut highlights = Vec::new();
    for word in strong {
        if let Some(start) = text.find(word) {
            highlights.push((
                start..start + word.len(),
                HighlightStyle {
                    color: Some(colours.text.into()),
                    font_weight: Some(FontWeight::BOLD),
                    ..Default::default()
                },
            ));
        }
    }
    for word in code {
        if let Some(start) = text.find(word) {
            highlights.push((
                start..start + word.len(),
                HighlightStyle {
                    color: Some(colours.text.into()),
                    background_color: Some(colours.surface_sunken.into()),
                    ..Default::default()
                },
            ));
        }
    }
    // The text shaper wants the ranges in the order of the text.
    highlights.sort_by_key(|(range, _)| range.start);

    div()
        .flex()
        .items_start()
        .gap(E_3)
        .pl(E_2)
        .text_size(T_M)
        .line_height(relative(1.5))
        .text_color(colours.text_muted)
        .child(
            // The point is a box and not a glyph, for the same reason as the
            // trust mark.
            div()
                .flex_none()
                .mt(px(8.))
                .size(px(5.))
                .rounded_full()
                .bg(colours.text_muted),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(StyledText::new(SharedString::from(text)).with_highlights(highlights)),
        )
        .into_any_element()
}

/// The name of a field and the field below it.
fn field(label: String, input: &Entity<TextInput>, cx: &App) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap(E_2)
        .mt(E_2)
        .child(kit::field_label(label, cx))
        .child(input.clone())
}

/// The button that sends the form. It is as wide as its text.
fn submit_row(button: Button) -> gpui::Div {
    div().flex().mt(E_2).child(button)
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;
    use crate::ui::testing::{draw, init, wait_until};

    #[test]
    fn the_country_is_the_region_of_the_locale() {
        assert_eq!(country_of_locale("es_ES.UTF-8"), "ES");
        assert_eq!(country_of_locale("en_GB"), "GB");
        assert_eq!(country_of_locale("de-de"), "DE");
        assert_eq!(country_of_locale("ca_ES@valencia"), "ES");
    }

    /// The field stays empty and the user writes the code: a country that the
    /// application invented would give prices of a different market.
    #[test]
    fn a_locale_with_no_region_proposes_no_country() {
        assert_eq!(country_of_locale("C"), "");
        assert_eq!(country_of_locale("C.UTF-8"), "");
        assert_eq!(country_of_locale("POSIX"), "");
        assert_eq!(country_of_locale("es"), "");
        assert_eq!(country_of_locale("es_419"), "");
        assert_eq!(country_of_locale(""), "");
    }

    #[test]
    fn the_country_takes_two_characters_and_no_more() {
        assert_eq!(country_limit("E"), None);
        assert_eq!(country_limit("ES"), None);
        assert_eq!(country_limit("ESP"), Some("ES".to_owned()));
    }

    #[test]
    fn the_form_is_sent_only_with_the_two_values_and_with_no_request_in_progress() {
        assert!(can_submit(false, "key", "id"));
        assert!(!can_submit(false, "", "id"));
        assert!(!can_submit(false, "key", ""));
        assert!(!can_submit(true, "key", "id"));
    }

    #[test]
    fn a_passphrase_needs_eight_characters() {
        assert!(!can_unlock(false, "1234567"));
        assert!(can_unlock(false, "12345678"));
        assert!(!can_unlock(true, "12345678"));
    }

    /// The reason that the user supplies the client pair is part of the
    /// agreement with the user, and it is written in
    /// `docs/connectors/credentials-outside-the-binary.md`.
    #[test]
    fn each_target_has_its_words_and_masks_only_what_is_a_secret_of_the_user() {
        let targets = [
            SetupTarget::Steam,
            SetupTarget::Gog,
            SetupTarget::Epic,
            SetupTarget::Igdb,
            SetupTarget::Itad,
        ];
        for target in targets {
            let form = target.form();
            let frame = target.frame();
            assert!(!form.heading.is_empty(), "{target:?}");
            assert!(!form.submit.is_empty(), "{target:?}");
            assert!(form.submitting.ends_with('…'), "{target:?}");
            assert!(!frame.title.is_empty(), "{target:?}");
            assert!(!frame.trust.is_empty(), "{target:?}");
        }
        assert!(SetupTarget::Igdb.form().second_masked);
        assert!(SetupTarget::Itad.form().first_masked);
        assert!(!SetupTarget::Itad.form().second_masked);
    }

    #[gpui::test]
    fn each_setup_form_draws_and_starts_with_nothing_to_send(cx: &mut TestAppContext) {
        let _dir = init(cx);
        for target in [
            SetupTarget::Steam,
            SetupTarget::Gog,
            SetupTarget::Epic,
            SetupTarget::Igdb,
        ] {
            let window = cx.add_window(|window, cx| SetupScreen::new(target, true, window, cx));
            let screen = window.root(cx).expect("the screen");
            draw(cx, window.into());
            screen.read_with(cx, |screen, cx| {
                assert!(!screen.can_submit(cx), "{target:?}");
                assert!(screen.error.is_none(), "{target:?}");
            });
        }
    }

    #[gpui::test]
    fn the_two_values_make_the_form_ready(cx: &mut TestAppContext) {
        let _dir = init(cx);
        let window =
            cx.add_window(|window, cx| SetupScreen::new(SetupTarget::Steam, false, window, cx));
        let screen = window.root(cx).expect("the screen");
        screen.update(cx, |screen, cx| {
            screen
                .first
                .update(cx, |input, cx| input.set_text("key", cx));
            assert!(!screen.can_submit(cx));
            screen
                .second
                .update(cx, |input, cx| input.set_text("7656", cx));
            assert!(screen.can_submit(cx));
        });
        draw(cx, window.into());
    }

    /// The use case refuses the country before it asks the network for
    /// anything, thus this test needs no server.
    #[gpui::test]
    fn an_error_of_the_use_case_shows_under_the_form_and_the_form_is_ready_again(
        cx: &mut TestAppContext,
    ) {
        let _dir = init(cx);
        let window =
            cx.add_window(|window, cx| SetupScreen::new(SetupTarget::Itad, true, window, cx));
        let screen = window.root(cx).expect("the screen");
        screen.update(cx, |screen, cx| {
            screen
                .first
                .update(cx, |input, cx| input.set_text("a key", cx));
            screen
                .second
                .update(cx, |input, cx| input.set_text("12", cx));
            screen.submit(cx);
            assert!(screen.busy);
            assert!(!screen.can_submit(cx), "one request at a time");
        });
        wait_until(cx, |cx| screen.read_with(cx, |screen, _| !screen.busy));
        draw(cx, window.into());
        screen.read_with(cx, |screen, cx| {
            assert!(
                screen
                    .error
                    .as_deref()
                    .is_some_and(|error| error.contains("two letters")),
                "{:?}",
                screen.error
            );
            assert!(screen.can_submit(cx));
        });
    }

    #[gpui::test]
    fn the_unlock_screen_draws_and_a_short_passphrase_sends_nothing(cx: &mut TestAppContext) {
        let _dir = init(cx);
        let window = cx.add_window(UnlockScreen::new);
        let screen = window.root(cx).expect("the screen");
        screen.update(cx, |screen, cx| {
            screen
                .passphrase
                .update(cx, |input, cx| input.set_text("short", cx));
            screen.submit(cx);
            assert!(!screen.busy);
        });
        draw(cx, window.into());
    }
}
