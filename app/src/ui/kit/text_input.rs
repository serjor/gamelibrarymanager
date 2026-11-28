//! A text field. GPUI gives the pieces — the input handler, the shaped text —
//! and no field, thus the field is here.
//!
//! It starts from `examples/input.rs` of GPUI 0.2.2 (Apache License 2.0,
//! Copyright Zed Industries, Inc.): see `NOTICE`.
//!
//! One type for the three uses: one line, one line that hides what you type
//! (a key or a passphrase), and more than one line (the notes of a game).

use std::ops::Range;

use gpui::{
    App, Bounds, ClipboardItem, Context, CursorStyle, ElementId, ElementInputHandler, Entity,
    EntityInputHandler, EventEmitter, FocusHandle, Focusable, GlobalElementId, KeyBinding,
    LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point,
    SharedString, Style, TextAlign, TextRun, UTF16Selection, UnderlineStyle, Window, WrappedLine,
    actions, div, fill, point, prelude::*, px, relative, size,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::ui::theme::{E_3, T_M, theme};

actions!(
    text_input,
    [
        Backspace,
        Delete,
        Left,
        Right,
        Up,
        Down,
        SelectLeft,
        SelectRight,
        SelectAll,
        Home,
        End,
        Paste,
        Cut,
        Copy,
        Enter,
    ]
);

/// The keys of a field. They apply only while a field has the focus.
pub fn bind_keys(cx: &mut App) {
    let context = Some("TextInput");
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, context),
        KeyBinding::new("delete", Delete, context),
        KeyBinding::new("left", Left, context),
        KeyBinding::new("right", Right, context),
        KeyBinding::new("up", Up, context),
        KeyBinding::new("down", Down, context),
        KeyBinding::new("shift-left", SelectLeft, context),
        KeyBinding::new("shift-right", SelectRight, context),
        KeyBinding::new("secondary-a", SelectAll, context),
        KeyBinding::new("secondary-v", Paste, context),
        KeyBinding::new("secondary-c", Copy, context),
        KeyBinding::new("secondary-x", Cut, context),
        KeyBinding::new("home", Home, context),
        KeyBinding::new("end", End, context),
        KeyBinding::new("enter", Enter, context),
    ]);
}

/// What a field tells the screen that owns it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputEvent {
    /// The text changed.
    Changed,
    /// Enter, in a field of one line.
    Submitted,
    /// The up arrow, in a field of one line. There is no line to go up to, and
    /// the screen can move in a list under the field.
    Up,
    /// The down arrow, in a field of one line.
    Down,
}

/// What stands in place of each character of a hidden field.
const MASK: &str = "•";

/// One paragraph of the shaped text: where it starts in the text, in bytes,
/// and how far down it is drawn.
struct ShapedParagraph {
    start: usize,
    top: Pixels,
    line: WrappedLine,
}

pub struct TextInput {
    focus_handle: FocusHandle,
    content: String,
    placeholder: SharedString,
    masked: bool,
    multiline: bool,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    last_layout: Vec<ShapedParagraph>,
    last_bounds: Option<Bounds<Pixels>>,
    last_line_height: Pixels,
    is_selecting: bool,
    /// The name that a test finds the field by.
    name: &'static str,
}

impl EventEmitter<InputEvent> for TextInput {}

impl TextInput {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle().tab_stop(true),
            content: String::new(),
            placeholder: SharedString::default(),
            masked: false,
            multiline: false,
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            last_layout: Vec::new(),
            last_bounds: None,
            last_line_height: px(20.),
            is_selecting: false,
            name: "text-input",
        }
    }

    /// Names the field for the tests: it is found as `<name>`.
    pub fn named(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Changes the text that the empty field shows, and keeps what the user
    /// wrote: for a change of language.
    pub fn set_placeholder(
        &mut self,
        placeholder: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.placeholder = placeholder.into();
        cx.notify();
    }

    /// Shows a mark in place of each character: for a key or a passphrase.
    pub fn masked(mut self) -> Self {
        self.masked = true;
        self
    }

    /// Lets the text have more than one line, and Enter writes a new line.
    pub fn multiline(mut self) -> Self {
        self.multiline = true;
        self
    }

    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.content = text.into();
        self.selected_range = self.content.len()..self.content.len();
        self
    }

    pub fn text(&self) -> &str {
        &self.content
    }

    /// Replaces all of the text. It does not emit [`InputEvent::Changed`]:
    /// the screen that calls this already knows.
    pub fn set_text(&mut self, text: impl Into<String>, cx: &mut Context<Self>) {
        self.content = text.into();
        self.selected_range = self.content.len()..self.content.len();
        self.selection_reversed = false;
        self.marked_range = None;
        cx.notify();
    }

    fn left(&mut self, _: &Left, _: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.previous_boundary(self.cursor_offset()), cx);
        } else {
            self.move_to(self.selected_range.start, cx)
        }
    }

    fn right(&mut self, _: &Right, _: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.next_boundary(self.selected_range.end), cx);
        } else {
            self.move_to(self.selected_range.end, cx)
        }
    }

    fn up(&mut self, _: &Up, _: &mut Window, cx: &mut Context<Self>) {
        if self.multiline {
            self.move_vertically(-1., cx);
        } else {
            cx.emit(InputEvent::Up);
        }
    }

    fn down(&mut self, _: &Down, _: &mut Window, cx: &mut Context<Self>) {
        if self.multiline {
            self.move_vertically(1., cx);
        } else {
            cx.emit(InputEvent::Down);
        }
    }

    /// One line up or down, at the same distance from the left edge.
    fn move_vertically(&mut self, direction: f32, cx: &mut Context<Self>) {
        if !self.multiline {
            return;
        }
        let Some(position) = self.position_for_offset(self.cursor_offset()) else {
            return;
        };
        let target = point(
            position.x,
            position.y + self.last_line_height * direction + self.last_line_height / 2.,
        );
        if target.y < px(0.) {
            self.move_to(0, cx);
        } else {
            self.move_to(self.offset_for_position(target), cx);
        }
    }

    fn select_left(&mut self, _: &SelectLeft, _: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.previous_boundary(self.cursor_offset()), cx);
    }

    fn select_right(&mut self, _: &SelectRight, _: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.next_boundary(self.cursor_offset()), cx);
    }

    fn select_all(&mut self, _: &SelectAll, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, cx);
        self.select_to(self.content.len(), cx)
    }

    fn home(&mut self, _: &Home, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, cx);
    }

    fn end(&mut self, _: &End, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.content.len(), cx);
    }

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.select_to(self.previous_boundary(self.cursor_offset()), cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.select_to(self.next_boundary(self.cursor_offset()), cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn enter(&mut self, _: &Enter, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline {
            self.replace_text_in_range(None, "\n", window, cx);
        } else {
            cx.emit(InputEvent::Submitted);
        }
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus_handle);
        self.is_selecting = true;
        let offset = self.offset_for_window_position(event.position);
        if event.modifiers.shift {
            self.select_to(offset, cx);
        } else {
            self.move_to(offset, cx)
        }
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        self.is_selecting = false;
    }

    fn on_mouse_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.is_selecting {
            self.select_to(self.offset_for_window_position(event.position), cx);
        }
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let text = if self.multiline {
                text.replace("\r\n", "\n")
            } else {
                text.replace(['\n', '\r'], " ")
            };
            self.replace_text_in_range(None, &text, window, cx);
        }
    }

    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        // What a hidden field holds does not go to the clipboard.
        if !self.selected_range.is_empty() && !self.masked {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
        }
    }

    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() && !self.masked {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
            self.replace_text_in_range(None, "", window, cx)
        }
    }

    fn move_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        self.selected_range = offset..offset;
        self.selection_reversed = false;
        cx.notify()
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn select_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        if self.selection_reversed {
            self.selected_range.start = offset
        } else {
            self.selected_range.end = offset
        };
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        cx.notify()
    }

    /// The text as the field draws it: the text itself, or one mark for each
    /// character.
    fn display_text(&self) -> String {
        if self.masked {
            MASK.repeat(self.content.chars().count())
        } else {
            self.content.clone()
        }
    }

    /// An offset in the text as an offset in the drawn text.
    fn display_offset(&self, offset: usize) -> usize {
        if self.masked {
            self.content[..offset].chars().count() * MASK.len()
        } else {
            offset
        }
    }

    /// An offset in the drawn text as an offset in the text.
    fn content_offset(&self, offset: usize) -> usize {
        if self.masked {
            self.content
                .char_indices()
                .nth(offset / MASK.len())
                .map_or(self.content.len(), |(index, _)| index)
        } else {
            offset.min(self.content.len())
        }
    }

    /// Where an offset is drawn, from the top left corner of the text.
    fn position_for_offset(&self, offset: usize) -> Option<Point<Pixels>> {
        let display = self.display_offset(offset);
        let paragraph = self
            .last_layout
            .iter()
            .rev()
            .find(|paragraph| paragraph.start <= display)?;
        let position = paragraph
            .line
            .position_for_index(display - paragraph.start, self.last_line_height)?;
        Some(point(position.x, position.y + paragraph.top))
    }

    /// The offset nearest to a position, from the top left corner of the text.
    fn offset_for_position(&self, position: Point<Pixels>) -> usize {
        let Some(paragraph) = self
            .last_layout
            .iter()
            .rev()
            .find(|paragraph| paragraph.top <= position.y)
            .or(self.last_layout.first())
        else {
            return 0;
        };
        let local = point(position.x, (position.y - paragraph.top).max(px(0.)));
        let index = match paragraph
            .line
            .closest_index_for_position(local, self.last_line_height)
        {
            Ok(index) | Err(index) => index,
        };
        self.content_offset(paragraph.start + index)
    }

    fn offset_for_window_position(&self, position: Point<Pixels>) -> usize {
        let Some(bounds) = self.last_bounds else {
            return 0;
        };
        self.offset_for_position(point(position.x - bounds.left(), position.y - bounds.top()))
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        let mut utf8_offset = 0;
        let mut utf16_count = 0;
        for ch in self.content.chars() {
            if utf16_count >= offset {
                break;
            }
            utf16_count += ch.len_utf16();
            utf8_offset += ch.len_utf8();
        }
        utf8_offset
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        let mut utf16_offset = 0;
        let mut utf8_count = 0;
        for ch in self.content.chars() {
            if utf8_count >= offset {
                break;
            }
            utf8_count += ch.len_utf8();
            utf16_offset += ch.len_utf16();
        }
        utf16_offset
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range_utf16.start)..self.offset_from_utf16(range_utf16.end)
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .rev()
            .find_map(|(idx, _)| (idx < offset).then_some(idx))
            .unwrap_or(0)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .find_map(|(idx, _)| (idx > offset).then_some(idx))
            .unwrap_or(self.content.len())
    }
}

impl EntityInputHandler for TextInput {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {
        self.marked_range = None;
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());

        self.content.replace_range(range.clone(), new_text);
        self.selected_range = range.start + new_text.len()..range.start + new_text.len();
        self.selection_reversed = false;
        self.marked_range.take();
        cx.emit(InputEvent::Changed);
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());

        self.content.replace_range(range.clone(), new_text);
        if !new_text.is_empty() {
            self.marked_range = Some(range.start..range.start + new_text.len());
        } else {
            self.marked_range = None;
        }
        self.selected_range = new_selected_range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .map(|new_range| new_range.start + range.start..new_range.end + range.end)
            .unwrap_or_else(|| range.start + new_text.len()..range.start + new_text.len());
        cx.emit(InputEvent::Changed);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let range = self.range_from_utf16(&range_utf16);
        let start = self.position_for_offset(range.start)?;
        let end = self.position_for_offset(range.end)?;
        Some(Bounds::from_corners(
            point(bounds.left() + start.x, bounds.top() + start.y),
            point(
                bounds.left() + end.x,
                bounds.top() + end.y + self.last_line_height,
            ),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let offset = self.offset_for_window_position(point);
        Some(self.offset_to_utf16(offset))
    }
}

/// The element that shapes and paints the text of a field.
struct TextElement {
    input: Entity<TextInput>,
}

struct PrepaintState {
    paragraphs: Vec<ShapedParagraph>,
    cursor: Option<gpui::PaintQuad>,
    selection: Vec<gpui::PaintQuad>,
    /// How far the text of a field of one line moves to the left, so that the
    /// cursor stays inside the field.
    shift: Pixels,
}

impl IntoElement for TextElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

/// Shapes the text, one `WrappedLine` for each paragraph.
fn shape(
    text: &str,
    runs: &[TextRun],
    font_size: Pixels,
    wrap_width: Option<Pixels>,
    line_height: Pixels,
    window: &mut Window,
) -> Vec<ShapedParagraph> {
    let lines = window
        .text_system()
        .shape_text(text.to_owned().into(), font_size, runs, wrap_width, None)
        .unwrap_or_default();
    let mut paragraphs = Vec::with_capacity(lines.len());
    let mut start = 0;
    let mut top = px(0.);
    for line in lines {
        let len = line.len();
        let height = line.size(line_height).height;
        paragraphs.push(ShapedParagraph { start, top, line });
        // One more for the new line that ends the paragraph.
        start += len + 1;
        top += height;
    }
    paragraphs
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        let line_height = window.line_height();
        let input = self.input.read(cx);
        if !input.multiline {
            style.size.height = line_height.into();
            return (window.request_layout(style, [], cx), ());
        }

        // The height of a field of more than one line comes from its text at
        // the width that the layout gives, and it is never less than four
        // lines: an empty field must look like a place to write.
        let text = input.display_text();
        let text_style = window.text_style();
        let font_size = text_style.font_size.to_pixels(window.rem_size());
        let run = TextRun {
            len: text.len(),
            font: text_style.font(),
            color: text_style.color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let layout = window.request_measured_layout(style, move |known, available, window, _| {
            let width = known.width.or(match available.width {
                gpui::AvailableSpace::Definite(width) => Some(width),
                _ => None,
            });
            let paragraphs = shape(
                &text,
                std::slice::from_ref(&run),
                font_size,
                width,
                line_height,
                window,
            );
            let height = paragraphs
                .last()
                .map_or(px(0.), |last| last.top + last.line.size(line_height).height);
            size(width.unwrap_or(px(0.)), height.max(line_height * 4.))
        });
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let colours = theme(cx).colours.clone();
        let input = self.input.read(cx);
        let selected = input.display_offset(input.selected_range.start)
            ..input.display_offset(input.selected_range.end);
        let cursor = input.display_offset(input.cursor_offset());
        let marked = input
            .marked_range
            .as_ref()
            .map(|range| input.display_offset(range.start)..input.display_offset(range.end));
        let style = window.text_style();
        let line_height = window.line_height();

        let empty = input.content.is_empty();
        let (text, colour) = if empty {
            (input.placeholder.to_string(), colours.text_muted.into())
        } else {
            (input.display_text(), style.color)
        };

        let run = TextRun {
            len: text.len(),
            font: style.font(),
            color: colour,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let runs: Vec<TextRun> = match marked.filter(|_| !empty) {
            Some(marked) => vec![
                TextRun {
                    len: marked.start,
                    ..run.clone()
                },
                TextRun {
                    len: marked.end - marked.start,
                    underline: Some(UnderlineStyle {
                        color: Some(run.color),
                        thickness: px(1.0),
                        wavy: false,
                    }),
                    ..run.clone()
                },
                TextRun {
                    len: text.len() - marked.end,
                    ..run
                },
            ]
            .into_iter()
            .filter(|run| run.len > 0)
            .collect(),
            None => vec![run],
        };

        let font_size = style.font_size.to_pixels(window.rem_size());
        let wrap_width = input.multiline.then_some(bounds.size.width);
        let paragraphs = shape(&text, &runs, font_size, wrap_width, line_height, window);

        // With the placeholder on screen the cursor is at the start.
        let position = |offset: usize| -> Point<Pixels> {
            if empty {
                return point(px(0.), px(0.));
            }
            paragraphs
                .iter()
                .rev()
                .find(|paragraph| paragraph.start <= offset)
                .and_then(|paragraph| {
                    paragraph
                        .line
                        .position_for_index(offset - paragraph.start, line_height)
                        .map(|p| point(p.x, p.y + paragraph.top))
                })
                .unwrap_or(point(px(0.), px(0.)))
        };

        let cursor_position = position(cursor);
        let shift = if input.multiline {
            px(0.)
        } else {
            (cursor_position.x - bounds.size.width + px(2.)).max(px(0.))
        };
        let origin = point(bounds.left() - shift, bounds.top());

        let mut selection = Vec::new();
        if !selected.is_empty() && !empty {
            // One rectangle for each visual line that the selection touches.
            let start = position(selected.start);
            let end = position(selected.end);
            if start.y == end.y {
                selection.push(fill(
                    Bounds::from_corners(
                        point(origin.x + start.x, origin.y + start.y),
                        point(origin.x + end.x, origin.y + end.y + line_height),
                    ),
                    colours.surface_selected,
                ));
            } else {
                selection.push(fill(
                    Bounds::from_corners(
                        point(origin.x + start.x, origin.y + start.y),
                        point(bounds.right(), origin.y + start.y + line_height),
                    ),
                    colours.surface_selected,
                ));
                if end.y - start.y > line_height {
                    selection.push(fill(
                        Bounds::from_corners(
                            point(origin.x, origin.y + start.y + line_height),
                            point(bounds.right(), origin.y + end.y),
                        ),
                        colours.surface_selected,
                    ));
                }
                selection.push(fill(
                    Bounds::from_corners(
                        point(origin.x, origin.y + end.y),
                        point(origin.x + end.x, origin.y + end.y + line_height),
                    ),
                    colours.surface_selected,
                ));
            }
        }
        let cursor = selected.is_empty().then(|| {
            fill(
                Bounds::new(
                    point(origin.x + cursor_position.x, origin.y + cursor_position.y),
                    size(px(1.5), line_height),
                ),
                colours.text,
            )
        });

        PrepaintState {
            paragraphs,
            cursor,
            selection,
            shift,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.input.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );
        let line_height = window.line_height();
        let paragraphs = std::mem::take(&mut prepaint.paragraphs);
        let shift = prepaint.shift;

        window.with_content_mask(Some(gpui::ContentMask { bounds }), |window| {
            for quad in prepaint.selection.drain(..) {
                window.paint_quad(quad);
            }
            for paragraph in &paragraphs {
                let origin = point(bounds.left() - shift, bounds.top() + paragraph.top);
                let _ =
                    paragraph
                        .line
                        .paint(origin, line_height, TextAlign::Left, None, window, cx);
            }
            if focus_handle.is_focused(window)
                && let Some(cursor) = prepaint.cursor.take()
            {
                window.paint_quad(cursor);
            }
        });

        let empty = self.input.read(cx).content.is_empty();
        self.input.update(cx, |input, _cx| {
            // The shaped placeholder is not the text: with it, an offset of
            // the mouse would point into words that are not there.
            input.last_layout = if empty { Vec::new() } else { paragraphs };
            input.last_bounds = Some(Bounds::new(
                point(bounds.left() - shift, bounds.top()),
                bounds.size,
            ));
            input.last_line_height = line_height;
        });
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme(cx).clone();
        let focused = self.focus_handle.is_focused(window);
        let name = self.name;
        div()
            .debug_selector(move || name.to_owned())
            .flex()
            .w_full()
            .key_context("TextInput")
            .track_focus(&self.focus_handle)
            .cursor(CursorStyle::IBeam)
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::up))
            .on_action(cx.listener(Self::down))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::enter))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::copy))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .px(E_3)
            .py(px(5.))
            .rounded(theme.radius_s)
            .border_1()
            .border_color(if focused {
                theme.colours.focus
            } else {
                theme.colours.border_strong
            })
            .bg(theme.colours.surface_raised)
            .text_color(theme.colours.text)
            .text_size(T_M)
            .line_height(px(20.))
            .child(TextElement { input: cx.entity() })
    }
}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui::{TestAppContext, VisualTestContext};

    use super::*;
    use crate::ui::testing::{draw, init};

    fn field(
        multiline: bool,
        cx: &mut TestAppContext,
    ) -> (
        gpui::WindowHandle<TextInput>,
        Entity<TextInput>,
        Rc<RefCell<Vec<InputEvent>>>,
    ) {
        cx.update(bind_keys);
        let window = cx.add_window(|_, cx| {
            let input = TextInput::new(cx).with_text("one\ntwo");
            if multiline { input.multiline() } else { input }
        });
        let input = window.root(cx).expect("the field");
        let events = Rc::new(RefCell::new(Vec::new()));
        let seen = events.clone();
        cx.update(|cx| {
            cx.subscribe(&input, move |_, event: &InputEvent, _| {
                seen.borrow_mut().push(event.clone())
            })
            .detach();
        });
        window
            .update(cx, |input, window, cx| {
                window.focus(&input.focus_handle(cx))
            })
            .expect("the window");
        draw(cx, window.into());
        (window, input, events)
    }

    #[gpui::test]
    fn a_field_of_one_line_sends_up_and_down(cx: &mut TestAppContext) {
        let _dir = init(cx);
        let (window, input, events) = field(false, cx);
        let before = input.read_with(cx, |input, _| input.cursor_offset());

        let mut vcx = VisualTestContext::from_window(window.into(), cx);
        vcx.simulate_keystrokes("down up");

        assert_eq!(*events.borrow(), [InputEvent::Down, InputEvent::Up]);
        // The cursor does not move: there is no line to move to.
        assert_eq!(
            input.read_with(&vcx, |input, _| input.cursor_offset()),
            before
        );
    }

    #[gpui::test]
    fn a_field_of_lines_moves_the_cursor_and_sends_nothing(cx: &mut TestAppContext) {
        let _dir = init(cx);
        let (window, input, events) = field(true, cx);
        let at_end = input.read_with(cx, |input, _| input.cursor_offset());

        let mut vcx = VisualTestContext::from_window(window.into(), cx);
        vcx.simulate_keystrokes("up");

        assert!(events.borrow().is_empty());
        assert!(input.read_with(&vcx, |input, _| input.cursor_offset()) < at_end);
    }
}
