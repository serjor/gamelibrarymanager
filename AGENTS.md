# AGENTS.md

The index of the conventions of the project. Each convention lives in a file of
its own in `docs/`, in one directory for each area of the repository.

Before you write code, read also:

- [`README.md`](README.md) — the architecture, the crates and their boundaries.
- `.agents/plans/0001-game-library-manager/plan.html` — the agreed plan, with the
  closed decisions **and the alternatives refused**. Do not discuss them again:
  if you think that one of them is incorrect, say so and wait for an answer; do
  not change it.
- `.agents/plans/0002-rediseno-ui/plan.html` — the redesign of the interface,
  with the same rule. Beside it, `maquetas.html` shows the five alternatives that
  were compared, the four refused included.
- `.agents/plans/0003-english-migration/plan.html` — the migration of the code
  and the documentation to English. It records why the project writes in English
  with ASD-STE100, and the two consequences that reach outside the repository:
  the checksums of the migrations `0001` to `0005`, and the price format.
- `.agents/plans/0004-hardening-and-release/plan.html` — the eight phases that
  put a limit where there is none, add the two operations that a local-first
  application must have — to disconnect a store and to take the data out — and
  give the repository a way to publish. Each phase closes alone and gives a
  version of its own.
- `.agents/plans/0005-gamer-interface-redesign/plan.html` — the second redesign
  of the interface: a live-archive identity for the wall, "Today" and the game
  record, and a command-deck system for the screens that manage. It changes no
  data and no command.
- `.agents/plans/0006-theme-selector/plan.html` — the choice of Light, Dark or
  System in Utilities. The preference is local to the installation: it was in
  the webview, and since the plan `0011` it is `preferences.json`. It is not
  library data, and the export does not carry it.
- `.agents/plans/0007-manual-wishlist/plan.html` — the wishes that the user adds
  by hand, one for each device, on the same record as the store copies. A wish
  for a console only gets no price.
- `.agents/plans/0008-luna-availability/plan.html` — the Amazon Luna catalog
  that Prime includes, kept as a cache like the prices. A wish or a game record
  says "On Luna" when the game is in it. It reopens "Amazon" from the plan
  `0001` for this purpose only.
- [`docs/documentation-guidelines.md`](docs/documentation-guidelines.md) — how to
  write a new document and where it goes.

- `.agents/plans/0009-skins/plan.html` — skins that only give values to the
  tokens: ten included, from the ten landing styles, and the skins of other
  persons from a folder. It reopens custom themes (`0005`, `0006`) and bundled
  fonts (`0002`, `0005`) for this purpose only.
- `.agents/plans/0010-steam-family/plan.html` — the games that the Steam family
  of the user can lend, kept as a cache like Luna. A wish of any store, or a
  wish added by hand, says "Steam Family" when a member owns the game. It
  reopens "Steam goes through the key of the user" from the plan `0001` for this
  purpose only: the service of the family wants a session of the store, and
  the session stays in the webview.
- `.agents/plans/0011-gpui-migration/plan.html` — the interface drawn with
  GPUI, in Rust, in place of Tauri 2 and React. Only the store logins keep a
  web view, in a process of their own. Skins get format 2, typed for GPUI. It
  reopens "Framework: Tauri 2 + React/TS" from the plan `0001`, the parts of
  `0002`, `0005`, `0006` and `0009` that were about CSS, and, from `0010`,
  which web view holds the session. It records the known losses and what was
  not verified.
- `.agents/plans/0012-look-before-you-buy/plan.html` — the third redesign of
  the interface, from proposal D of `.agents/proposals/2026-11-interface/`.
  The home is one question, "Do I have it?", answered from the stores, the
  review queue, the Steam family, Luna, IGDB and the prices. "On sale" and
  "What I have" need no data that the user writes, and the data updates
  itself when it is old. It reopens "the window opens at the library" and
  "'Today' is a tab of its own" from the plan `0002` for this purpose only.
  For the same purpose it moves the automatic read of Luna of `0008` to the
  start, and an automatic synchronisation does not show the Steam sign in of
  `0010`. It lists the decisions that it made for the owner.
- `.agents/plans/0013-languages/plan.html` — the interface in more than one
  language: Fluent catalogues in `app/i18n/`, English as the source and the
  fallback, Spanish of Spain complete, and a selector in Utilities. It reopens
  "Internationalisation" of the plan `0002` and the price format `en-GB` of
  the plan `0003`: the code stays English, and the money takes the form of the
  language that the user reads. The page in `site/` has one page for each
  language, and its downloads name no version. [`TRANSLATING.md`](TRANSLATING.md)
  is for the translators.

The plans up to `0013` are done. The decisions of all of them are closed.

On 2026-12-30 the owner approved one change to plan `0010`. The Steam store
no longer gives a token on the old page. The isolated window now makes the
two Steam Family requests on the family management page. The cookies stay
in the web view. The window returns only family data. The password page
still runs no script of this project.

On the same date the owner extended decision 25 of plan `0012`. "Lately
on Steam" shows the five most recent plays from owned Steam records, live
owned copies in Review and the Steam Family cache. Identify the source on
each tile. A loan or a copy in Review does not create a record.

## Conventions

### `docs/connectors/` — the stores

| Convention | What it is about |
| --- | --- |
| [No store credential goes inside the binary](docs/connectors/credentials-outside-the-binary.md) | The user supplies all of it and it lives in the store of secrets, also when the secret is public. The application never asks for the password of a store. |
| [Verify the unofficial endpoints before you write the connector](docs/connectors/verify-unofficial-endpoints.md) | Read the live reference implementation, test by hand, and record the result with a date in the module. |
| [Every store connector has a switch of its own](docs/connectors/switch-per-connector.md) | You switch a broken store off and the others continue. The reason is kept, and only the user decides to switch a store off. |
| [An ambiguous identifier is not an identity](docs/connectors/an-ambiguous-identifier-is-not-an-identity.md) | If the store permits two readings of the identifier of the copy, the connector does not select: it gives no identifier and the title decides. |
| [Disconnecting a store keeps what the user wrote](docs/connectors/disconnecting-a-store-keeps-user-state.md) | Disconnecting marks the account and its copies gone, removes the credential, and keeps the records, links and user state. |

### `docs/domain/` — the pure rules

| Convention | What it is about |
| --- | --- |
| [Money is kept in whole cents](docs/domain/money-in-cents.md) | Integers with their currency beside them, and text only when you show it. In floating point, 19.99 stops being 19.99 as soon as you calculate with it. |

### `docs/storage/` — the schema and the data

| Convention | What it is about |
| --- | --- |
| [To add metadata to a record writes its row again; it does not make a new one](docs/storage/enrich-records-in-place.md) | `user_state` is attached to the `game_id`: to use it again is what prevents the loss of what the user wrote. |
| [A price is a cache of the data of another person, and it is replaced complete](docs/storage/prices-are-a-cache-that-is-replaced.md) | The one exception to the logical delete, limited to a closed list of five caches (prices, durations, Luna, the Steam family): an offer that ended cannot continue to look like an offer. |
| [A database backup uses `VACUUM INTO`](docs/storage/database-backup-uses-vacuum-into.md) | Before a pending migration, SQLite writes a complete copy through the open WAL connection and only the three newest copies stay. |
| [A delete that compares against a list of the provider uses a temporary table](docs/storage/compare-against-a-temporary-table.md) | Never a `NOT IN` with thousands of placeholders, and never a comparison divided into batches: each batch would delete what is in the other batches. |

### `docs/shell/` — the application shell

| Convention | What it is about |
| --- | --- |
| [A use case runs on Tokio, and its result comes back to the window thread](docs/shell/use-cases-run-on-tokio.md) | One Tokio runtime in `ui::backend::Backend`, and one way to it: `backend::run`. No screen calls Tokio, and nothing blocks the thread of the window. |
| [A login window runs in a process of its own](docs/shell/login-windows-run-in-their-own-process.md) | The same binary with `--login-window`: no library, no store of secrets, no secret as an argument, and one line of answer. A process that stops with no answer is a failure, not a cancel. |
| [A question about a game keeps nothing](docs/shell/a-question-about-a-game-keeps-nothing.md) | The price that "Do I have it?" asks for a game that is not wished writes nothing and takes no guard; its body takes no handle to the library. |
| [Old data refreshes itself, one operation at a time](docs/shell/old-data-refreshes-itself-one-operation-at-a-time.md) | At the start and each hour: the synchronisation, its matching, the prices, then Luna, each with its own guard, one attempt for each period, no window that opens by itself, and one switch. |
| [Every address that the interface opens goes through an allow-list](docs/shell/links-go-through-an-allow-list.md) | `ui::links::open` opens exact pages and page prefixes that end after a path, and nothing else. Data of another person does not decide what the system opens, and a refusal is said. |
| [What the web view needs from the environment goes in `main.rs`](docs/shell/prepare-the-webview-before-gtk-starts.md) | Before GTK starts and before the branch to the login window, behind a platform `cfg` and with respect for what the environment already gives. In a development script it corrects only the machine of the programmer. |
| [A store script runs on one page and only transfers data](docs/shell/scripts-in-a-login-window.md) | Read only the Epic code page or the Steam family page. Rust selects the requests and checks the answers. The page has no command to call. |
| [A long pass saves as it goes, and a provider that cuts it off is a result](docs/shell/long-passes-save-in-batches.md) | Write in batches, stop where the provider stops you and lose nothing from before, and say why. A failure of the database does go up. |
| [A long operation takes a guard, and the guard clears the cancel flag](docs/shell/one-long-operation-at-a-time.md) | One long operation at a time, and the second one is told that the application is busy. A command that goes away leaves no cancel behind, because the guard and not the command clears the flag. |

### `docs/ui/` — the interface

| Convention | What it is about |
| --- | --- |
| [No element declares a colour: all of them come from the tokens](docs/ui/tokens-as-the-only-source-of-colour.md) | The palette and its dark variant are defined one time, in `colour_tokens!`, and an element reads `theme(cx).colours`. No literal values in a screen or in the kit, no named colours of GPUI, and no colours derived from a token. A reviewer enforces it. |
| [One state for the two view modes: the views only show](docs/ui/one-state-for-the-two-view-modes.md) | The filter, the sort and the selection live in the `LibraryScreen` entity; the table and the wall draw the positions that it gives. And a screen that makes its own divisions is not a view mode. |
| [One region scrolls, and it reaches the edges of the window](docs/ui/one-region-that-scrolls.md) | The height is divided with `flex_1()` and `min_h_0()`, and one `overflow_y_scroll` or `uniform_list` scrolls. The piece sets the maximum width and the region does not, or the space at the sides stops answering the wheel. |
| [A record with no live copy stays visible](docs/ui/record-with-no-live-copy.md) | A record with no owned store, no wishlist store and no wish added by hand stays in "What I have" with the user's state, and the answer says "it was here", never "no". |
| [The answer errs towards "you have it — check"](docs/ui/the-answer-errs-towards-you-have-it.md) | A false "no" costs money and a false "yes" costs trust: when the data cannot decide, the answer says "check" and why, and a close name is never the verdict. |
| [Every answer shows the age of its data](docs/ui/every-answer-shows-the-age-of-its-data.md) | The date line under the field, in the rail and at the foot of each answer, in relative ages, and never removed. |
| [A skin gives values to tokens, and nothing else](docs/ui/a-skin-only-sets-tokens.md) | Format 2 is typed, and format 1 is refused. Each value goes through `validate_skin` before it reaches the `Theme`. A new token goes in `colour_tokens!`, which makes `Colours::NAMES`, and a renamed one keeps its old name in `TOKEN_ALIASES`. |
| [Every text that the user reads comes from the catalogue](docs/ui/every-text-comes-from-the-catalogue.md) | `t!("area-name", variable = value)` with a literal identifier, one message for each sentence, and a count as a number. English is the source; a test examines each call against `app/i18n/en/` and demands that `es-ES` is complete. |
| [Only a list that opens is deferred](docs/ui/only-a-list-that-opens-is-deferred.md) | The list of a `Select` and the suggestions of the question use `deferred()`; a modal or a sheet does not. GPUI 0.2.2 panics on a deferred draw inside a deferred draw. The modal is the last child of its screen. |

### `docs/testing/` — the tests

| Convention | What it is about |
| --- | --- |
| [A test asserts on the structure, not on what it looks like](docs/testing/assert-on-the-structure.md) | Count the statements and do not measure their time, assert on the plan of a query and not on its time, and measure the layout with `debug_bounds` and do not look at it. A screenshot is not a test. |
| [A use case has an end-to-end test](docs/testing/a-use-case-has-an-end-to-end-test.md) | All of the window over a library on disk, with clicks, keys and text, in `app/src/ui/e2e/`. It asserts on the database and on what the window drew, and it does not go on the network. |

### Areas with no convention yet

No area is empty. The next convention goes where it belongs.

## Checks

These are the checks that CI runs. All of them must pass before you close a
phase:

```sh
cargo fmt --all --check
cargo clippy --all-targets --workspace -- -D warnings
cargo test --workspace
cargo run -p gamelibrarymanager        # the window must open
```

CI runs `cargo test --workspace` on Linux, Windows and macOS. A test that
passes on your machine can still fail on a different system.

On Linux the build needs the libraries of the login window
(`libwebkit2gtk-4.1-dev libsoup-3.0-dev libgtk-3-dev`) and of GPUI
(`libxkbcommon-dev libxkbcommon-x11-dev libxcb1-dev libwayland-dev
libfontconfig-dev libfreetype-dev libvulkan1`). Bun is not necessary.

There is one check that CI **cannot** make. It needs a desktop session
with secret-service:

```sh
cargo test -p secrets --test keyring_real -- --ignored
```
