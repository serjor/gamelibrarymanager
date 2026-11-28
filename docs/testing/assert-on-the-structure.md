# 🎯 A test asserts on the structure, not on what it looks like

## 💡 Convention

When you can examine something in two ways — with a look at **the shape** of what
the code does, or with a measurement of **the effect** that it produces — assert
on the shape.

In practice that means four things:

- **Count the statements, do not measure their time.** "One query" is a property
  of the code; "less than 500 ms" is a property of the machine that runs it.
- **Assert on the plan of a query, not on the time that it takes.** That it
  starts at the correct table is the reason that it is fast; the time is the
  symptom.
- **Measure the layout, do not look at it.** Whether a sheet covers the window,
  whether a card keeps its height and whether a piece obeys its maximum width
  are questions with a numeric answer. Ask the layout of GPUI: give the element
  a `debug_selector`, draw the window in a `#[gpui::test]`, and read its
  `debug_bounds`.
- **Calculate the contrast, do not look at it.** The colours are tokens, thus a
  test reads the colour of the text and the colour of its surface and
  calculates the ratio.

The result is not comfortable: **a screenshot is not a test.** It shows something
to a person; it does not decide whether the thing is correct.

The rules of a screen go in `app/src/view/`, with no GPUI, and a plain
`#[test]` examines them. A `#[gpui::test]` examines what only a window has: the
layout, the focus, and the way from a click to the state of an entity.
[`app/src/ui/testing.rs`](../../app/src/ui/testing.rs) gives such a test the
tokens and a library in memory.

## 🏆 Benefits

- **It fails for the reason that it says it watches.** A test with a clock fails
  when the machine compiles something else, and it does not fail when a person
  adds one thousand queries to a local SQLite, because one thousand local queries
  fit easily in one half second. It watched the clock, not the code.
- **The error message is already the diagnosis.** "A subquery starts at
  `store_entry` again" says what to do; "it took 812 ms" says nothing.
- **What you cannot see does not go through.** While the library interface was
  written, three "defects" found by eye in screenshots did not exist — they were
  cell borders and antialiasing — and one that no screenshot showed did exist:
  the covers covered each other by 21 px, because a grid item that stretches
  gives no height to its row. To look gave three false positives and one false
  negative; to measure was correct the four times.
- **It survives changes to the appearance.** A change of a colour or of a font
  size touches none of these tests, because none of them asserts on concrete
  pixels.
- **It runs where no person can look.** The tests of the screens draw the
  window in memory. They run in CI and in a container with no display.

## 👀 Examples

### ✅ Good

Count what is really important, which is a property of the code:

```rust
start_counting();
let rows = LibraryRepository(&db).all().await.expect("library");
let made = queries_made();

assert_eq!(
    made, 1,
    "all of the library must come in one query; {made} statements for one \
     thousand games means that somebody added one query for each game"
);
```

Assert on the shape of the plan, which is the cause, and not on the time, which
is the symptom:

```rust
let guilty: Vec<&String> = plan
    .iter()
    .filter(|step| step.contains("store_entry_by_kind"))
    .collect();

assert!(
    guilty.is_empty(),
    "a subquery starts at store_entry again and not at game_link; \
     examine whether a CROSS JOIN was lost:\n{guilty:#?}"
);
```

Ask the layout for the geometry, and do not deduce it from an image:

```rust
#[gpui::test]
fn the_sheet_covers_all_of_the_window_and_closes(cx: &mut TestAppContext) {
    let _dir = init(cx);
    /* … */
    draw(cx, window.into());

    let mut cx = VisualTestContext::from_window(window.into(), cx);
    let viewport = cx.update(|window, _| window.viewport_size());
    let sheet = cx.debug_bounds("record-sheet").expect("the sheet");
    assert_eq!(sheet.size, viewport);
    assert!(cx.debug_bounds("record-inspector").is_none());
}
```

### ❌ Bad

This was in the repository and was removed, because it failed one time in six
with the machine busy and it still would not have found what it said it watched:

```rust
let start = Instant::now();
let rows = LibraryRepository(&db).all().await.expect("library");
assert!(
    start.elapsed() < Duration::from_millis(500),
    "one thousand games must come in less than one half second"
);
```

And its equivalent in the interface, which nobody writes as a test but which
people use as if it were one:

```
// I make a screenshot, I look at it, and I decide that the grid is correct.
```

The two share the same defect: they measure something that depends on conditions
outside the code — the load of the computer, the resolution of the image, the
eyes of the person who looks — thus they do not fail when they must and they are
not correct when something fails.

## 🧐 Real world examples

- [`crates/storage/tests/one_query.rs`](../../crates/storage/tests/one_query.rs)
  counts statements with a `log::Log` of its own, and its header comment explains
  why it stopped to measure their time.
- [`crates/storage/src/repositories/library.rs`](../../crates/storage/src/repositories/library.rs)
  protects with `the_planner_starts_at_game_link` some `CROSS JOIN` clauses that
  look like a mistake: to remove them breaks no result, it only multiplies the
  time of the query by eighty.
- [`app/src/ui/screens/game_detail.rs`](../../app/src/ui/screens/game_detail.rs)
  — `the_sheet_covers_all_of_the_window_and_closes` measures the sheet against
  the window.
- [`app/src/ui/screens/ask/tests.rs`](../../app/src/ui/screens/ask/tests.rs)
  — `the_field_stays_above_the_one_region_that_scrolls` (line 210) and
  `the_list_under_the_field_lies_over_the_card` (line 235) measure the home
  with `debug_bounds`; `an_answer_that_comes_late_is_dropped` (line 112)
  asserts on the state, because a network answer is a state and not a frame.
- [`app/src/skin/tests.rs`](../../app/src/skin/tests.rs) —
  `the_default_skin_keeps_its_contrast_in_the_two_modes` calculates the
  contrast of each pair of `CONTRAST_PAIRS` in the two modes.
- [`app/src/view/filters.rs`](../../app/src/view/filters.rs) —
  `holds_one_thousand_games_at_each_key_press` replaces a test that measured
  the time of five key presses. It asserts that each key press gives positions.
- [`app/src/ui/testing.rs`](../../app/src/ui/testing.rs) — `init`, `draw` and
  `wait_until`. `wait_until` waits for a state and not for a clock: its limit
  is only there so that a test that can never pass fails and does not hang.

## 🔗 Related agreements

- [`AGENTS.md`](../../AGENTS.md) — the index of all of the conventions.
- [`docs/documentation-guidelines.md`](../documentation-guidelines.md) — how to
  write this document.
- The plan `.agents/plans/0011-gpui-migration/plan.html` records in its "Known
  losses" section what none of these tests can examine: the look of the
  window on a real desktop still needs a person to open the application and
  look.
