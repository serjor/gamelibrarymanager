# Game Library Manager

A desktop application that puts in one library the games that you have in
different stores. It gives them common metadata, it removes the duplicates, and
it lets you add your own backlog status.

Local-first: all of the data lives in a SQLite file on your machine. There is no
server, there are no accounts, and no store credential leaves your computer.

## Status

The eight phases of the plan are complete: Steam, GOG, Epic, IGDB metadata,
deduplication between stores, the backlog, and the prices of the wishlist with
IsThereAnyDeal.

Since version 0.15.0 the interface is drawn with [GPUI](https://crates.io/crates/gpui),
in Rust, and not in a web view. The application is one program with no
browser engine inside its window. When you sign in to a store, its page opens
in a window of its own: the same program, started again for that one page.
The plan
[`.agents/plans/0011-gpui-migration/plan.html`](.agents/plans/0011-gpui-migration/plan.html)
records the decisions and what this version lost: there are no screen-reader
semantics, the buttons are operated with the pointer, and dates show in UTC.

Since version 0.16.0 the window opens at one question: "Do I have it?". You
type the title of a game before you buy it, and one card answers from the data
on your computer: you own it (also when a copy still waits in Review), a member
of your Steam family can lend it, Prime includes it on Luna, it is already in
your wishlist, or you do not have it. When the data cannot decide, the card says
"check" and why: a remaster or a sequel is a different game, and it is never
"you own it". On Enter it also asks IGDB which game it is and, for a game that
you do not own and do not wish, IsThereAnyDeal what it costs; that price is
shown and not kept. Each card says where it looked and how old its data is.
"On sale" sorts the wishlist into what to do with each wish, and "What I have"
shows your games with facets that need no input. Your status, rating and notes
stay in the record, optional. The plan
[`.agents/plans/0012-look-before-you-buy/plan.html`](.agents/plans/0012-look-before-you-buy/plan.html)
records the decisions.

"Lately on Steam" shows the five games you played most recently, by the
dates Steam gives for your account. Each cover says where the game came
from. Select an owned game to open its record, a borrowed game to see who
can lend it, or a game in Review to check the match. The first Steam Family
synchronisation after this update adds play dates for borrowed games.

The data updates itself. At the start and each hour while the window is open,
when a store was read more than a day ago, the stores synchronise by
themselves, then the new copies are matched, then the prices update when they
are more than 12 hours old, then Luna after a day. One switch in Utilities,
"Synchronise and update the prices when they are old", on by default, turns the
synchronisation and the prices off. A synchronisation that starts by itself
never opens the sign in of Steam: an expired session says "sign in again", and
you press "Synchronise".

You can start with Steam only. It is the one store with an official method, and
it needs your API key. You connect GOG and Epic on their own login page in the
application; your password does not come through here. Neither of the two lets
you register a third-party application. Thus you must also give the client pair
of their own launcher. That pair is public and the same for all users: the
application asks you for it so that it is not written inside the program.

Epic is the store with no public contract. It uses the private API of its
launcher, and it can stop to operate on the day that Epic decides. Thus each
connector has a switch of its own. If Epic breaks, you switch it off, and the
data that it gave stays in your library with your notes and your status.

The IGDB metadata is optional. Without it the library operates in the same way,
with the records made from the title of the store. That includes the
deduplication between stores. On the day that you configure IGDB, those records
get their metadata in place and keep the status that you wrote on them.

With IGDB, the record of a game also says how long it takes: the main story,
the story with extras, and all of it, as the players report it to IGDB. The
IGDB pass asks for these durations at its end, 500 records in one request, and
asks again after thirty days, because the figures of a new game move. When you
open the record of a game, it asks IGDB again for that game: what the pass kept
shows at once, and the answer replaces it.

The prices are also optional, and for the same reason. With an ITAD key — which
is free — and your country, each wished-for game shows what it costs today, the
store that sells it, and the lowest price that it has had. "On sale" puts each
wish in a group: you already have it, you can play it without buying it, it is
at its lowest price now, it was lower before, full price, or no price. Without
the key the list is still there, only with no prices. The prices are a use case
of their own, and a synchronisation does not ask for them: a question to a
third party about what something costs must not prevent your Steam
synchronisation. The automatic update runs the two one after the other, and
the button stays.

Amazon Luna is optional too, and it needs no credential at all. You select your
country in Utilities, and the application reads the catalogue of Luna that
Prime includes, as the web page of Luna does with no session. Then each
wished-for game that is in that catalogue says "On Luna", with a link to its
page: you can play it today, and you do not need to buy it. Luna is not a store
here. It gives no copy, and a game that leaves the catalogue at the end of the
month does not leave your library. The match is by title and it is exact, thus
an edition with a different name can miss the mark; a false mark would be
worse. Luna has no public API, and the endpoint of its web page can change any
day. When it fails, the marks of the last catalogue stay and nothing else
stops. Amazon selects the catalogue from your connection, not from the country
that you select.

Steam Family is optional too. When you switch it on in Utilities, each
wished-for game that a member of your Steam family owns, and can lend to you,
says "Steam Family" with the names of the owners. That includes a wish of GOG,
of Epic or a wish that you added by hand: the match is by the Steam appid, then
by IGDB, then by the exact title. The family is read again at each
synchronisation, after the stores.

Steam Family needs a Steam store session. Sign in on the Steam page when the
application asks you to. The separate window checks the account and asks Steam
for the family and its shared games. The cookies stay in that window. The
application uses your Steam API key to get the public names of the owners.
If you used a version before 0.15.0, sign in again.

If the session expires, press "Synchronise" in Utilities to sign in again.
An automatic synchronisation never opens a sign-in window. If you close the
window or Steam gives an incomplete answer, the last list stays available.
Switching Steam Family off or disconnecting Steam removes the session and the
list. The shared games give you marks on wishes. They add no copies to your
library.

The interface is in English and in Spanish of Spain. Utilities offers
"Language": System, which reads the language of your operating system, or one
language by its own name. The change applies at once, and the prices and the
numbers take the form of that language: `€15.99` in English, `15,99 €` in
Spanish. You can translate the application into your language with no Rust:
[`TRANSLATING.md`](TRANSLATING.md) tells how, on Weblate, on Crowdin or with a
pull request.

You can change how the application looks. Utilities offers Light, Dark or
System, and a skin: Default and ten included skins, each with a light and a
dark mode. A skin changes the colours, the fonts and the corners, and never the
layout. You can also write a skin, a small JSON file, and put it in the skins
folder. [`SKINS.md`](SKINS.md) tells how. The application examines each skin
before it applies it, and a skin with text that is hard to read is refused
with the reason. Version 0.15.0 reads skins of format 2 only: a skin written
for an earlier version must be written again.

None of these credentials leaves your computer. They live in the keyring of the
system, or in an encrypted file if your desktop has no keyring.

The complete plan, with the decisions made and the alternatives refused, is in
[`.agents/plans/0001-game-library-manager/plan.html`](.agents/plans/0001-game-library-manager/plan.html).

## Install

Each version has a release on the
[releases page](https://github.com/serjor/gamelibrarymanager/releases) with
the files for each system:

| System | File |
| --- | --- |
| Windows | The file that ends in `_x64-setup.exe`. |
| Linux | The file that ends in `.AppImage`. |
| macOS | The file that ends in `.dmg`. |

On Linux, install WebKitGTK 4.1 from your distribution. The AppImage uses
the system libraries and their helper programs together. On Ubuntu and Debian
the package is `libwebkit2gtk-4.1-0`. On Arch and CachyOS it is `webkit2gtk-4.1`.
Make the AppImage executable and start it:

```sh
chmod +x ./*.AppImage
./*.AppImage
```

The release also has a `.msi` for Windows and a `.deb` for Linux. There is no
`.rpm` now. The names of the files changed with version 0.15.0, because
[`cargo-packager`](https://github.com/crabnebula-dev/cargo-packager) makes them
and not the bundler of Tauri.

A tag `v*` starts `release.yml`, which makes the release as a draft. When the
release has the Windows installer, the `.msi` and the AppImage, the workflow
publishes it. If one of the three is missing, the release stays a draft and the
workflow fails.
The configuration of the installers is in `[package.metadata.packager]` of
[`app/Cargo.toml`](app/Cargo.toml).

## Development

You need stable Rust. On Linux you also need the libraries of the sign in
window and of GPUI:

```sh
sudo apt-get install -y libwebkit2gtk-4.1-dev libsoup-3.0-dev libgtk-3-dev \
  libxkbcommon-dev libxkbcommon-x11-dev libxcb1-dev libwayland-dev \
  libfontconfig-dev libfreetype-dev libvulkan1
```

The first three are for the sign in windows of the stores, which use the web
view of the system. The others are for GPUI. Bun and Node are not necessary.

```sh
cargo run -p gamelibrarymanager
```

`Cargo.lock` holds `libc` at 0.2.189 and `mio` at 1.2.2. Do not update the two:
`xattr` 0.2.3, which `gpui` 0.2.2 uses, does not compile with a later `libc`.

On Wayland with the NVIDIA driver, the DMA-BUF renderer of WebKitGTK can stop a
sign in window with `Error 71 (Protocol error) dispatching to Wayland display`.
This is about the sign in windows only: GPUI draws the main window. The
program turns that renderer off itself, in `app/src/main.rs`, before GTK
starts. If you want the renderer, start the program with
`WEBKIT_DISABLE_DMABUF_RENDERER=0`.

These are the checks. CI runs the first three; the last one needs a desktop:

```sh
cargo fmt --all --check
cargo clippy --all-targets --workspace -- -D warnings
cargo test --workspace
cargo run -p gamelibrarymanager        # the window must open
```

The only check that CI cannot make needs a desktop session with secret-service:

```sh
cargo test -p secrets --test keyring_real -- --ignored
```

### Build for Windows from Linux

You can make the Windows executable on Linux, with no Windows machine.
[`cargo-xwin`](https://github.com/rust-cross/cargo-xwin) downloads the Windows
SDK, and `clang`, `lld` and `llvm` do the compilation and the link. Install the
three from your distribution, and then:

```sh
rustup target add x86_64-pc-windows-msvc
cargo install --locked cargo-xwin
cargo xwin build --release -p gamelibrarymanager --target x86_64-pc-windows-msvc
```

The result is
`target/x86_64-pc-windows-msvc/release/gamelibrarymanager.exe`. It is the
complete application in one file. The sign in windows of the stores use the
WebView2 that Windows 10 and 11 already have. It is not an installer. Use this
build to test on Windows; the release workflow makes the installers that people
download.

This build was not run after the change to GPUI in version 0.15.0. Before
that version it was made with the Tauri command line.

## Architecture

| Crate | Responsibility |
| --- | --- |
| `crates/domain` | The entities and the rules. No network, no database, no interface. CI examines this. |
| `crates/storage` | SQLite and the migrations. All of the SQL of the project is here. |
| `crates/connectors` | The stores (Steam, GOG, Epic), only authentication and lists. Never downloads. |
| `crates/metadata` | The external providers: records (IGDB), prices (ITAD) and the Luna catalogue. |
| `crates/secrets` | The native keyring of the operating system. |
| `app` | The application: the use cases in `src/commands/` and `src/login/`, which control and do not decide, and the interface in GPUI in `src/ui/`, with the logic of the screens in `src/view/`. |

### Why this is a desktop application and not a web application

Steam is the one store of the three with an official method to read your
library. GOG and Epic have no public API, and you can defend their
authentication only if it runs on your machine. A server that kept those tokens
would disobey their terms of use, would be a target for an attack, and one IP
block would stop the service for all of the users at the same time. That is why
Playnite, Heroic and Lutris are desktop applications, and that is why this
application is one too.

## Licence

GPL-3.0-or-later. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
