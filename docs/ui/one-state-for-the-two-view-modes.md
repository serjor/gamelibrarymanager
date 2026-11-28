# 🎯 One state for the two view modes: the views only show

## 💡 Convention

"What I have" has two presentations — a wall of covers and a table — and
**one state**. The filter, the facets, the sort, the selection and the open
record are fields of one entity, `LibraryScreen`, in
[`app/src/ui/screens/library/mod.rs`](../../app/src/ui/screens/library/mod.rs). The
entity applies the filter and the sort **one time**, and it keeps the result as
positions in the rows of `ui::data::Data`. The view in use draws those
positions.

A view gets what it must show, and it reports what the user does to the entity.
It does not filter, it does not sort and it keeps nothing that the other view
also needs. In GPUI a view of this screen is a method of `LibraryScreen` that
draws an element: `render_table` and `render_wall`. It is not an entity of its
own, because an entity of its own can keep a state of its own.

The rules themselves are not in the screen. `apply_filters` in
[`app/src/view/filters.rs`](../../app/src/view/filters.rs) and `sort_positions`
in [`app/src/view/sort.rs`](../../app/src/view/sort.rs) know no GPUI. They take
the rows and give positions. Thus the two views cannot disagree, and a test of
the filter opens no window. The facets are fields of the same `Filters`, and
`in_what_i_have` is applied **inside** `apply_filters`: the table and the wall
cannot show a different set of records, and `facet_counts` counts over the same
rows.

When two views need the same action, the action also goes to the entity. The
selection of a range with the shift key has one anchor, in the `Selection` of
`LibraryScreen`, and not one in each view.

The result in the other direction is this: **a screen that makes its own
divisions is not a view mode**. The home "Do I have it?" and "On sale" do not
read the library filters, because they share no contract with the library.
Thus each of them is a tab with an entity of its own, and not a third button
beside "Wall" and "Table".

## 🏆 Benefits

- **A change of view cannot change which games are in front of you.** And that is
  not a condition to examine at each change: there are not two places where they
  could become different.
- **An action operates in the same way in the two views.** If each view kept its
  own anchor of the range, to start a selection in the table and finish it in the
  covers would give two results for the same `⇧+click`.
- **What is new is written one time.** The bulk edit bar does not know which view
  is below it: it gets the selection and that is all.
- **The view stays small and you can delete it.** A view is one function that
  draws positions. To add a third presentation changes nothing in the filter,
  the sort or the selection.

## 👀 Examples

### ✅ Good

```rust
/// The filter and the sort are applied one time, here, and the two views
/// show the result.
fn refresh_visible(&mut self, cx: &App) {
    let rows = &self.data.read(cx).rows;
    let mut visible = apply_filters(rows, &self.filters);
    sort_positions(rows, &mut visible, self.sort);
    self.visible = visible;
    self.facets = facet_counts(rows, &self.filters);
}
```

```rust
// In `render`: the view in use draws `self.visible`, and nothing more.
let region = match self.view {
    View::Table => self.render_table(cx),
    View::Wall => self.render_wall(cx),
};
```

`sort` reaches the header of the table because the table is the only view with
headers that sort. The state stays in the entity: the wall shows the sorted
games and does not know that `sort` exists.

### ❌ Bad

```rust
// A wall with a state of its own.
pub struct LibraryWall {
    rows: Vec<LibraryRow>,
    filters: Filters,
    // Each view keeps its own selection…
    selected: HashSet<GameId>,
}

impl Render for LibraryWall {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // …and filters for itself.
        let visible = apply_filters(&self.rows, &self.filters);
        /* … */
    }
}
```

Now there are two copies of the state of the same filter. On the day that the
table gets a new condition — accents, wished-for games, anything — the wall
stays behind and nothing fails. Also, to mark four games in the table and change
to the covers loses them. Thus the bulk bar shows a different thing, and the
path that you took decides which.

## 🧐 Real world examples

- [`app/src/ui/screens/library/mod.rs`](../../app/src/ui/screens/library/mod.rs)
  — `LibraryScreen` has all of the state: `filters`, `sort`, `visible`,
  `selection` and `opened`. `change_filters` also empties the selection, so
  that the batch does not write on games that you no longer see.
- [`app/src/ui/screens/library/selection.rs`](../../app/src/ui/screens/library/selection.rs)
  keeps the anchor of the range out of the two views, with the reason written.
  The anchor is a game and not a position, because a sort between two clicks
  moves the game.
- [`table.rs`](../../app/src/ui/screens/library/table.rs) and
  [`wall.rs`](../../app/src/ui/screens/library/wall.rs) — `render_table` and
  `render_wall` read `visible` and filter nothing.
- [`app/src/view/filters.rs`](../../app/src/view/filters.rs) — `Filters`,
  `apply_filters`, and the test `holds_one_thousand_games_at_each_key_press`,
  which shows that a key press gives positions and copies no record.
- [`app/src/view/sort.rs`](../../app/src/view/sort.rs) — `Sort`,
  `sort_positions` and `apply_sort`.
- [`app/src/view/mod.rs`](../../app/src/view/mod.rs) says why a function that
  selects rows gives positions and not references: the screen keeps the rows
  and the positions in one state with no borrow between them.
- [`app/src/view/filters.rs`](../../app/src/view/filters.rs) —
  `in_what_i_have` (line 105), `apply_filters` (line 117) and `facet_counts`
  (line 200), with the test `each_count_is_what_the_list_would_show`
  (line 611).
- [`app/src/view/wishlist.rs`](../../app/src/view/wishlist.rs) is the opposite
  condition, and thus "On sale" is a tab: `sale_groups` (line 85) makes its own
  groups and gets no `Filters`. The home makes its own answer with
  [`app/src/view/answer.rs`](../../app/src/view/answer.rs).

## 🔗 Related agreements

- [No element declares a colour: all of them come from the tokens](tokens-as-the-only-source-of-colour.md)
  — the same idea applied to colour: one source, many users.
- [One region scrolls, and it reaches the edges of the window](one-region-that-scrolls.md)
  — the table and the wall are the region of the same screen.
- The plan `.agents/plans/0002-rediseno-ui/plan.html` records why a screen that
  makes its own divisions is not a view mode, and the plan
  `.agents/plans/0012-look-before-you-buy/plan.html` records the facets.
- [`AGENTS.md`](../../AGENTS.md) — the index of all of the conventions.
