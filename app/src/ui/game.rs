//! The pieces of a game that more than one screen draws: its art, and the
//! marks that say where you can play it with no purchase.

use gpui::{
    AnyElement, App, Div, ElementId, Entity, FontWeight, ObjectFit, SharedString, div, img,
    prelude::*,
};
use storage::repositories::LibraryRow;

use crate::ui::artwork::{Art, art};
use crate::ui::data::Data;
use crate::ui::links;
use crate::ui::theme::{E_2, T_L, T_XS, theme};
use crate::view::artwork::{Artwork, ArtworkPattern, ArtworkSurface, artwork, monogram};

/// The art of a game, which fills the box that the caller gives it.
///
/// The portrait surface shows the cover of IGDB and the wide surface shows the
/// header of the store. A record with no image — or with an image that did
/// not load — shows the first letters of its title on one of four patterns,
/// and the title decides the pattern: the same game has the same colour on
/// each screen.
pub fn game_art(row: &LibraryRow, surface: ArtworkSurface, cx: &mut App) -> Div {
    let frame = div().size_full().overflow_hidden();
    let source = match artwork(row, surface) {
        Artwork::Image(url) => Some(url.to_owned()),
        Artwork::Fallback { .. } => None,
    };
    match source.map(|url| art(&url, cx)) {
        Some(Art::Ready(image)) => frame.child(img(image).size_full().object_fit(ObjectFit::Cover)),
        Some(Art::Loading) => frame.bg(theme(cx).colours.placeholder),
        Some(Art::Failed) | None => {
            let theme = theme(cx);
            let colours = &theme.colours;
            let pattern = match crate::view::artwork::artwork_variant(&row.title) {
                ArtworkPattern::A => colours.art_pattern_a,
                ArtworkPattern::B => colours.art_pattern_b,
                ArtworkPattern::C => colours.art_pattern_c,
                ArtworkPattern::D => colours.art_pattern_d,
            };
            frame
                .flex()
                .items_center()
                .justify_center()
                .bg(pattern)
                .child(
                    div()
                        .font_family(theme.font_display.clone())
                        .font_weight(FontWeight::BOLD)
                        .text_size(T_L)
                        .text_color(colours.text)
                        .child(monogram(&row.title)),
                )
        }
    }
}

/// A mark that opens a page: the text, and the address behind it.
fn mark(
    id: impl Into<ElementId>,
    label: SharedString,
    url: String,
    data: &Entity<Data>,
    cx: &App,
) -> AnyElement {
    let theme = theme(cx);
    let colours = &theme.colours;
    let hover = colours.archive_accent_strong;
    let data = data.clone();
    div()
        .id(id.into())
        .flex_none()
        .px(E_2)
        .rounded(theme.radius_s)
        .border_1()
        .border_color(colours.archive_accent)
        .bg(colours.archive_surface)
        .text_size(T_XS)
        .text_color(colours.archive_accent_strong)
        .hover(move |style| style.border_color(hover))
        .cursor_pointer()
        .child(label)
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            if !links::open(&url, cx) {
                data.update(cx, |data, cx| {
                    data.set_error(
                        format!(
                            "Could not open {url}: it is not a page that the application opens"
                        ),
                        cx,
                    )
                });
            }
        })
        .into_any_element()
}

/// "On Luna": the game is in the catalogue that Prime includes, and the mark
/// opens its page there. `None` when Luna is off or the game is not in it.
pub fn luna_mark(
    id: impl Into<ElementId>,
    row: &LibraryRow,
    data: &Entity<Data>,
    cx: &App,
) -> Option<AnyElement> {
    let luna = row.luna.as_ref()?;
    Some(mark(id, "On Luna ↗".into(), luna.url.clone(), data, cx))
}

/// "Steam Family": a member of the family owns the game and can lend it, with
/// the names when Steam gave them. The mark opens the page of the game.
pub fn family_mark(
    id: impl Into<ElementId>,
    row: &LibraryRow,
    data: &Entity<Data>,
    cx: &App,
) -> Option<AnyElement> {
    let family = row.steam_family.as_ref()?;
    let owners = family.owners.join(", ");
    let label = if owners.is_empty() {
        "Steam Family ↗".to_owned()
    } else {
        format!("Steam Family · {owners} ↗")
    };
    Some(mark(id, label.into(), family.url.clone(), data, cx))
}
