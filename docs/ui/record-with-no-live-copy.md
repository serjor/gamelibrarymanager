# 🎯 A record with no live copy stays visible

## 💡 Convention

A record with no owned store, no wishlist store and no wish that the user added
by hand stays in the library. The table and the wall mark it as
`Not in a store`, and the record of the game as `No longer in a store`.
The record keeps the status, the rating and the notes of the user.

One function decides it: `is_no_longer_in_store` in
[`app/src/view/filters.rs`](../../app/src/view/filters.rs). The filter, the
table, the wall and the record all call that function. No screen writes the
condition again.

The record stays in "What I have", with the mark `Not in a store` and the
facet "No longer in a store": `in_what_i_have` keeps a record with a live owned
copy **or** a record that left every store. The shelf "Lately on Steam" of the
home does not show it, and the answer to "Do I have it?" says "It was in your
library or your wishlist; no store lists it now" — never "you do not have it".

A record that is only wished is not such a record. A wish by hand counts as
live, as `is_no_longer_in_store` already says: a record whose owned copies
left the stores and that keeps a wish is wished only, and it lives in "On
sale", where its record opens.

## 🏆 Benefits

- The user can find a record after a store removes the game.
- The user does not lose the notes and the status.
- The home does not offer a game that the user cannot start from a store, and
  it never says "no" for a game that the user had.
- The filter gives the user a direct list of these records.

## 👀 Examples

### ✅ Good

```rust
/// A record with no owned copy and no wishlist copy left the stores.
pub fn is_no_longer_in_store(row: &LibraryRow) -> bool {
    row.owned_stores.is_empty() && row.wishlist_stores.is_empty() && row.manual_wishes.is_empty()
}
```

```rust
// The record of the game.
card.push(if is_no_longer_in_store(row) {
    div()
        .flex()
        .child(crate::ui::screens::library::gone_badge("No longer in a store", cx))
        .into_any_element()
} else {
    hint(stores_line(row), cx).into_any_element()
});
```

### ❌ Bad

```rust
// A record with no owned copy is always a wishlist record.
if row.owned_stores.is_empty() {
    return "Only in the wishlist";
}
```

This code hides a record after every store removes its copy.
It also gives the record the wrong meaning.

```rust
// The condition written again in a screen. It forgets the wishes added by
// hand, thus a wish for a console shows as a game that left the stores.
if row.owned_stores.is_empty() && row.wishlist_stores.is_empty() {
    /* … */
}
```

## 🧐 Real world examples

- [`app/src/view/filters.rs`](../../app/src/view/filters.rs) defines the rule
  in `is_no_longer_in_store` and applies it in the filter
  `Availability::Gone`. The test `finds_a_record_that_has_left_every_store`
  examines the filter and the difference from a wishlist record.
- [`app/src/ui/screens/library/mod.rs`](../../app/src/ui/screens/library/mod.rs)
  has `gone_badge`, and
  [`table.rs`](../../app/src/ui/screens/library/table.rs) and
  [`wall.rs`](../../app/src/ui/screens/library/wall.rs) mark the record with it
  in the table and in the wall of covers.
- [`app/src/ui/screens/game_detail.rs`](../../app/src/ui/screens/game_detail.rs)
  shows the same mark in the record.
- [`app/src/view/filters.rs`](../../app/src/view/filters.rs) —
  `in_what_i_have` (line 105), and the tests
  `a_wished_only_record_is_not_in_what_i_have` (line 662) and
  `a_wish_by_hand_on_a_gone_record_makes_it_wished_only` (line 676).
- [`app/src/view/shelves.rs`](../../app/src/view/shelves.rs) — `lately_on_steam`
  (line 24) only uses records with a live Steam copy. It also checks live
  copies in Review and loans in the family cache. The test
  `a_wish_a_removed_copy_or_a_missing_play_date_cannot_enter_the_shelf`
  (line 139) checks the exclusions.
- [`app/src/view/answer.rs`](../../app/src/view/answer.rs) — the test
  `a_record_that_left_every_store_was_here_and_is_not_a_no` (line 1364).

## 🔗 Related agreements

- [One state for the two view modes](one-state-for-the-two-view-modes.md) — the
  table and the wall get the same filtered rows.
- [No element declares a colour: all of them come from the tokens](tokens-as-the-only-source-of-colour.md)
  — the mark uses a token and does not declare a literal colour.
- [Disconnecting a store keeps what the user wrote](../connectors/disconnecting-a-store-keeps-user-state.md)
  — the most frequent way that a record loses all of its copies.
- [`AGENTS.md`](../../AGENTS.md) — the index of the repository conventions.
