# 🎯 A use case has an end-to-end test

## 💡 Convention

Each use case that the user starts in the window has one end-to-end test in
[`app/src/ui/e2e/`](../../app/src/ui/e2e/). The test does what the user does:

- It opens **all of the window**, `AppView`, and not one screen.
- It uses a **library on disk** in a temporary directory, the real use cases
  on Tokio, and the encrypted store of secrets. It writes the data that it
  needs with the repositories before the window opens.
- It **clicks** where an element is drawn, **types** into the field that has
  the focus, and **presses keys**. It does not set the state of an entity from
  the code.
- It asserts on **the database** and on **what the window drew**.

A control that a test clicks has a `debug_selector`. A `Button` and a
`checkbox` take their id as the selector. A `Select` and a `TextInput` take
the name that `named` gives them: the button of a `Select` is
`<name>-trigger`, its list is `<name>-list`, and a choice is
`<name>-option-<value>`.

GPUI 0.2.2 does not clear the bounds of a selector between two frames. Thus a
test finds an element that it waits for by its selector, and it asserts that
an element went on the state of the root or on the database.

An end-to-end test does not go on the network. A step that would ask a
provider stops before the request: the test opens the list of the country of
Luna and closes it, and it does not choose a country.

The test of one screen stays. It examines the rules and the layout of that
screen. The end-to-end test examines the way from a click to the row in the
database, through all of the window.

## 🏆 Benefits

- **It finds what only the whole window has.** In version 0.16.0 a list of
  choices inside a modal stopped the application. Each screen test passed: no
  test clicked a list inside a modal. Five end-to-end tests fail on that
  defect.
- **It reads as the use case.** "Add a wish, open its record, save a status"
  is one test from the first click to the row in `user_state`.
- **It runs in CI.** The window is drawn in memory, with no display.

## 👀 Examples

### ✅ Good

```rust
#[gpui::test]
fn a_wish_by_hand_is_added_and_its_record_keeps_a_status(cx: &mut TestAppContext) {
    let mut e2e = E2e::start(cx, |_| async {});
    e2e.click("start-local");

    e2e.click("wishlist-add");
    e2e.type_into("wish-query", "Celeste");
    e2e.choose("wish-family-trigger", "wish-family-option-playstation");
    e2e.click("wish-submit");
    e2e.wait_for("the wish in the library", |e2e| {
        e2e.data(|data| data.rows.iter().any(|row| row.title == "Celeste"))
    });
    /* … */
}
```

### ❌ Bad

The test sets the state and draws. It passes, and the click that the user
makes is never examined:

```rust
view.update(cx, |view, cx| {
    view.utilities_open = true;
    cx.notify();
});
draw(cx, window.into());
```

## 🧐 Real world examples

- [`app/src/ui/e2e/harness.rs`](../../app/src/ui/e2e/harness.rs) — `E2e`
  opens the window over a library on disk (line 55). `click` (line 110),
  `type_into` (line 153), `choose` (line 168) and `scroll_to` (line 123) act
  as the user. `wait_for` (line 175) waits for a state and not for a clock.
- [`app/src/ui/e2e/mod.rs`](../../app/src/ui/e2e/mod.rs) — the use cases:
  the first start (line 34), Utilities (line 51), a wish by hand (line 104),
  the question (line 176), "What I have" (line 240), Review (line 298),
  the export (line 335) and the disconnect of a store (line 359).
- [`app/src/ui/kit/select.rs`](../../app/src/ui/kit/select.rs) — `named`
  gives the selectors of a list of choices.

## 🔗 Related agreements

- [`AGENTS.md`](../../AGENTS.md) — the index of all of the conventions.
- [`docs/testing/assert-on-the-structure.md`](assert-on-the-structure.md) — a
  test measures with `debug_bounds` and does not look at a screenshot.
- [`docs/ui/only-a-list-that-opens-is-deferred.md`](../ui/only-a-list-that-opens-is-deferred.md)
  — the defect that these tests found.
