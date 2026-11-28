# 🎯 Every text that the user reads comes from the catalogue

## 💡 Convention

A text that the window shows is a message of `app/i18n/en/<area>.ftl`, and the
code reads it with `t!`. The identifier is a literal, with the prefix of its
area (`ask-`, `library-`, `record-`, `wishlist-`, `review-`, `setup-`,
`shell-`, `utilities-`, `common-`). The variables go in the call by name. Each
English message has its translation in `app/i18n/es-ES/<area>.ftl`.

- **One message for each sentence.** Do not build a sentence from translated
  pieces: the order of the words is different in each language.
- **A count is a number**, not text. Fluent selects the plural form of the
  language from it, and the catalogue gives it the digit groups of the
  language.
- **A label that a screen keeps in its state** (the choices of a `Select`) is
  written again when `ActiveLanguage` changes.
- **The names of the stores and the services are not text to translate**:
  Steam, GOG, Epic, IGDB, IsThereAnyDeal, Luna.

The tests in `app/src/i18n/tests.rs` enforce it. They read each `t!` of
`app/src` and fail if an identifier is not in English, if the variables differ,
if an English message is not used, or if Spanish of Spain is not complete.

## 🏆 Benefits

- A translator works on the catalogue and never on the Rust. Weblate and
  Crowdin commit a folder, and the next build shows the language.
- A missing message is a failed test and not a label that shows an
  identifier to a user.
- A sentence with its variables lets each language put the words in its own
  order, and a plural from Fluent is right also in a language with more than
  two forms.

## 👀 Examples

### ✅ Good

```rust
// app/src/view/answer.rs
t!("ask-looked-in-wishlist", count = self.wishes)
```

```ftl
# app/i18n/en/ask.ftl
ask-looked-in-wishlist =
    { $count ->
        [one] your wishlist (1 wish)
       *[other] your wishlist ({ $count } wishes)
    }
```

```ftl
# app/i18n/es-ES/ask.ftl
ask-looked-in-wishlist =
    { $count ->
        [one] tu lista de deseos (1 deseo)
       *[other] tu lista de deseos ({ $count } deseos)
    }
```

### ❌ Bad

```rust
match wishes {
    1 => "your wishlist (1 wish)".to_owned(),
    n => format!("your wishlist ({n} wishes)"),
}
```

The text is English in each language, and the plural rule of English is in
the code. A translator cannot see it, and a language with three plural forms
cannot write it.

```rust
format!("{} {}", t!("ask-you-own"), store_name(store))
```

Two pieces with an order that the code decides. In Spanish the store can go
before the verb, and the translator has no way to move it. Give the store as a
variable of one message.

## 🧐 Real world examples

- [`app/src/view/answer.rs`](../../app/src/view/answer.rs) line 201 writes
  "where it looked" with `ask-looked-in-wishlist`, and the plural is in
  [`app/i18n/en/ask.ftl`](../../app/i18n/en/ask.ftl).
- [`app/src/i18n/mod.rs`](../../app/src/i18n/mod.rs) defines `t!`, the
  fallback to English and the active language.
- [`app/src/i18n/tests.rs`](../../app/src/i18n/tests.rs) reads each `t!` of the
  source and examines it against the catalogues.
- [`app/src/view/prices.rs`](../../app/src/view/prices.rs) writes a price with
  `money-with-symbol`, thus Spanish puts the symbol after the amount.
- [`app/src/ui/app.rs`](../../app/src/ui/app.rs) writes the choices of the
  selectors of Utilities again in `relabel` when `ActiveLanguage` changes.
- [`app/build.rs`](../../app/build.rs) puts each folder of `app/i18n/` inside
  the binary.

## 🔗 Related agreements

- [`TRANSLATING.md`](../../TRANSLATING.md) — how to translate, the glossary of
  Spanish of Spain, and the settings of Weblate and Crowdin.
- [A test asserts on the structure, not on what it looks like](../testing/assert-on-the-structure.md)
  — the tests of the catalogues examine the source and the files, not the
  window.
- [No element declares a colour: all of them come from the tokens](tokens-as-the-only-source-of-colour.md)
  — the same idea for colour: one source, and the screens only read it.
- The plan `.agents/plans/0013-languages/plan.html` records the decisions and
  the alternatives refused.
