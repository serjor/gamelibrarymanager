# 🎯 One region scrolls, and it reaches the edges of the window

## 💡 Convention

The window is the frame. In each screen there is **exactly one** element that
scrolls the content of the screen — the list, the queue or "Today" — and that
element **reaches the two edges** of the workspace.

GPUI makes the first half easy: a window does not scroll, and an element
scrolls only if it has `overflow_y_scroll()` or if it is a `uniform_list`. Thus
the rule is about the other half: the height, and the width.

Three concrete rules come from that:

- **The height is divided, not invented.** No `h(px(560.))` for a list. The
  root of the workspace takes the height of the window, and each element
  between the root and the region gets the height that stays with `flex_1()`.
  Each element of that chain also has `min_h_0()`. A flex child does not become
  smaller than its content unless you tell it to. With the chain broken, the
  region gets the height of all of its rows, and the rows go out of the window
  where no wheel reaches them.
- **The region that scrolls has no maximum width.** The piece inside it — the
  table, the form, the card — sets its `max_w`. A `max_w` on the region leaves
  spaces at the sides that are not part of the region, and the wheel over those
  spaces moves nothing.
- **A header stays out of the region.** GPUI has no `position: sticky`. The
  header of a table is the element before the region, in the same column, and
  thus it stays in its place.

A layer on top of the screen — a dialog, the record sheet, the form of a wish —
and a side panel with a fixed width, the inspector, can scroll inside their own
frame. They limit their height with `max_h_full()` and they do not make the
screen scroll.

A long list is a `uniform_list` and not a `div` with one child for each row.
`uniform_list` draws only the rows that are in the window. A library has
thousands of rows, and the window shows forty.

## 🏆 Benefits

- **The wheel operates where the pointer is.** That is what a user expects, and
  that is what does not occur when the space at the sides belongs to an element
  that does not scroll.
- **One bar on the screen, not two.** Two bars make you look at which is which
  before you drag, and the external bar frequently has a very small movement: you
  move one finger and nothing occurs.
- **The header of the table stays where it must.** It is not in the region,
  thus no scroll moves it.
- **You can give a reason for the maximum of each piece separately.** The
  maximum of the table of the wishlist is a constant beside the table, and an
  open row moves no column.

## 👀 Examples

### ✅ Good

The workspace gives the screen all of the height that stays:

```rust
div()
    .flex()
    .flex_col()
    .flex_1()
    .min_h_0()
    .child(self.render_header(cx))
    // The screen takes the height that stays, and it owns the
    // one region that scrolls.
    .child(div().flex().flex_col().flex_1().min_h_0().child(screen))
```

The screen keeps the header out of the region, and the list is the region:

```rust
div()
    .flex()
    .flex_col()
    .flex_1()
    .min_h_0()
    .child(self.render_header(cx))
    .child(
        uniform_list("wishlist-rows", self.visible.len(), cx.processor(/* … */))
            .track_scroll(self.scroll.clone())
            .flex_1()
            .min_h_0()
            .w_full(),
    )
```

"Today" has no maximum width on its region. The proposal sets its own:

```rust
let region = div()
    .id("today")
    .flex()
    .flex_col()
    .flex_1()
    .min_h_0()
    .overflow_y_scroll();
// …and inside it, the piece:
div().w_full().max_w(px(FEATURED_MAX_WIDTH))
```

### ❌ Bad

```rust
div()
    .flex()
    .flex_col()
    .flex_1() // no min_h_0(): the column grows to the height of its rows
    .child(
        div()
            .id("rows")
            .max_w(px(1280.))
            .mx_auto()
            .h(px(560.))
            .overflow_y_scroll()
            .children(rows),
    )
```

On a wide window this leaves dead space at each side, and the wheel over it
finds nothing to move. The fixed height is too much for a low window and too
little for a high one. The column has no `min_h_0()`, thus a parent that is
smaller than its content does not get smaller. And each row is an element,
also the rows that nobody sees.

## 🧐 Real world examples

- [`app/src/ui/app.rs`](../../app/src/ui/app.rs) — `render_workspace` divides
  the height from the root to the screen with `flex_1()` and `min_h_0()`. The
  Utilities panel has its one region, `utility-content`. `setup_page` scrolls
  the complete page of a setup, and the frame in
  [`app/src/ui/screens/setup.rs`](../../app/src/ui/screens/setup.rs) sets the
  maximum width, `FRAME_MAX_WIDTH`.
- [`app/src/ui/screens/wishlist/mod.rs`](../../app/src/ui/screens/wishlist/mod.rs)
  — the header of the table is out of the region, the region is the
  `uniform_list` `wishlist-rows`, and the table sets `TABLE_MAX`.
- [`app/src/ui/screens/today.rs`](../../app/src/ui/screens/today.rs) — the
  region `today` has no maximum width, and the proposal sets
  `FEATURED_MAX_WIDTH`. The test
  `the_proposal_keeps_its_height_above_the_shelves` measures that the shelves
  do not compress the proposal and that it obeys its maximum.
- [`app/src/ui/screens/game_detail.rs`](../../app/src/ui/screens/game_detail.rs)
  — the inspector and the record sheet scroll inside their own frame, with
  `max_h_full()`.
- [`app/src/ui/screens/library/`](../../app/src/ui/screens/library/) — the
  body of the library uses `AlignItems::Stretch`, so that `flex_1()` on the
  region divides the height that stays. The table and the wall are each one
  `uniform_list`, and `table.rs` sets `TABLE_MAX` on the header and on each
  row, and not on the list.

## 🔗 Related agreements

- [A test asserts on the structure, not on what it looks like](../testing/assert-on-the-structure.md)
  — the size of a piece is measured with `debug_bounds`, not with a look at a
  screenshot, where an extra bar goes unseen.
- [One state for the two view modes](one-state-for-the-two-view-modes.md) — the
  table and the wall divide the height in the same way because they are attached
  to the same place.
- [`AGENTS.md`](../../AGENTS.md) — the index of all of the conventions.
