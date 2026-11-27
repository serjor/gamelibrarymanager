# 🎯 A script in a store login window runs on one page and carries no logic

## 💡 Convention

Some stores do not hand the authorisation code back in the address. Epic answers
a JSON document, and the Steam store gives its token in the body of one page.
Thus the page has to be read, and reading a page means running a script of ours
inside a site that is not ours. That is allowed, under three conditions that are
not negotiable:

1. **One page only.** The script runs on the address that mints the code or the
   token, and nowhere else. The page where the user types their password is
   never touched. The check lives in Rust, before the script is even sent.
2. **No logic in the script.** It hands the text of the page over and stops.
   Whatever has to be understood is understood in Rust, in the connector, where
   there are tests. The shape of that answer is exactly what will change the
   day the store moves, and a string of JavaScript is the one place where
   nothing would catch it.
3. **No commands for the remote page.** The web view has no IPC handler, thus
   the page has no function of ours to call. The window is also a process of
   its own, with no library and no store of secrets. It is deliberate and it
   stays that way.

When the address does carry the code —GOG— none of this applies: watching the
navigation is enough and no script is injected at all. Reading the page is the
exception, not the way logins are done here.

The window has one more duty: it must always end. A login resolves through the
right page **or** through the window being closed, and the two ways can fire
almost together. Each way calls `finish`, which writes one line and ends the
process, thus the answer is given once and only once.

## 🏆 Benefits

- The password of the user never shares a page with code of this project, which
  is the promise the whole design of the login rests on.
- Parsing in Rust means the answer of the store has tests, fixtures and a
  compiler. In the script it would have none of the three.
- A window that ends at its first answer is a window that cannot answer twice,
  and a window that always answers is a use case that never hangs forever.
- Telling the ways a login ends apart —code, unreadable page, closed window,
  a window that could not open— is what lets the message say something useful
  instead of "failed".

## 👀 Examples

### ✅ Good

The script is one expression, and it only goes out on the right page:

```rust
const READ_BODY: &str = "document.body ? document.body.innerText : null";

Event::UserEvent(Message::Loaded(url)) => {
    let reads = match &request {
        // Only the page that carries the code. Everything that the
        // user goes through to sign in is left alone.
        WindowRequest::Epic { .. } => EpicConnector::is_authorization_page(&url),
        WindowRequest::SteamToken => SteamConnector::is_token_page(&url),
        _ => false,
    };
    if reads {
        let answer = proxy.clone();
        let asked = webview.evaluate_script_with_callback(READ_BODY, move |result| {
            send(&answer, Message::Body(result));
        });
        /* … */
    }
}
```

The understanding happens in Rust, and it is tested:

```rust
fn code_from_eval(result: &str) -> Option<String> {
    let body: String = serde_json::from_str(result).ok()?;
    EpicConnector::code_from_body(&body)
}
```

The ways out are told apart, so the message can be acted on:

```rust
pub enum WindowOutcome {
    Code { code: String },
    Token { token: String, steam_id: Option<String>, expires_at: Option<i64> },
    Unreadable,
    Closed,
    TimedOut,
    Forgotten,
    Failed { reason: String },
    Cancelled,
}
```

### ❌ Bad

```rust
// Sent on every page, including the one with the password field.
Event::UserEvent(Message::Loaded(_)) => {
    let _ = webview.evaluate_script_with_callback(READ_BODY, /* … */);
}
```

```js
// Logic in the script: the shape of the answer of the store lives in a string
// that no test ever runs.
JSON.parse(document.body.innerText).authorizationCode || null
```

```rust
// One way out only. Closing the login window leaves the use case hanging for
// ever, with no window and no error.
Event::UserEvent(Message::Done(outcome)) => finish(outcome),
_ => {}
```

```rust
// An IPC handler hands a function of the application to a remote page. There
// is no reason it would ever need one.
builder.with_ipc_handler(|request| { /* … */ })
```

## 🧐 Real world examples

- [`app/src/login/window.rs`](../../app/src/login/window.rs) — `READ_BODY`,
  the page check before `evaluate_script_with_callback`, `code_from_eval` and
  `page_from_eval` with their tests, and the GOG branch, which has a navigation
  handler and no script. The builder of the web view has no IPC handler.
- [`app/src/login/mod.rs`](../../app/src/login/mod.rs) — `WindowOutcome`, and
  `request_code` and `token_from_outcome`, which turn each way out into what
  the user reads.
- [`crates/connectors/src/epic/mod.rs`](../../crates/connectors/src/epic/mod.rs)
  — `is_authorization_page` and `code_from_body`, which is where the tests are.
- [`crates/connectors/src/steam/family.rs`](../../crates/connectors/src/steam/family.rs)
  — `TOKEN_PAGE`, `is_token_page` and `token_from_page`, the same division for
  the token of the Steam store.

## 🔗 Related agreements

- [A login window runs in a process of its own](login-windows-run-in-their-own-process.md)
  — why the remote page has nothing to reach.
- [Every address that the interface opens goes through an allow-list](links-go-through-an-allow-list.md)
  — minimum privilege applied to what the interface opens.
- [No store credential goes inside the binary](../connectors/credentials-outside-the-binary.md)
  — the password of a store never comes through code of this project.
