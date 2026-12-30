# 🎯 A store script runs on one page and only transfers data

## 💡 Convention

The password page must never run a script of this project. Epic sends a
code on a separate page. Steam Family needs two requests from the signed-in
store. The following limits apply to both stores.

1. **One page per store.** Check the address in Rust before sending a script.
   For Steam, check the current address again when the script runs. A
   navigation can start after the page load event.
2. **Transfer only the data that the application needs.** Epic gives the
   text of its code page. On the family management page, Steam gives the
   public Steam ID and two binary replies. Rust checks the ID before any
   family request. Rust builds the two URLs, checks both status codes and
   reads the messages. The script can only make same-origin requests.
   It refuses redirects. Cookies stay in the web view.
3. **No commands for the remote page.** The web view has no IPC handler.
   The window process has no library and no store of secrets. A fixed
   document title tells the window when a request ends. The title carries
   no data. Rust reads the reply only for the expected step.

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

The window checks the page before it reads the Epic code.

```rust
WindowRequest::Epic { .. } if EpicConnector::is_authorization_page(&url) => {
    let answer = proxy.clone();
    if webview
        .evaluate_script_with_callback(READ_BODY, move |result| {
            send(&answer, Message::Body(result));
        })
        .is_err()
    {
        finish(WindowOutcome::Unreadable);
    }
}
```

Rust reads the code. The tests cover both layers of JSON.

```rust
fn code_from_eval(result: &str) -> Option<String> {
    let body: String = serde_json::from_str(result).ok()?;
    EpicConnector::code_from_body(&body)
}
```

Only the correct Steam account can start the first request.

```rust
Self::Account => {
    verify_account(result, steam_id)?;
    *self = Self::Group;
    fetch(view, group_request(steam_id), GROUP_READY)?;
    return Ok(None);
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

- [`app/src/login/window.rs`](../../app/src/login/window.rs) — the sign-in
  redirect at line 207 and `code_from_eval` at line 299.
- [`app/src/login/window/steam.rs`](../../app/src/login/window/steam.rs) —
  `verify_account` at line 45 and the two address checks in `script` at line 62.
- [`app/src/login/window/steam.js`](../../app/src/login/window/steam.js) —
  `fetch` at line 5 and the fixed title after the read.
- [`crates/connectors/src/steam/family.rs`](../../crates/connectors/src/steam/family.rs)
  — `store_page` at line 48 and `parse_group` at line 139.
- [`app/src/login/mod.rs`](../../app/src/login/mod.rs) —
  `family_from_outcome` at line 367 gives the reason in the user's language.

## 🔗 Related agreements

- [A login window runs in a process of its own](login-windows-run-in-their-own-process.md)
  — why the remote page has nothing to reach.
- [Every address that the interface opens goes through an allow-list](links-go-through-an-allow-list.md)
  — minimum privilege applied to what the interface opens.
- [No store credential goes inside the binary](../connectors/credentials-outside-the-binary.md)
  — the password of a store never comes through code of this project.
