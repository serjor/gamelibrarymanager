//! What you can do to the selection together.
//!
//! It is the reason that the library is a table: with four hundred records,
//! nobody marks thirty games as abandoned one at a time, and thus the status
//! stays empty.
//!
//! The bar does not know which view is below it: it receives the selection
//! and that is all.

use domain::PlayStatus;
use gpui::{AnyElement, Context, Entity, FontWeight, div, prelude::*};
use storage::repositories::LibraryRow;

use super::LibraryScreen;
use super::selection::Selection;
use crate::commands::{self, StateUpdate};
use crate::ui::backend;
use crate::ui::kit::{Button, Select, error_text};
use crate::ui::screens::game_detail::{status_from_key, status_options};
use crate::ui::theme::{E_1, E_3, E_4, T_M, T_S, T_XS, theme};

/// The state of the bar. It stays while the selection is empty, thus the
/// status that the user chose is still there at the next selection.
pub(super) struct Bulk {
    pub(super) status: Entity<Select>,
    pub(super) busy: bool,
    pub(super) error: Option<String>,
}

impl Bulk {
    pub(super) fn new(cx: &mut Context<LibraryScreen>) -> Self {
        Self {
            status: cx.new(|_| Select::new(status_options(), "").named("bulk-status")),
            busy: false,
            error: None,
        }
    }
}

/// What the batch writes: one change for each selected game in front of the
/// user.
///
/// `set_user_state` writes all of the row again, thus the rating and the
/// notes go back unchanged: without this, a bulk status would quietly delete
/// all of the text that the user wrote, which is exactly the only data that
/// this application knows about them and the store does not know.
pub(super) fn bulk_updates(
    rows: &[LibraryRow],
    visible: &[usize],
    selection: &Selection,
    status: Option<PlayStatus>,
) -> Vec<StateUpdate> {
    visible
        .iter()
        .filter_map(|&at| rows.get(at))
        .filter(|row| selection.contains(row.game_id))
        .map(|row| StateUpdate {
            game_id: row.game_id.as_uuid().to_string(),
            status,
            rating: row.rating,
            notes: row.notes.clone(),
        })
        .collect()
}

impl LibraryScreen {
    pub(super) fn apply_bulk(&mut self, cx: &mut Context<Self>) {
        if self.bulk.busy {
            return;
        }
        let status = status_from_key(self.bulk.status.read(cx).value());
        let updates = bulk_updates(
            &self.data.read(cx).rows,
            &self.visible,
            &self.selection,
            status,
        );
        self.bulk.busy = true;
        self.bulk.error = None;
        cx.notify();

        // One call and one transaction. Thirty games were thirty commands,
        // one after another, and a failure in the middle left half of the
        // selection written and the other half not.
        backend::run(
            cx,
            move |state| async move { commands::set_user_state_many(&state, updates).await },
            |this, result, cx| {
                this.bulk.busy = false;
                match result {
                    // The rows that the save gave back, one call for all of
                    // the selection, so that nobody asks for the library.
                    Ok(saved) => {
                        this.selection.clear();
                        this.data.update(cx, |data, cx| data.patch_rows(saved, cx));
                    }
                    Err(error) => this.bulk.error = Some(error.to_string()),
                }
                cx.notify();
            },
        );
    }

    /// At the bottom while the selection stays: if you must search for it,
    /// nobody uses it. With no selection there is no bar.
    pub(super) fn render_bulk(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.selection.is_empty() {
            return None;
        }
        let theme = theme(cx).clone();
        let colours = &theme.colours;
        let busy = self.bulk.busy;

        let selection = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(E_1)
            .child(
                div()
                    .debug_selector(|| "library-bulk-count".to_owned())
                    .text_size(T_M)
                    .font_weight(FontWeight::BOLD)
                    .text_color(colours.text)
                    .child(t!("library-bulk-selected", count = self.selection.len())),
            )
            .child(
                div()
                    .text_size(T_XS)
                    .text_color(colours.text_muted)
                    .child(t!("library-bulk-hint")),
            );

        let controls = div()
            .flex()
            .flex_wrap()
            .min_w_0()
            .items_center()
            .gap(E_3)
            .child(
                div()
                    .text_size(T_S)
                    .text_color(colours.text_muted)
                    .child(t!("library-bulk-mark-as")),
            )
            .child(self.bulk.status.clone())
            .child(
                Button::new(
                    "bulk-apply",
                    if busy {
                        t!("library-bulk-applying")
                    } else {
                        t!("library-bulk-apply")
                    },
                )
                .primary()
                .disabled(busy)
                .on_click(cx.listener(|this, _, _, cx| this.apply_bulk(cx))),
            )
            .child(
                Button::new("bulk-clear", t!("library-bulk-clear"))
                    .link()
                    .on_click(cx.listener(|this, _, _, cx| this.clear_selection(cx))),
            );

        Some(
            div()
                .debug_selector(|| "library-bulk".to_owned())
                .flex()
                .flex_none()
                .flex_wrap()
                .items_center()
                .gap(E_3)
                .mt(E_4)
                .px(E_4)
                .py(E_3)
                .rounded(theme.radius_m)
                .border_1()
                .border_color(colours.border)
                .bg(colours.surface_raised)
                .child(selection)
                .child(controls)
                .when_some(self.bulk.error.clone(), |bar, error| {
                    bar.child(div().w_full().child(error_text(error, cx)))
                })
                .into_any_element(),
        )
    }
}
