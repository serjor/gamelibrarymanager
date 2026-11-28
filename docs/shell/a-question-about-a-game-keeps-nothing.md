# 🎯 A question about a game keeps nothing

## 💡 Convention

"Do I have it?" asks ITAD the price of a game that the user does not own and
does not wish. That answer goes to the card, and to nowhere else:

- **It writes nothing.** No `price_snapshot`, no `price_low`, no
  `game.itad_id`. The body of the use case, `price_for_title_with`, takes no
  handle to the library: that is the proof that it cannot write.
- **It takes no guard of the long operations.** A question during a
  synchronisation must still get its price, as `refresh_time_to_beat` does.
- **It asks two requests at most**: the lookup (by the Steam appid of a game of
  the family, or by the title) and the prices of that one game.

The price of a wish is not asked here: it is the kept price of the price pass.

The reason is the cache. The price pass replaces the prices of the wished games
complete at each run (`docs/storage/prices-are-a-cache-that-is-replaced.md`).
A row for a game that nobody wished is not a target of the pass, and the next
pass would delete it — or keep it forever, if the rule changed. Either way it
is not the cache that the documentation describes.

## 🏆 Benefits

- **The cache stays what it says.** A price in the database is a price of a
  wish, read by the pass.
- **A question cannot block a synchronisation, and a synchronisation cannot
  block a question.** No guard is shared.
- **The proof is in the signature.** A reviewer does not read the body to know
  that it writes nothing.

## 👀 Examples

### ✅ Good

```rust
pub async fn price_for_title_with(
    itad: &ItadClient,
    credentials: &ItadCredentials,
    title: &str,
    steam_app_id: Option<&str>,
) -> Result<Option<PriceLookup>, AppError> {
    // lookup, then prices(&[game.id]); nothing else.
}
```

### ❌ Bad

```rust
pub async fn price_for_title(state: &AppState, title: String) -> Result<(), AppError> {
    let _guard = state.try_begin().ok_or(AppError::Busy)?;
    let game = state.itad.lookup_by_title(&credentials, &title).await?;
    // The price of a game that is not wished goes into the cache.
    PriceRepository(&state.db).replace(game_id, &prices).await?;
    Ok(())
}
```

It takes the guard, thus a question during a synchronisation is "busy". And it
writes a row that the next price pass deletes.

## 🧐 Real world examples

- [`app/src/commands/lookup.rs`](../../app/src/commands/lookup.rs) —
  `price_for_title_with` (line 38) and `price_for_title` (line 63).
- [`app/tests/lookup.rs`](../../app/tests/lookup.rs) counts the requests with
  `wiremock`: two for a title, one for a title that ITAD does not know, none by
  title when an appid is given.
- [`app/tests/one_operation.rs`](../../app/tests/one_operation.rs) —
  `a_price_lookup_does_not_take_the_guard` (line 113).

## 🔗 Related agreements

- [A price is a cache of the data of another person, and it is replaced complete](../storage/prices-are-a-cache-that-is-replaced.md)
  — the cache that this question does not touch.
- [A long operation takes a guard, and the guard clears the cancel flag](one-long-operation-at-a-time.md)
  — the guard that this question does not take.
- [`AGENTS.md`](../../AGENTS.md) — the index of all of the conventions.
