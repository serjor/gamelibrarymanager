# 🎯 Every answer shows the age of its data

## 💡 Convention

An answer is only as good as the last read. A synchronisation that fails every
day for a week gives a week-old answer, and nothing in the answer itself says
so. Thus the age of the data is on the screen in three places:

- the line under the field of the home;
- the block "Data of" of the rail: library, prices, family, Luna;
- the foot of each answer card.

One function makes all three: `view::freshness::date_line`. The ages are
**relative** — "12 min ago", "3 h ago", "yesterday", "9 days ago", "not read
yet" — and never a clock time. The dates show in UTC (a known loss of plan
0011), and "today 08:12" in UTC is false for half of the world near midnight.

The library is as old as its **oldest** read of an account of a switched-on
store. A store whose connector failed is named with the time since its last
read: "GOG not read for 26 days · the last read failed". The line takes the
colour of a warning when an age is older than its rule or a store failed.

**The line is never removed, also when the data is fresh.** "To make it clean"
is the reason that removes it, and that is the day that a week-old answer
stops saying that it is a week old.

## 🏆 Benefits

- **A "no" says when it is from.** "Not in your library of 9 days ago" is a
  different answer from "not in your library".
- **A store that fails does not hide.** Its copies still count, and the line
  says that they are old.
- **The age is true everywhere.** A relative age has no time zone.

## 👀 Examples

### ✅ Good

```rust
/// How long ago `at` was, in words, or "not read yet" with no date.
pub fn age_label(at: Option<i64>, now: i64) -> String {
    let Some(at) = at else {
        return "not read yet".to_owned();
    };
    let age = (now - at).max(0);
    if age < MINUTE {
        "just now".to_owned()
    } else if age < HOUR {
        format!("{} min ago", age / MINUTE)
    }
    // …
}
```

### ❌ Bad

```rust
// A date of the clock, in UTC, and only when the data is old.
if now - last_sync > DAY {
    line = format!("Library of {}", date_time(last_sync));
}
```

The fresh case shows nothing, thus the user cannot tell "fresh" from "no
line". And `date_time` writes UTC, which is the wrong hour for most users.

## 🧐 Real world examples

- [`app/src/view/freshness.rs`](../../app/src/view/freshness.rs) — `age_label`
  (line 35), `DateLine` (line 105) and `date_line` (line 142). The tests
  `an_age_is_relative_and_has_no_clock` (line 341) and
  `a_failed_store_is_named` (line 390).
- [`app/src/ui/data.rs`](../../app/src/ui/data.rs) — `Data::date_line`
  (line 274) gives the line from what the window holds.
- [`app/src/ui/app.rs`](../../app/src/ui/app.rs) — `render_data_of`
  (line 643) draws the block of the rail.
- [`app/src/ui/screens/ask/mod.rs`](../../app/src/ui/screens/ask/mod.rs) —
  `render_field` (line 433) and `render_card` (line 656) draw the line under
  the field and at the foot of the card.

## 🔗 Related agreements

- [The answer errs towards "you have it — check"](the-answer-errs-towards-you-have-it.md)
  — the other half of an honest "no".
- [Old data refreshes itself, one operation at a time](../shell/old-data-refreshes-itself-one-operation-at-a-time.md)
  — what makes the ages young again.
- [`AGENTS.md`](../../AGENTS.md) — the index of all of the conventions.
