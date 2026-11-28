# 🎯 The answer errs towards "you have it — check"

## 💡 Convention

The home asks one question: "Do I have it?". The answer is about money, and
the two errors do not cost the same:

- A false "you do not have it" costs money. The user buys a second copy, and
  money cannot be given back.
- A false "you have it" costs trust. The user looks in a store and finds
  nothing, and the evidence rows of the card repair it.

Thus, when the data cannot decide, the answer takes the side of "you have it —
check", and says why. Four rules come from that:

1. **A close name is never the verdict.** The question and each title go
   through `domain::matching::normalize`. Equal keys are the same game: an
   edition (GOTY, Definitive, Deluxe) is the same game. One word more or one
   word less at the end — a remaster, a sequel number, a subtitle — is a close
   name. It is shown beside the answer, and it never says "you own it".
2. **A close name that the user owns is a "check", not a "no".** When the only
   owned match is a close name, or a copy that waits in the review queue has a
   close name, the verdict is `Check`. A close name of someone else's game
   (the family, Luna) is a line of "Also".
3. **An unchecked owned copy counts as owned.** A copy of the review queue has
   no record yet. Without this rule, each new copy of each synchronisation is a
   false "no" until the matching ends.
4. **A record that left every store is "it was here", not "no".** And a "not
   found" while the stores are read is "not found — yet".

There is no similarity with a threshold in the verdict. A threshold that
accepts "Starfall Drift" for "Starfall Drift Remastered" says "you own it" for
the remaster.

Two cases err the other way, and the card says what it did not look at: a game
inside a bundle that the store lists by the name of the bundle, and a question
with no network or no key ("IGDB and the prices were not asked: no key").

## 🏆 Benefits

- **The mistake that the user cannot undo is the rare one.** Each doubt goes
  to the side that a look at the evidence repairs.
- **The card always says what its "no" is about.** "Looked in" lists each list
  with its size, thus a wrong "no" shows its own limit.
- **One rule for all of the lists.** The library, the queue, the family and
  Luna fit a title with the same `normalize`, which the matching, Luna and the
  family already use.

## 👀 Examples

### ✅ Good

```rust
/// One word more or one word less at the end: a remaster, a sequel, a
/// subtitle. Never the verdict.
fn fit_keys(question_key: &str, title_key: &str) -> Option<Fit> {
    if question_key == title_key {
        return Some(Fit::Exact);
    }
    // …one word more or less at the end is Close.
}
```

```rust
found.check = if close_unchecked {
    Some(CheckReason::Unchecked)
} else if close_owned && !exact_owned {
    Some(CheckReason::OnlyClose)
} else {
    None
};
```

### ❌ Bad

```rust
// A similarity with a threshold decides the verdict.
let owned = rows
    .iter()
    .any(|row| title_similarity(&question, &normalize(&row.title)) >= 0.85);
if owned {
    return Verdict::Owned;
}
```

"Hades" and "Hades II" share almost all of their trigrams. This code says "you
own it" for the sequel, and the user does not buy a game that they do not
have — or worse, the other way round with a remaster that they do have.

```rust
// The queue is not read: a copy with no record is a "no".
let owned = rows.iter().any(|row| fits(&question, row) && !row.owned_stores.is_empty());
```

## 🧐 Real world examples

- [`app/src/view/answer.rs`](../../app/src/view/answer.rs) — `fit` (line 72),
  `queue_fit` (line 100), `Verdict` (line 123), `answer` (line 309), and
  `decide` (line 456), where the verdict and the reason of a "check" are
  chosen.
- The tests of the same file:
  `a_remaster_is_a_close_name_and_never_the_verdict` (line 1143),
  `only_a_close_owned_name_gives_check_and_not_no` (line 1187),
  `an_unchecked_copy_with_more_words_makes_the_answer_check` (line 1222),
  `a_record_that_left_every_store_was_here_and_is_not_a_no` (line 1364) and
  `during_a_read_not_found_says_yet` (line 1410).
- [`app/src/ui/screens/ask/mod.rs`](../../app/src/ui/screens/ask/mod.rs) —
  `network_note` says what the card did not ask, and why.

## 🔗 Related agreements

- [An ambiguous identifier is not an identity](../connectors/an-ambiguous-identifier-is-not-an-identity.md)
  — the same caution, at the side of the stores.
- [Every answer shows the age of its data](every-answer-shows-the-age-of-its-data.md)
  — a "no" is also only as good as the last read.
- [A record with no live copy stays visible](record-with-no-live-copy.md) —
  why a gone record is "it was here".
- The plan `.agents/plans/0012-look-before-you-buy/plan.html` has the failure
  table that these rules answer.
- [`AGENTS.md`](../../AGENTS.md) — the index of all of the conventions.
