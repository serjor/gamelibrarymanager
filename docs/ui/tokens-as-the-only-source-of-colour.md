# 🎯 No element declares a colour: all of them come from the tokens

## 💡 Convention

All of the colours of the interface are defined **one time**, in the
`colour_tokens!` block of [`app/src/ui/theme.rs`](../../app/src/ui/theme.rs).
Each line of the block is one token: its field, the name that a skin file uses,
its value in the light mode and its value in the dark mode.

The tokens in use are the `Theme` global of GPUI. A screen, a control of the
kit or a shared piece reads it with `theme(cx)` and names the **purpose**:
`theme(cx).colours.surface`, `.text_muted`, `.status_playing`. After that, no
element writes a colour.

The preference of the user — Light, Dark or System — and the appearance of the
window decide the mode. `AppView::apply_theme` makes the `Theme` and puts it
in the global. A skin can give other values to the tokens, through
`Skin::apply`. The tokens stay the only source of colour; only their values
come from another place. See
[A skin gives values to tokens, and nothing else](a-skin-only-sets-tokens.md).

A colour that is not a token does not exist. That includes the colours that
look harmless:

- The literal values (`rgb(0xb42318)`, `rgba(0x00000080)`, `hsla(…)`).
- The colours that GPUI gives by name (`gpui::black()`, `gpui::white()`,
  `gpui::red()`), which have one value in the two modes.
- A colour that an element calculates from a token (a token with a different
  alpha, a mix of two tokens). If the interface needs that colour, it is a new
  token, with a name, a light value and a dark value. The scrim under a dialog
  is the token `scrim`, and not `text` with an alpha.

`opacity` on an element is not a colour: a disabled button keeps its tokens
and shows them at one half.

The fonts and the corners obey the same rule: `theme.font`,
`theme.font_display`, `theme.font_mono`, and `theme.radius_s`, `radius_m`,
`radius_l`. The type scale (`T_XS` to `T_2XL`) and the spacing (`E_1` to
`E_8`) are constants of the same file. A skin does not change them.

No test enforces the rule: a reviewer does, with this search.

```sh
rg -n 'rgba?\(|hsla?\(|gpui::(black|white|red|green|blue|yellow)\(' app/src/ui --glob '!theme.rs'
```

It must give back no line outside a test module.

## 🏆 Benefits

- **You change the dark mode in one place.** A `rgb(0xb42318)` in the middle of
  a screen makes you find it by hand when you adjust the dark mode, and makes
  sure that you do not adjust one of them. With tokens, the third column of the
  block is the complete list of what to decide.
- **You can measure the contrast.** If the colour of the text and the colour of
  its background are tokens, a test can read the two and calculate the ratio.
  With colours in many places, each place is a new condition.
- **The names say what each colour is for, not how it looks.**
  `status_playing` survives a change of the blue; `light_blue` does not.
- **A skin reaches all of the interface.** A literal colour in one screen is a
  piece that stays as it was when the user selects a skin.
- **To keep the accent apart from the semantic colours prevents a loud
  interface.** The accent shows where you are; the `status_*` tokens say what
  each game is. When they mix, the screen shows four urgent things at the same
  time.

## 👀 Examples

### ✅ Good

The token is defined one time, with its two values:

```rust
colour_tokens! {
    error => "error", 0xb42318ff, 0xff9c91ff;
    surface_error => "surface-error", 0xfcebeaff, 0x4b2523ff;
    status_playing => "status-playing", 0x075b7aff, 0x83d0edff;
}
```

The control names the purpose:

```rust
/// A message that something failed.
pub fn error_text(text: impl Into<SharedString>, cx: &App) -> Div {
    let theme = theme(cx);
    div()
        .px(E_4)
        .py(E_3)
        .rounded(theme.radius_m)
        .bg(theme.colours.surface_error)
        .text_size(T_M)
        .text_color(theme.colours.error)
        .child(text.into())
}
```

The control does not know the colour of an error. It knows that it is an error.

### ❌ Bad

```rust
pub fn error_text(text: impl Into<SharedString>, cx: &App) -> Div {
    let dark = theme(cx).mode == Mode::Dark;
    div()
        .bg(gpui::white())
        .text_color(if dark { rgb(0xff9c91) } else { rgb(0xb42318) })
        .child(text.into())
}

// And in a different file, the layer under a dialog:
div().bg(theme(cx).colours.text.opacity(0.45))
```

These are three problems in ten lines. The colour of the error lives in a
control and not in the block, thus the block stops being the list of what to
decide, and a skin cannot reach it. `gpui::white()` is not the surface of the
application: in the dark mode the message is a white box. And the layer is a
colour with no name, which no test of the contrast can read.

## 🧐 Real world examples

- [`app/src/ui/theme.rs`](../../app/src/ui/theme.rs) defines the light and the
  dark value of each token in `colour_tokens!`. That includes the semantic
  colours of the game status and the scrim of the record sheet. The macro also
  makes `Colours::NAMES`, `get` and `set`, and the test
  `each_token_has_a_name_and_the_name_reaches_it` examines them.
- [`app/src/ui/kit/mod.rs`](../../app/src/ui/kit/mod.rs) — `Button`,
  `checkbox`, `badge`, `card` and `modal` take each colour from `theme(cx)`. A
  screen does not style a button itself.
- [`app/src/ui/app.rs`](../../app/src/ui/app.rs) — `apply_theme` makes the
  `Theme` from the preferences and the appearance of the window, and
  `observe_window_appearance` calls it again when the system changes its mode.
- [`app/src/skin/contrast.rs`](../../app/src/skin/contrast.rs) —
  `CONTRAST_PAIRS` names each text token and the surface that it is on, and
  `check_contrast` calculates the ratio. The test
  `the_default_skin_keeps_its_contrast_in_the_two_modes` in
  [`app/src/skin/tests.rs`](../../app/src/skin/tests.rs) examines the tokens
  of this file. It can do that exactly because the two colours are tokens.
- [`app/assets/skins/`](../../app/assets/skins/) holds the included skins. They
  are JSON with values for the tokens, and the only colour literals outside
  `theme.rs`.
- The plan `.agents/plans/0002-rediseno-ui/plan.html` closed its phase 1 with
  this rule as its criterion, when the tokens were CSS variables. The plan
  `.agents/plans/0011-gpui-migration/plan.html` records the move to Rust.

## 🔗 Related agreements

- [A test asserts on the structure, not on what it looks like](../testing/assert-on-the-structure.md)
  — why the contrast is calculated and is not seen in a screenshot.
- [One state for the two view modes](one-state-for-the-two-view-modes.md)
  — the same idea applied to state and not to colour: one source, many users.
- [A skin gives values to tokens, and nothing else](a-skin-only-sets-tokens.md)
  — how a skin changes the values without a second source of colour.
- [`AGENTS.md`](../../AGENTS.md) — the index of all of the conventions.
