//! The skin file, format 2, and its examination.
//!
//! Format 1 gave text values to the custom properties of a stylesheet. There
//! is no stylesheet now: the interface is drawn with GPUI and reads typed
//! tokens. Format 2 is thus typed too. A colour is `#rrggbb` or `#rrggbbaa`,
//! a corner is a number of pixels, and a font is the name of a family that
//! the program includes. The shadows, the motion, the spaces and the text
//! sizes are not in the format: a skin cannot change them.

use gpui::{Rgba, px};
use serde_json::{Map, Value};

use super::contrast::check_contrast;
use crate::commands::skins::MAX_SKIN_BYTES;
use crate::ui::fonts::FAMILIES;
use crate::ui::theme::{Colours, Mode, Theme};

/// The version of the format that this program reads.
pub const SKIN_FORMAT: u64 = 2;
/// The longest name of a skin or of its author, in characters.
pub const MAX_LABEL: usize = 60;
/// The limits of a corner, in pixels.
pub const RADIUS_MIN: f32 = 0.0;
pub const RADIUS_MAX: f32 = 24.0;
/// What a skin writes in `fonts` to name the font of the Default skin.
pub const DEFAULT_FONT_NAME: &str = "default";

/// Old token name → current token name. It is empty until a token changes its
/// name: a skin written for the old name must continue to work.
pub const TOKEN_ALIASES: &[(&str, &str)] = &[];

const TOP_LEVEL: &[&str] = &[
    "$schema", "format", "id", "name", "author", "fonts", "radius", "light", "dark",
];

/// The colours that a skin gives for one mode. A token that is not here keeps
/// the value of the Default skin.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartialColours(Vec<(&'static str, Rgba)>);

impl PartialColours {
    /// The value that the skin gives to a token, if it gives one.
    pub fn get(&self, name: &str) -> Option<Rgba> {
        self.0
            .iter()
            .find(|(token, _)| *token == name)
            .map(|(_, value)| *value)
    }

    /// Each token that the skin gives, with its value.
    pub fn iter(&self) -> impl Iterator<Item = (&'static str, Rgba)> + '_ {
        self.0.iter().copied()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Puts the values of the skin on a complete set of colours.
    pub fn overlay(&self, colours: &mut Colours) {
        for (token, value) in &self.0 {
            colours.set(token, *value);
        }
    }

    fn insert(&mut self, token: &'static str, value: Rgba) {
        match self.0.iter_mut().find(|(name, _)| *name == token) {
            Some(entry) => entry.1 = value,
            None => self.0.push((token, value)),
        }
    }
}

/// The three fonts. `None` is the font of the Default skin. A name is always
/// one of `crate::ui::fonts::FAMILIES`: a skin cannot bring a font file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SkinFonts {
    pub body: Option<&'static str>,
    /// The font of the titles.
    pub display: Option<&'static str>,
    /// The font of the figures.
    pub mono: Option<&'static str>,
}

/// The three corners, in pixels. `None` is the corner of the Default skin.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SkinRadius {
    pub s: Option<f32>,
    pub m: Option<f32>,
    pub l: Option<f32>,
}

/// A skin that passed the examination.
#[derive(Clone, Debug, PartialEq)]
pub struct Skin {
    pub id: String,
    /// The name that the selector shows.
    pub name: String,
    pub author: Option<String>,
    pub fonts: SkinFonts,
    pub radius: SkinRadius,
    pub light: PartialColours,
    pub dark: PartialColours,
}

impl Skin {
    /// The colours that the skin gives for one mode.
    pub fn colours(&self, mode: Mode) -> &PartialColours {
        match mode {
            Mode::Light => &self.light,
            Mode::Dark => &self.dark,
        }
    }

    /// The tokens of one mode with this skin: the tokens of the Default skin,
    /// and on them each value that the skin gives.
    pub fn apply(&self, mode: Mode) -> Theme {
        let mut theme = Theme::standard(mode);
        self.colours(mode).overlay(&mut theme.colours);
        if let Some(family) = self.fonts.body {
            theme.font = family.into();
        }
        if let Some(family) = self.fonts.display {
            theme.font_display = family.into();
        }
        if let Some(family) = self.fonts.mono {
            theme.font_mono = family.into();
        }
        if let Some(radius) = self.radius.s {
            theme.radius_s = px(radius);
        }
        if let Some(radius) = self.radius.m {
            theme.radius_m = px(radius);
        }
        if let Some(radius) = self.radius.l {
            theme.radius_l = px(radius);
        }
        theme
    }

    /// The text of the selector for a skin of another person: the name, and
    /// the author if the file gives one.
    pub fn label(&self) -> String {
        match &self.author {
            Some(author) => format!("{} · {author}", self.name),
            None => self.name.clone(),
        }
    }
}

/// Reads a colour in one of the two forms that a skin accepts, `#rrggbb` and
/// `#rrggbbaa`, or gives `None`.
pub fn parse_colour(value: &str) -> Option<Rgba> {
    let digits = value.trim().strip_prefix('#')?;
    if !(digits.len() == 6 || digits.len() == 8) || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |at: usize| {
        u8::from_str_radix(&digits[at..at + 2], 16)
            .map(|byte| f32::from(byte) / 255.0)
            .ok()
    };
    Some(Rgba {
        r: byte(0)?,
        g: byte(2)?,
        b: byte(4)?,
        a: if digits.len() == 8 { byte(6)? } else { 1.0 },
    })
}

fn token_name(key: &str) -> Option<&'static str> {
    let key = TOKEN_ALIASES
        .iter()
        .find(|(old, _)| *old == key)
        .map_or(key, |(_, current)| *current);
    Colours::NAMES.iter().copied().find(|name| *name == key)
}

fn read_colours(
    block: &Value,
    mode: &str,
    warnings: &mut Vec<String>,
) -> Result<PartialColours, String> {
    let Value::Object(block) = block else {
        return Err(t!("skin-mode-not-object", mode = mode));
    };
    let mut colours = PartialColours::default();
    for (key, value) in block {
        let Some(token) = token_name(key) else {
            warnings.push(t!("skin-unknown-token", mode = mode, key = key));
            continue;
        };
        let Value::String(text) = value else {
            return Err(t!("skin-colour-not-string", mode = mode, key = key));
        };
        let Some(colour) = parse_colour(text) else {
            return Err(t!(
                "skin-bad-colour",
                mode = mode,
                key = key,
                value = text
            ));
        };
        colours.insert(token, colour);
    }
    Ok(colours)
}

fn read_label(data: &Map<String, Value>, field: &str) -> Result<Option<String>, String> {
    let Some(value) = data.get(field) else {
        return Ok(None);
    };
    let text = match value {
        Value::String(text) if !text.trim().is_empty() => text.trim(),
        _ => return Err(t!("skin-field-not-text", field = field)),
    };
    if text.chars().count() > MAX_LABEL {
        return Err(t!("skin-field-too-long", field = field, max = MAX_LABEL));
    }
    // The selector shows the label on one line.
    if text.chars().any(char::is_control) {
        return Err(t!("skin-field-not-one-line", field = field));
    }
    Ok(Some(text.to_string()))
}

fn read_fonts(value: Option<&Value>, warnings: &mut Vec<String>) -> Result<SkinFonts, String> {
    let mut fonts = SkinFonts::default();
    let Some(value) = value else {
        return Ok(fonts);
    };
    let Value::Object(block) = value else {
        return Err(t!("skin-fonts-not-object"));
    };
    for (slot, family) in block {
        let target = match slot.as_str() {
            "body" => &mut fonts.body,
            "display" => &mut fonts.display,
            "mono" => &mut fonts.mono,
            _ => {
                warnings.push(t!("skin-unknown-font-slot", slot = slot));
                continue;
            }
        };
        *target = match family {
            Value::String(name) if name == DEFAULT_FONT_NAME => None,
            Value::String(name) => match FAMILIES.iter().find(|bundled| *bundled == name) {
                Some(bundled) => Some(*bundled),
                None => {
                    return Err(t!(
                        "skin-font-not-bundled",
                        slot = slot,
                        value = format!("\"{name}\"")
                    ));
                }
            },
            other => {
                return Err(t!(
                    "skin-font-not-bundled",
                    slot = slot,
                    value = other.to_string()
                ));
            }
        };
    }
    Ok(fonts)
}

fn read_radius(value: Option<&Value>, warnings: &mut Vec<String>) -> Result<SkinRadius, String> {
    let mut radius = SkinRadius::default();
    let Some(value) = value else {
        return Ok(radius);
    };
    let Value::Object(block) = value else {
        return Err(t!("skin-radius-not-object"));
    };
    for (size, amount) in block {
        let target = match size.as_str() {
            "s" => &mut radius.s,
            "m" => &mut radius.m,
            "l" => &mut radius.l,
            _ => {
                warnings.push(t!("skin-unknown-corner", size = size));
                continue;
            }
        };
        let Some(pixels) = amount.as_f64() else {
            return Err(t!(
                "skin-radius-not-number",
                size = size,
                value = amount.to_string()
            ));
        };
        if !(f64::from(RADIUS_MIN)..=f64::from(RADIUS_MAX)).contains(&pixels) {
            return Err(t!(
                "skin-radius-outside",
                size = size,
                value = amount.to_string(),
                min = RADIUS_MIN.to_string(),
                max = RADIUS_MAX.to_string()
            ));
        }
        *target = Some(pixels as f32);
    }
    Ok(radius)
}

fn is_id(id: &str) -> bool {
    (1..=40).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Reads the text of a skin file and examines all of it.
///
/// `Ok` gives the skin and the warnings: what the file has and this version
/// ignores. `Err` gives the reason why the file is not applied, in words for
/// the author of the skin. The contrast is measured in each mode with the
/// values of the skin on the values of the Default skin.
pub fn validate_skin(text: &str) -> Result<(Skin, Vec<String>), String> {
    if text.len() as u64 > MAX_SKIN_BYTES {
        return Err(t!("skin-file-too-large", size = MAX_SKIN_BYTES / 1024));
    }
    let Ok(data) = serde_json::from_str::<Value>(text) else {
        return Err(t!("skin-not-json"));
    };
    let Value::Object(data) = data else {
        return Err(t!("skin-not-object"));
    };
    match data.get("format") {
        Some(format) if format.as_u64() == Some(SKIN_FORMAT) => {}
        Some(format) if format.as_u64() == Some(1) => {
            return Err(t!("skin-format-old", format = SKIN_FORMAT));
        }
        format => {
            return Err(t!(
                "skin-format-unsupported",
                found = format.unwrap_or(&Value::Null).to_string(),
                format = SKIN_FORMAT
            ));
        }
    }
    let id = match data.get("id") {
        Some(Value::String(id)) if is_id(id) => id.clone(),
        _ => return Err(t!("skin-bad-id")),
    };
    let name = read_label(&data, "name")?
        .ok_or_else(|| t!("skin-field-not-text", field = "name"))?;
    let author = read_label(&data, "author")?;

    let mut warnings = Vec::new();
    for key in data.keys() {
        if !TOP_LEVEL.contains(&key.as_str()) {
            warnings.push(t!("skin-unknown-field", key = key, format = SKIN_FORMAT));
        }
    }

    let fonts = read_fonts(data.get("fonts"), &mut warnings)?;
    let radius = read_radius(data.get("radius"), &mut warnings)?;

    let mut read_mode = |mode: Mode, name: &str| -> Result<PartialColours, String> {
        let block = data
            .get(name)
            .ok_or_else(|| t!("skin-mode-missing", mode = name))?;
        let colours = read_colours(block, name, &mut warnings)?;
        let mut complete = Theme::standard(mode).colours;
        colours.overlay(&mut complete);
        match check_contrast(&complete, mode) {
            Some(problem) => Err(problem),
            None => Ok(colours),
        }
    };
    let light = read_mode(Mode::Light, "light")?;
    let dark = read_mode(Mode::Dark, "dark")?;

    Ok((
        Skin {
            id,
            name,
            author,
            fonts,
            radius,
            light,
            dark,
        },
        warnings,
    ))
}
