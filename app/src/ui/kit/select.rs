//! A list of choices that opens under its button: what a `<select>` was.

use gpui::{
    App, Context, Corner, EventEmitter, MouseButton, SharedString, Window, anchored, deferred, div,
    prelude::*, px,
};

use crate::ui::theme::{E_1, E_2, E_3, T_M, T_XS, theme};

/// One choice: the value that the screen reads, and the text that the user
/// reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectOption {
    pub value: SharedString,
    pub label: SharedString,
    /// The title of the group that the choice starts, if it starts one.
    pub group: Option<SharedString>,
}

impl SelectOption {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            group: None,
        }
    }

    /// Puts a group title above this choice.
    pub fn starts_group(mut self, title: impl Into<SharedString>) -> Self {
        self.group = Some(title.into());
        self
    }
}

/// What a list of choices tells the screen that owns it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SelectEvent {
    /// The user selected a different value.
    Changed(SharedString),
}

pub struct Select {
    options: Vec<SelectOption>,
    selected: SharedString,
    open: bool,
    disabled: bool,
    /// The name that a test finds the button, the list and each choice by.
    name: &'static str,
}

impl EventEmitter<SelectEvent> for Select {}

impl Select {
    pub fn new(options: Vec<SelectOption>, selected: impl Into<SharedString>) -> Self {
        Self {
            options,
            selected: selected.into(),
            open: false,
            disabled: false,
            name: "select",
        }
    }

    /// Names the list for the tests: the button is `<name>-trigger`, the list
    /// `<name>-list` and each choice `<name>-option-<value>`.
    pub fn named(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    /// The text of each choice, in its order.
    pub fn labels(&self) -> Vec<SharedString> {
        self.options
            .iter()
            .map(|option| option.label.clone())
            .collect()
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn value(&self) -> &SharedString {
        &self.selected
    }

    /// Selects a value from the code. It does not emit an event: the screen
    /// that calls this already knows.
    pub fn set_value(&mut self, value: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.selected = value.into();
        cx.notify();
    }

    /// Replaces the choices, and keeps the selected value if it is still one
    /// of them.
    pub fn set_options(&mut self, options: Vec<SelectOption>, cx: &mut Context<Self>) {
        self.options = options;
        cx.notify();
    }

    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        if self.disabled != disabled {
            self.disabled = disabled;
            self.open = false;
            cx.notify();
        }
    }

    fn label(&self) -> SharedString {
        self.options
            .iter()
            .find(|option| option.value == self.selected)
            .map(|option| option.label.clone())
            .unwrap_or_else(|| self.selected.clone())
    }

    fn choose(&mut self, value: SharedString, cx: &mut Context<Self>) {
        self.open = false;
        if self.selected != value {
            self.selected = value.clone();
            cx.emit(SelectEvent::Changed(value));
        }
        cx.notify();
    }
}

impl Render for Select {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme(cx).clone();
        let colours = theme.colours.clone();

        let name = self.name;
        let trigger = div()
            .id("select-trigger")
            .debug_selector(move || format!("{name}-trigger"))
            .flex()
            .items_center()
            .justify_between()
            .gap(E_3)
            .min_w(px(96.))
            .px(E_3)
            .py(px(5.))
            .rounded(theme.radius_s)
            .border_1()
            .border_color(if self.open {
                colours.focus
            } else {
                colours.border_strong
            })
            .bg(colours.surface_raised)
            .text_size(T_M)
            .text_color(colours.text)
            .child(self.label())
            .child(
                div()
                    .text_size(T_XS)
                    .text_color(colours.text_muted)
                    .child("▼"),
            );
        let trigger = if self.disabled {
            trigger.opacity(0.5)
        } else {
            trigger
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.open = !this.open;
                    cx.notify();
                }))
        };

        let mut root = div().flex().flex_col().flex_none().child(trigger);
        if self.open {
            let mut list = div()
                .id("select-list")
                .debug_selector(move || format!("{name}-list"))
                .flex()
                .flex_col()
                .min_w(px(160.))
                .max_h(px(320.))
                .overflow_y_scroll()
                .mt(E_1)
                .py(E_1)
                .rounded(theme.radius_m)
                .border_1()
                .border_color(colours.border_strong)
                .bg(colours.surface_raised)
                .occlude()
                .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                    this.open = false;
                    cx.notify();
                }));
            for (index, option) in self.options.iter().enumerate() {
                if let Some(group) = &option.group {
                    list = list.child(
                        div()
                            .px(E_3)
                            .pt(E_2)
                            .text_size(T_XS)
                            .text_color(colours.text_muted)
                            .child(group.to_uppercase()),
                    );
                }
                let value = option.value.clone();
                let selected = option.value == self.selected;
                let hover = colours.surface_accent;
                list = list.child(
                    div()
                        .id(("select-option", index))
                        .debug_selector({
                            let value = value.clone();
                            move || format!("{name}-option-{value}")
                        })
                        .px(E_3)
                        .py(E_1)
                        .text_size(T_M)
                        .text_color(colours.text)
                        .when(selected, |row| row.bg(colours.surface_selected))
                        .hover(move |style| style.bg(hover))
                        .cursor_pointer()
                        .child(option.label.clone())
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.choose(value.clone(), cx);
                            }),
                        ),
                );
            }
            root = root.child(
                deferred(
                    anchored()
                        .anchor(Corner::TopLeft)
                        .snap_to_window_with_margin(px(8.))
                        .child(list),
                )
                .with_priority(2),
            );
        }
        root
    }
}

/// Makes the choices from pairs of value and label.
pub fn options<V, L>(pairs: impl IntoIterator<Item = (V, L)>) -> Vec<SelectOption>
where
    V: Into<SharedString>,
    L: Into<SharedString>,
{
    pairs
        .into_iter()
        .map(|(value, label)| SelectOption::new(value, label))
        .collect()
}

/// The choices of a filter, as an entity. A short form for the screens.
pub fn new_select(
    cx: &mut App,
    options: Vec<SelectOption>,
    selected: impl Into<SharedString>,
) -> gpui::Entity<Select> {
    let selected = selected.into();
    cx.new(|_| Select::new(options, selected))
}

#[cfg(test)]
mod tests {
    use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};

    use super::*;
    use crate::ui::kit::modal;
    use crate::ui::testing::{draw, init};

    /// A screen with a list of choices inside a modal, as Utilities and the
    /// form of a wish have.
    struct InModal {
        select: Entity<Select>,
    }

    impl Render for InModal {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .child(modal("test-modal", self.select.clone(), cx, |_, _| {}))
        }
    }

    #[gpui::test]
    fn a_list_of_choices_opens_inside_a_modal(cx: &mut TestAppContext) {
        let _dir = init(cx);
        let window = cx.add_window(|_, cx| InModal {
            select: cx.new(|_| {
                Select::new(options([("light", "Light"), ("dark", "Dark")]), "light").named("theme")
            }),
        });
        draw(cx, window.into());
        let select = window
            .read_with(cx, |view, _| view.select.clone())
            .expect("the window");

        let mut vcx = VisualTestContext::from_window(window.into(), cx);
        let trigger = vcx.debug_bounds("theme-trigger").expect("the button");
        vcx.simulate_click(trigger.center(), Modifiers::none());
        draw(&mut vcx, window.into());
        assert!(select.read_with(&vcx, |select, _| select.is_open()));

        let dark = vcx.debug_bounds("theme-option-dark").expect("the choice");
        vcx.simulate_click(dark.center(), Modifiers::none());
        draw(&mut vcx, window.into());
        select.read_with(&vcx, |select, _| {
            assert!(!select.is_open());
            assert_eq!(select.value(), "dark");
        });
    }
}
