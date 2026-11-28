# 🎯 A skin gives values to tokens, and nothing else

## 💡 Convention

A skin is a JSON file that gives values to the tokens of
[`app/src/ui/theme.rs`](../../app/src/ui/theme.rs). It gives nothing else: no
code, no layout, no text, no image, no font file.

The file has format 2, and format 2 is **typed**. A colour is `#rrggbb` or
`#rrggbbaa`. A font is the name of a family that the program includes. A corner
is a number of pixels from 0 to 24. The shadows, the motion, the spacing, the
text sizes and the line heights are not in the format: a skin cannot change
them.

Three rules follow from this:

1. **Each value goes through `validate_skin` before it reaches the `Theme`.**
   The validator turns the text of the file into typed values — an `Rgba`, a
   name from `FAMILIES`, an `f32` in its limits — and it measures the contrast.
   After the validator there is no text of the skin in the interface: `Skin`
   holds values, and `Skin::apply` puts them on `Theme::standard(mode)`. That
   applies to the included skins too: they go through the same validator, and
   a test refuses an included skin that gets a warning.
2. **A new colour token goes in `colour_tokens!`.** The macro makes
   `Colours::NAMES`, and the validator accepts the names of that list. Tests
   then fail until the token is complete: `SKINS.md` must name it, and each
   included skin must give it in the two modes.
3. **A token that changes its name keeps the old name in `TOKEN_ALIASES`.**
   The names of the tokens are a contract with persons outside this
   repository. A skin written for the old name must continue to work.

The format itself has a version. A file with `"format": 1` is refused, with a
message that points to `SKINS.md`. Format 1 gave text values to the custom
properties of a stylesheet, and there is no stylesheet now. The program does
not read those values in Rust: see the plan
`.agents/plans/0011-gpui-migration/plan.html`.

## 🏆 Benefits

- **A skin cannot falsify the interface.** It cannot hide a button, write a
  text or move the region that scrolls. It can only change values that the
  interface already uses for that purpose.
- **The contrast is measured before the skin is applied.** The values are
  colours with a name and a role, thus the validator knows which colour is text
  and on which surface it is.
- **A wrong value is refused with its place.** `light.accent: "red" is not a
  #rrggbb or #rrggbbaa colour` tells the author what to correct. The window
  never draws with a value that it does not understand.
- **The code of the screens stays free to change.** The elements and their
  structure are not a public API. Only the names of the tokens are, and the
  alias table protects them.
- **One validator for all skins.** The included skins have no short path. If
  one of them breaks a rule, the test fails, as it would fail for a skin of
  another person.

## 👀 Examples

### ✅ Good

A name of the file becomes a token only if `Colours::NAMES` has it, after the
alias table:

```rust
fn token_name(key: &str) -> Option<&'static str> {
    let key = TOKEN_ALIASES
        .iter()
        .find(|(old, _)| *old == key)
        .map_or(key, |(_, current)| *current);
    Colours::NAMES.iter().copied().find(|name| *name == key)
}
```

The skin puts typed values on the tokens of the Default skin:

```rust
pub fn apply(&self, mode: Mode) -> Theme {
    let mut theme = Theme::standard(mode);
    self.colours(mode).overlay(&mut theme.colours);
    if let Some(family) = self.fonts.body {
        theme.font = family.into();
    }
    /* … the other two fonts and the three corners … */
    theme
}
```

```json
{ "format": 2, "light": { "accent": "#5a1cc8" }, "radius": { "m": 0 } }
```

### ❌ Bad

```rust
// The skin keeps the text of the file, and each element reads it when it
// draws. A value that nobody examined reaches the window.
pub struct Skin {
    pub light: HashMap<String, String>,
}
div().bg(parse_colour(&skin.light["accent"]).unwrap())
```

```rust
// A font that the skin brings as a file. Now a file of another person is
// read by the text system of the application.
cx.text_system().add_fonts(vec![std::fs::read(&skin.font_path)?.into()])?;
```

```rust
// To read the values of format 1 "so that old skins still work". This is a
// parser of CSS colours, lengths and shadows with no stylesheet behind it,
// and one half of the old tokens has no place to go.
Some(format) if format.as_u64() == Some(1) => read_css_values(&data),
```

```json
{ "format": 2, "light": { "accent": "rgb(90 28 200)" }, "radius": { "m": "6px" } }
```

The last file is refused: a colour is `#rrggbb` or `#rrggbbaa`, and a corner
is a number with no unit.

## 🧐 Real world examples

- [`app/src/skin/format.rs`](../../app/src/skin/format.rs) has `SKIN_FORMAT`,
  `TOKEN_ALIASES`, `parse_colour`, `validate_skin` and `Skin::apply`.
- [`app/src/ui/theme.rs`](../../app/src/ui/theme.rs) has `colour_tokens!` and
  `Colours::NAMES`.
- [`app/src/ui/fonts.rs`](../../app/src/ui/fonts.rs) has `FAMILIES`, the only
  font names that a skin can write. The font files are in
  [`app/assets/fonts/`](../../app/assets/fonts/), each family with its
  `OFL.txt`.
- [`app/src/skin/tests.rs`](../../app/src/skin/tests.rs) —
  `all_that_is_not_a_colour_of_the_format_is_refused`,
  `each_alias_gives_a_token_and_hides_none`,
  `each_included_skin_passes_the_examination_of_a_skin_of_another_person`,
  `each_included_skin_gives_each_colour_in_the_two_modes`,
  `an_old_skin_in_the_folder_is_refused_with_the_new_reason`, and
  `the_guide_names_each_token_each_font_and_each_contrast_pair`, which
  compares `SKINS.md` with the code.
- [`app/src/skin/included.rs`](../../app/src/skin/included.rs) reads the ten
  files of [`app/assets/skins/`](../../app/assets/skins/) with `validate_skin`.
- [`app/src/commands/skins.rs`](../../app/src/commands/skins.rs) reads the
  skins folder and parses nothing: the validator stays in one place.
- [`SKINS.md`](../../SKINS.md) is the guide for the authors of skins.

## 🔗 Related agreements

- [No element declares a colour: all of them come from the tokens](tokens-as-the-only-source-of-colour.md)
  — the tokens are the only source of colour, and a skin only changes their
  values.
- [A test asserts on the structure, not on what it looks like](../testing/assert-on-the-structure.md)
  — why the contrast of a skin is calculated and not seen.
- [`AGENTS.md`](../../AGENTS.md) — the index of all of the conventions.
