//! The small set of controls that every screen uses.
//!
//! GPUI gives boxes, text and events. The controls are made here, one time,
//! and each of them takes its colours from the tokens: a screen never styles
//! a button itself.

pub mod select;
pub mod text_input;

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, FontWeight, MouseButton, SharedString, Stateful,
    Window, div, prelude::*, px,
};

pub use select::{Select, SelectEvent, SelectOption};
pub use text_input::{InputEvent, TextInput};

use crate::ui::theme::{E_1, E_2, E_3, E_4, E_5, E_6, T_L, T_M, T_S, T_XL, T_XS, theme};

/// What a click runs.
pub type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// How a button looks, by what it does.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ButtonKind {
    /// An ordinary command.
    Plain,
    /// The one command that the screen is about.
    Primary,
    /// A command that reads as text: a secondary way out.
    Link,
    /// One of a group of which one is on: a view mode, a filter chip.
    Toggle { on: bool },
}

/// A button. A disabled button shows that it is there and does nothing.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    kind: ButtonKind,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: ButtonKind::Plain,
            disabled: false,
            on_click: None,
        }
    }

    pub fn primary(mut self) -> Self {
        self.kind = ButtonKind::Primary;
        self
    }

    pub fn link(mut self) -> Self {
        self.kind = ButtonKind::Link;
        self
    }

    pub fn toggle(mut self, on: bool) -> Self {
        self.kind = ButtonKind::Toggle { on };
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx);
        let colours = &theme.colours;
        // The tests find a button by its id.
        let selector = self.id.to_string();
        let mut button = div()
            .id(self.id)
            .debug_selector(move || selector)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .text_size(T_M)
            .rounded(theme.radius_m)
            .child(self.label);

        button = match self.kind {
            ButtonKind::Plain => button
                .px(E_4)
                .py(E_2)
                .border_1()
                .border_color(colours.border_strong)
                .bg(colours.surface_raised)
                .text_color(colours.text),
            ButtonKind::Primary => button
                .px(E_4)
                .py(E_2)
                .border_1()
                .border_color(colours.command_accent)
                .bg(colours.command_accent)
                .text_color(colours.on_accent)
                .font_weight(FontWeight::SEMIBOLD),
            ButtonKind::Link => button.text_color(colours.accent),
            ButtonKind::Toggle { on } => button
                .px(E_4)
                .py(E_2)
                .border_1()
                .border_color(if on {
                    colours.command_accent
                } else {
                    colours.border
                })
                .bg(if on {
                    colours.surface_selected
                } else {
                    colours.surface
                })
                .text_color(colours.text),
        };

        if self.disabled {
            return button.opacity(0.5);
        }
        let hover_accent = colours.accent_hover;
        let hover_command = colours.command_accent_hover;
        let hover_surface = colours.surface_accent;
        button = match self.kind {
            ButtonKind::Plain | ButtonKind::Toggle { .. } => {
                button.hover(move |style| style.bg(hover_surface))
            }
            ButtonKind::Primary => {
                button.hover(move |style| style.bg(hover_command).border_color(hover_command))
            }
            ButtonKind::Link => button.hover(move |style| style.text_color(hover_accent)),
        };
        button = button.cursor_pointer();
        match self.on_click {
            Some(handler) => button.on_click(handler),
            None => button,
        }
    }
}

/// A box that is marked or not, with its label beside it.
pub fn checkbox(
    id: impl Into<ElementId>,
    checked: bool,
    label: impl Into<SharedString>,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let theme = theme(cx);
    let colours = &theme.colours;
    let label: SharedString = label.into();
    let id: ElementId = id.into();
    let selector = id.to_string();
    div()
        .id(id)
        .debug_selector(move || selector)
        .flex()
        .flex_none()
        .items_center()
        .gap(E_2)
        .cursor_pointer()
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(16.))
                .rounded(theme.radius_s)
                .border_1()
                .border_color(if checked {
                    colours.command_accent
                } else {
                    colours.border_strong
                })
                .bg(if checked {
                    colours.command_accent
                } else {
                    colours.surface_raised
                })
                // The mark is a box inside the box and not a glyph: a font of
                // a skin can lack the tick, and a box is always there.
                .when(checked, |outer| {
                    outer.child(div().size(px(6.)).rounded(px(1.)).bg(colours.on_accent))
                }),
        )
        .when(!label.is_empty(), |row| {
            row.child(div().text_size(T_M).text_color(colours.text).child(label))
        })
        .on_click(on_click)
}

/// The small label above a title: where you are.
pub fn kicker(text: impl Into<SharedString>, cx: &App) -> Div {
    let theme = theme(cx);
    div()
        .text_size(T_XS)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.colours.archive_accent_strong)
        .child(text.into().to_uppercase())
}

/// The title of a page.
pub fn title(text: impl Into<SharedString>, cx: &App) -> Div {
    let theme = theme(cx);
    div()
        .font_family(theme.font_display.clone())
        .text_size(T_XL)
        .font_weight(FontWeight::BOLD)
        .text_color(theme.colours.text)
        .child(text.into())
}

/// The title of a section inside a page or a panel.
pub fn heading(text: impl Into<SharedString>, cx: &App) -> Div {
    let theme = theme(cx);
    div()
        .font_family(theme.font_display.clone())
        .text_size(T_L)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.colours.text)
        .child(text.into())
}

/// Text that explains and does not ask for attention.
pub fn hint(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_size(T_S)
        .text_color(theme(cx).colours.text_muted)
        .child(text.into())
}

/// The name of a field, above the field.
pub fn field_label(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_size(T_S)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme(cx).colours.text)
        .child(text.into())
}

/// A message that something failed.
pub fn error_text(text: impl Into<SharedString>, cx: &App) -> Div {
    let theme = theme(cx);
    div()
        .px(E_4)
        .py(E_3)
        .rounded(theme.radius_m)
        .bg(theme.colours.surface_error)
        .text_size(T_M)
        .text_color(theme.colours.error)
        .child(text.into())
}

/// A small mark on a row: a store, a status, "On Luna".
pub fn badge(text: impl Into<SharedString>, cx: &App) -> Div {
    let theme = theme(cx);
    div()
        .flex_none()
        .px(E_2)
        .py(px(1.))
        .rounded(theme.radius_s)
        .border_1()
        .border_color(theme.colours.border)
        .bg(theme.colours.surface_sunken)
        .text_size(T_XS)
        .text_color(theme.colours.text_muted)
        .child(text.into())
}

/// A raised surface with a border: the frame of a card or a panel.
pub fn card(cx: &App) -> Div {
    let theme = theme(cx);
    div()
        .flex()
        .flex_col()
        .gap(E_4)
        .p(E_5)
        .rounded(theme.radius_l)
        .border_1()
        .border_color(theme.colours.border)
        .bg(theme.colours.surface)
}

/// Something on top of all of the window, with the rest behind a scrim.
///
/// A click on the scrim runs `on_close`, and a click inside the content does
/// not reach the scrim. The screen that opens a modal also closes it on
/// Escape, with an action of its own.
///
/// The modal is **not** deferred: it is the last child of its screen, and the
/// screen is the last thing that the window draws, thus it is already on top.
/// A list of choices inside it (`Select`) is deferred, and GPUI 0.2.2 cannot
/// defer a draw inside a deferred draw: it panics with "cannot call
/// defer_draw during deferred drawing". See
/// `docs/ui/only-a-list-that-opens-is-deferred.md`.
pub fn modal(
    id: impl Into<ElementId>,
    content: impl IntoElement,
    cx: &App,
    on_close: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let scrim = theme(cx).colours.scrim;
    div()
        .id(id.into())
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .p(E_6)
        .bg(scrim)
        .occlude()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            on_close(window, cx);
        })
        .child(
            div()
                .flex()
                .flex_col()
                .max_h_full()
                .occlude()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(content),
        )
        .into_any_element()
}

/// A row of controls with the standard gap.
pub fn row() -> Div {
    div().flex().items_center().gap(E_3)
}

/// A column with the standard gap.
pub fn column() -> Div {
    div().flex().flex_col().gap(E_3)
}

/// The space that a narrow gap takes. For screens that build their own rows.
pub const GAP_TIGHT: gpui::Pixels = E_1;
