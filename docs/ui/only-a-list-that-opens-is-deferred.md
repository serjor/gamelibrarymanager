# 🎯 Only a list that opens is deferred

## 💡 Convention

Use `deferred()` only for a list that opens under its control: the list of a
`Select`, and the list of suggestions of "Do I have it?". Do not defer a
modal, a sheet or a panel.

GPUI 0.2.2 cannot defer a draw inside a deferred draw. When it tries, it stops
the application:

```text
assertion `left == right` failed: cannot call defer_draw during deferred drawing
```

A modal and a sheet do not need `deferred()` to be on top. Put each one as the
**last child** of its screen. The screen is the last thing that the window
draws, thus the modal or the sheet is drawn after all of the rest, and its
hitbox is the first one that a click finds.

When a screen opens a sheet, it closes its own deferred lists. A deferred list
is drawn after the sheet, thus an open list stays on top of it.

## 🏆 Benefits

- **A list of choices operates in each place.** Utilities, the record sheet
  and the form of a wish all have a `Select` inside them. With one level of
  `deferred()`, each of these lists opens.
- **The rule is local.** A person who writes a modal does not need to know
  which control a different person puts inside it later.
- **The order of the drawing is the order of the tree.** You read which
  element is on top from the code of the screen, not from priorities.

## 👀 Examples

### ✅ Good

The modal is drawn in place, and the list of a `Select` inside it is deferred:

```rust
pub fn modal(id: impl Into<ElementId>, content: impl IntoElement, cx: &App, /* … */) -> AnyElement {
    div()
        .id(id.into())
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        /* … */
        .child(content)
        .into_any_element()
}
```

```rust
// In the screen: the modal is the last child.
if let Some(form) = self.form.clone() {
    root = root.child(modal("manual-wish-modal", form, cx, on_close));
}
```

### ❌ Bad

This was in version 0.16.0. The first click on the theme in Utilities stopped
the application, because the list of the theme is deferred too:

```rust
pub fn modal(/* … */) -> AnyElement {
    deferred(
        div()
            .id(id.into())
            /* … */
            .child(content),
    )
    .with_priority(1)
    .into_any_element()
}
```

A test of one screen did not see it. The screen test drew the `Select` alone,
or set its state from the code, and no test clicked a list inside a modal.

## 🧐 Real world examples

- [`app/src/ui/kit/mod.rs`](../../app/src/ui/kit/mod.rs) — `modal` (line 316)
  is not deferred, and its comment says why.
- [`app/src/ui/kit/select.rs`](../../app/src/ui/kit/select.rs) — the list is
  deferred (line 224). `a_list_of_choices_opens_inside_a_modal` (line 282)
  clicks a list inside a modal.
- [`app/src/ui/screens/game_detail.rs`](../../app/src/ui/screens/game_detail.rs)
  — the sheet is anchored to the corner of the window and is not deferred
  (line 770).
- [`app/src/ui/screens/ask/mod.rs`](../../app/src/ui/screens/ask/mod.rs) —
  `open` closes the list of suggestions when the sheet opens (line 389).
- [`app/src/ui/e2e/mod.rs`](../../app/src/ui/e2e/mod.rs) — five of the
  end-to-end tests fail with the panic of GPUI when the modal or the sheet is
  deferred again.

## 🔗 Related agreements

- [`AGENTS.md`](../../AGENTS.md) — the index of all of the conventions.
- [`docs/testing/a-use-case-has-an-end-to-end-test.md`](../testing/a-use-case-has-an-end-to-end-test.md)
  — the tests that found this defect.
- [`docs/ui/one-region-that-scrolls.md`](one-region-that-scrolls.md) — the
  layout of a screen, of which the modal is the last child.
