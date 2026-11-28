# 🎯 Every address that the interface opens goes through an allow-list

## 💡 Convention

The interface opens an address in the browser of the user in **one way only**:
[`ui::links::open`](../../app/src/ui/links.rs). No screen calls `cx.open_url`
itself.

`open` opens only what `is_allowed` accepts. The reason is where the address
comes from. The page of a game in a store is **data of another person**: the
store wrote it, the database kept it, and the screen got it. Data of another
person must not decide what the system opens.

The list has two kinds of entry, and they are compared differently:

| Kind | Example | How it is compared |
| --- | --- | --- |
| An exact page | `https://steamcommunity.com/dev/apikey` | The complete text must be equal. |
| A page prefix | `https://www.gog.com/game/` | The address must start with the prefix, and it must name something after it. |

Three more rules keep the list honest:

- **A prefix ends after the host and a path.** `https://www.gog.com/game/`
  limits the scope. `https://www.gog.com` limits nothing, because
  `https://www.gog.com.example.com/` also starts with it.
- **The screen uses the constant of the list.** A setup screen opens
  `links::STEAM_API_KEY`, and it does not write the address again. Thus the
  list and the screens cannot become different.
- **A refusal is said.** `open` gives `false` when it refuses the address. The
  screen shows a message with the address. A link that does nothing is a
  mystery; a link that says "it is not a page that the application opens" says
  where to look.

The tests of `links.rs` examine the list from the two sides: each permitted
page opens, and an address that only looks like a permitted page does not.

### Why the rule had a different form before

Until version 0.14.0, Tauri drew the interface, and the list lived in
`capabilities/default.json` as the scope of `opener:allow-open-url`. That
permission enabled the command and gave scope to no address, thus each link
failed until the list had it. The patterns were compared with the string
exactly as the interface gave it, with no normalisation. The setup links were
broken during a complete phase and nobody saw it, because in a container with
no browser nobody clicks a link. The list in Rust keeps the same pages. The
plan `.agents/plans/0011-gpui-migration/plan.html` records the move.

## 🏆 Benefits

- **Minimum scope is real scope.** A page of a store that changes its link to
  a different site opens nothing.
- **There is one place to read.** The complete list of what the application
  can open is fifty lines of one file, and a reviewer sees each change to it.
- **The test closes a complete class of defect.** A wrong prefix is a test that
  fails, and not a link that you find broken on a real desktop.
- **A message that contains the address is a message that you diagnose when
  you read it.**

## 👀 Examples

### ✅ Good

The list, and the comparison of a prefix:

```rust
const GAME_PAGES: [&str; 4] = [
    "https://www.igdb.com/games/",
    "https://store.steampowered.com/app/",
    "https://www.gog.com/game/",
    "https://isthereanydeal.com/game/",
];

/// The address is under the page, and it names something there.
fn has_page(url: &str, page: &str) -> bool {
    url.len() > page.len() && url.starts_with(page)
}
```

The only function that opens:

```rust
pub fn open(url: &str, cx: &App) -> bool {
    if !is_allowed(url) {
        return false;
    }
    cx.open_url(url);
    true
}
```

The screen says the refusal, with the address:

```rust
if !links::open(&url, cx) {
    data.update(cx, |data, cx| {
        data.set_error(
            format!("Could not open {url}: it is not a page that the application opens"),
            cx,
        )
    });
}
```

### ❌ Bad

```rust
// The screen opens the address itself. The address comes from the store, thus
// the store decides what the system opens.
.on_click(move |_, _, cx| cx.open_url(&row_url))
```

```rust
// A prefix that ends in the host. `https://steamid.io.example.com` starts
// with it, and that is a different site.
const GAME_PAGES: [&str; 1] = ["https://steamid.io"];
```

```rust
// All of https. It is the same as no list: scope given away to save four
// lines.
fn is_allowed(url: &str) -> bool {
    url.starts_with("https://")
}
```

```rust
// The refusal is hidden. The user clicks, nothing occurs, and the person who
// debugs it has nothing to read.
let _ = links::open(&url, cx);
```

## 🧐 Real world examples

- [`app/src/ui/links.rs`](../../app/src/ui/links.rs) — `EXACT` has the six
  pages of the setup screens, `GAME_PAGES` has the four page prefixes, and
  `is_allowed` adds one prefix for each country that `LunaRegion::supported()`
  lists, only under `/game/`. It also refuses an address with a space or a
  control character.
- The tests at the end of that file —
  `an_address_that_is_not_in_the_list_does_not_open` has the start of a
  permitted page with a different site, and
  `each_country_of_luna_opens_the_page_of_a_game_and_nothing_else` reads the
  countries from the code and keeps no separate list.
- [`app/src/ui/game.rs`](../../app/src/ui/game.rs) — `mark` opens the page of
  Luna or of Steam through `links::open`, and it says the refusal.
- [`app/src/ui/artwork.rs`](../../app/src/ui/artwork.rs) — `is_cover_host` is
  the same idea for the covers: an address of a host that is not in the list
  is not asked for.

## 🔗 Related agreements

- [Verify the unofficial endpoints before you write the connector](../connectors/verify-unofficial-endpoints.md)
  — the same idea applied outside: examine and do not assume.
- [No store credential goes inside the binary](../connectors/credentials-outside-the-binary.md)
  — the second half of the chapter about what the application permits.
- [A script in a store login window runs on one page and carries no logic](scripts-in-a-login-window.md)
  — the other place where data of another person meets the application.
- [`AGENTS.md`](../../AGENTS.md) — the index of all of the conventions.
