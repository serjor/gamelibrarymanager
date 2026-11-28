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
    step: &'static str,
    title: &'static str,
    description: &'static str,
    trust: &'static str,
}

/// The words and the shape of the form of one target. The two fields are
/// always there: every provider asks for exactly two values.
struct FormCopy {
    heading: &'static str,
    first_label: &'static str,
    first_placeholder: &'static str,
    first_masked: bool,
    second_label: &'static str,
    second_placeholder: &'static str,
    second_masked: bool,
    submit: &'static str,
    /// What the button says while the request runs.
    submitting: &'static str,
}

impl SetupTarget {
    fn frame(self) -> FrameCopy {
        match self {
            Self::Steam => FrameCopy {
                step: "Step 1 · Connect a store",
                title: "Bring your collection together",
                description: "Connect one store to start your local game archive. You can add the other stores later.",
                trust: "Your Steam API key stays on this computer. The application never asks for your Steam password.",
            },
            Self::Gog => FrameCopy {
                step: "Step 1 · Connect a store",
                title: "Add GOG to the archive",
                description: "Use GOG's own sign-in page to bring another part of your collection into the local archive.",
                trust: "Your GOG password stays on GOG's page. This application receives only the permission that GOG gives back.",
            },
            Self::Epic => FrameCopy {
                step: "Step 1 · Connect a store",
                title: "Add Epic to the archive",
                description: "Connect Epic through its launcher flow. You can switch this provider off later if its private API changes.",
                trust: "Your Epic password stays on Epic's page. This application receives only the permission that Epic gives back.",
            },
            Self::Igdb => FrameCopy {
                step: "Optional provider · Metadata",
                title: "Add richer game records",
                description: "IGDB can add covers and summaries to your local collection. The library works without it.",
                trust: "The Twitch credentials belong to you and stay on this computer. IGDB is optional and never blocks the library.",
            },
            Self::Itad => FrameCopy {
                step: "Optional provider · Prices",
                title: "Bring price context to your wishlist",
                description: "ITAD can show the best current price and the historical low for each wished-for game.",
                trust: "The ITAD key stays on this computer. Prices are optional, so the wishlist remains available without them.",
            },
        }
    }

    fn form(self) -> FormCopy {
        match self {
            Self::Steam => FormCopy {
                heading: "Connect Steam",
                first_label: "Steam API key",
                first_placeholder: "32 characters",
                first_masked: false,
                second_label: "Your 64-bit SteamID",
                second_placeholder: "7656119…",
                second_masked: false,
                submit: "Connect",
                submitting: "Examining the key…",
            },
            Self::Gog => FormCopy {
                heading: "Connect GOG",
                first_label: "Client ID",
                first_placeholder: "46899977096215655",
                first_masked: false,
                second_label: "Client secret",
                second_placeholder: "64 characters",
                second_masked: false,
                submit: "Sign in to GOG",
                submitting: "Waiting for you to sign in…",
            },
            Self::Epic => FormCopy {
                heading: "Connect Epic",
                first_label: "Client ID",
                first_placeholder: "32 characters",
                first_masked: false,
                second_label: "Client secret",
                second_placeholder: "32 characters",
                second_masked: false,
                submit: "Sign in to Epic",
                submitting: "Waiting for you to sign in…",
            },
            Self::Igdb => FormCopy {
                heading: "Metadata: IGDB",
                first_label: "Client ID",
                first_placeholder: "",
                first_masked: false,
                second_label: "Client Secret",
                second_placeholder: "",
                second_masked: true,
                submit: "Save",
                submitting: "Examining…",
            },
            Self::Itad => FormCopy {
                heading: "Prices: IsThereAnyDeal",
                first_label: "ITAD API key",
                first_placeholder: "",
                first_masked: true,
                second_label: "Country",
                second_placeholder: "",
                second_masked: false,
                submit: "Save",
                submitting: "Examining…",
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
    format!("Could not open {url}: it is not a page that the application opens")
}

pub struct SetupScreen {
    target: SetupTarget,
    can_go_back: bool,
    first: Entity<TextInput>,
    second: Entity<TextInput>,
    busy: bool,
    error: Option<String>,
    _subscriptions: Vec<Subscription>,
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
        let copy = target.form();
        let field = |placeholder: &'static str, masked: bool, text: String, cx: &mut App| {
            cx.new(|cx| {
                let input = TextInput::new(cx).placeholder(placeholder).with_text(text);
                if masked { input.masked() } else { input }
            })
        };
        let first = field(copy.first_placeholder, copy.first_masked, String::new(), cx);
        let second_text = if target == SetupTarget::Itad {
            system_country()
        } else {
            String::new()
        };
        let second = field(copy.second_placeholder, copy.second_masked, second_text, cx);

        let subscriptions = vec![
            cx.subscribe(&first, |this, _, event, cx| match event {
                InputEvent::Changed => cx.notify(),
                InputEvent::Submitted => this.submit(cx),
                InputEvent::Up | InputEvent::Down => {}
            }),
            cx.subscribe(&second, |this, input, event, cx| match event {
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
        ];

        Self {
            target,
            can_go_back,
            first,
            second,
            busy: false,
            error: None,
            _subscriptions: subscriptions,
        }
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
        label: &'static str,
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
            SetupTarget::Steam => vec![paragraph(
                "The key is yours and it does not leave this computer. And because it is \
                 yours, Steam lets you read your library even if your profile is private.",
                cx,
            )],
            // Different from Steam, this screen asks for no *personal* key:
            // the pair identifies the application, not the user. The
            // application asks for it so that the program does not have to
            // carry it inside, which is the only reason that this screen
            // exists and it is correct to say it clearly.
            SetupTarget::Gog => vec![
                paragraph(
                    "Your GOG password does not come through here: the GOG page will open for \
                     you to sign in on it, and this application receives only the permission \
                     that GOG gives back.",
                    cx,
                ),
                paragraph(
                    "GOG does not let you register applications, thus the client pair of GOG \
                     Galaxy is necessary. It is not a key of yours and it is the same for all \
                     users; the application asks you for it so that it is not written inside \
                     the program.",
                    cx,
                ),
            ],
            // The same screen as GOG and for the same reason. The warning
            // about Epic is not decoration: this is the store with no public
            // contract of any kind, so it is the one that can stop working
            // from one day to the next, and saying so before the user connects
            // is cheaper than explaining it afterwards.
            SetupTarget::Epic => vec![
                paragraph(
                    "Your Epic password does not come through here: the Epic page will open \
                     for you to sign in on it, and this application receives only the \
                     permission that Epic gives back.",
                    cx,
                ),
                paragraph(
                    "Epic also does not let you register applications, thus the client pair of \
                     its own launcher is necessary. It is not a key of yours and it is the \
                     same for all users; the application asks you for it so that it is not \
                     written inside the program.",
                    cx,
                ),
                paragraph(
                    "Epic publishes no library API: this uses the API of its launcher. If it \
                     stops operating one day, you can switch Epic off and the remainder of \
                     your library will stay unchanged.",
                    cx,
                ),
            ],
            // IGDB belongs to Twitch, and its developer agreement prohibits a
            // client secret inside a desktop application. Either you build a
            // server of your own, or each user registers their application.
            // This screen is the cost of no server.
            SetupTarget::Igdb => vec![
                paragraph(
                    "An application of your own in the Twitch portal is necessary. It is free \
                     for non-commercial use. Without this the library operates in the same \
                     way, but the records keep the title of the store and have no cover.",
                    cx,
                ),
                // The Twitch form asks for three things that are not clear,
                // and a mistake in the third one leaves you with no secret and
                // with no reason why.
                paragraph("When you register it, the portal will ask you for:", cx),
                bullet(
                    "OAuth Redirect URL: write http://localhost. Their form makes it \
                     necessary, but this application never uses it: this application asks for \
                     the token with your credentials and with no redirect.",
                    &["OAuth Redirect URL"],
                    &["http://localhost"],
                    cx,
                ),
                bullet(
                    "Client Type: Confidential. A public application does not give you a \
                     Client Secret.",
                    &["Client Type", "Confidential"],
                    &[],
                    cx,
                ),
                bullet(
                    "Name: it is unique in all of Twitch, thus you can have to try more than \
                     one.",
                    &["Name"],
                    &[],
                    cx,
                ),
            ],
            // One more key, and for the same reason as the others: the
            // application carries no secret inside. Here the key is free and
            // you get it in one minute, thus the screen is short; what is not
            // clear is the country, and thus it has a field of its own and the
            // application does not assume it.
            SetupTarget::Itad => vec![
                paragraph(
                    "It gives a price to your wishlist: what each store asks today and the \
                     lowest price that the game has had. Without this the list operates in the \
                     same way, only with no prices.",
                    cx,
                ),
                paragraph(
                    "Register in ITAD, go to your applications and make one: the key appears \
                     there and it is free.",
                    cx,
                ),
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
                "Get my key at steamcommunity.com",
                links::STEAM_API_KEY,
                cx,
            ));
        }
        form = form.child(field(copy.second_label, &self.second, cx));
        form = match self.target {
            SetupTarget::Steam => {
                form.child(self.link("steam-id-link", "Find my SteamID", links::STEAM_ID, cx))
            }
            SetupTarget::Gog => form.child(self.link(
                "gog-client-link",
                "Where to find the GOG Galaxy client pair",
                links::GOG_CLIENT_SOURCE,
                cx,
            )),
            SetupTarget::Epic => form.child(self.link(
                "epic-client-link",
                "Where to find the client pair of the Epic launcher",
                links::EPIC_CLIENT_SOURCE,
                cx,
            )),
            SetupTarget::Igdb => form.child(self.link(
                "twitch-link",
                "Register my application in dev.twitch.tv",
                links::TWITCH_APPS,
                cx,
            )),
            // With no country, ITAD answers with the stores and the currency
            // of a different market, and you do not see the error: you see
            // prices, only they are not your prices.
            SetupTarget::Itad => form
                .child(paragraph(
                    "A code of two letters. It decides which stores the search uses and the \
                     currency of the price.",
                    cx,
                ))
                .child(self.link(
                    "itad-link",
                    "Get my key at isthereanydeal.com",
                    links::ITAD_APPS,
                    cx,
                )),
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
            Button::new("setup-back", "Back")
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
            .child(form_heading("Passphrase of the store", cx))
            .child(paragraph(
                "This system has no keyring in which to keep the keys, thus they are \
                 encrypted in a file. If you lose this passphrase you must write the API \
                 keys again: the passphrase is kept in no place.",
                cx,
            ))
            .child(field("Passphrase", &self.passphrase, cx));
        if let Some(error) = &self.error {
            form = form.child(kit::error_text(error.clone(), cx));
        }
        form = form.child(submit_row(
            Button::new(
                "unlock-submit",
                if self.busy {
                    "Opening…"
                } else {
                    "Open the store"
                },
            )
            .primary()
            .disabled(!can_unlock)
            .on_click(cx.listener(|this, _, _, cx| this.submit(cx))),
        ));

        frame(
            &FrameCopy {
                step: "Before first use · Local security",
                title: "Unlock your local secret store",
                description: "Enter the passphrase that protects credentials on this machine.",
                trust: "The passphrase decrypts local credentials. It is never sent to a store and the application does not keep a copy.",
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
                        .child("Personal archive"),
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
                        .child("Private by design"),
                )
                .child(
                    div()
                        .text_size(T_M)
                        .line_height(relative(1.5))
                        .text_color(colours.text_muted)
                        .child(copy.trust),
                ),
        );

    let context = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w(px(256.))
        .child(brand)
        .child(kit::kicker(copy.step, cx).mt(E_7).mb(E_2))
        .child(
            div()
                .max_w(px(448.))
                .font_family(theme.font_display.clone())
                .text_size(T_2XL)
                .line_height(relative(1.15))
                .font_weight(FontWeight::BOLD)
                .text_color(colours.text)
                .child(copy.title),
        )
        .child(
            div()
                .max_w(px(480.))
                .mt(E_4)
                .text_size(T_BASE)
                .line_height(relative(1.5))
                .text_color(colours.text_muted)
                .child(copy.description),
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

fn form_heading(text: &'static str, cx: &App) -> gpui::Div {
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
fn paragraph(text: &'static str, cx: &App) -> AnyElement {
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
fn bullet(text: &'static str, strong: &[&str], code: &[&str], cx: &App) -> AnyElement {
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
                .child(StyledText::new(SharedString::new_static(text)).with_highlights(highlights)),
        )
        .into_any_element()
}

/// The name of a field and the field below it.
fn field(label: &'static str, input: &Entity<TextInput>, cx: &App) -> gpui::Div {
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
