//! The contrast of a skin, calculated and not seen.
//!
//! The tokens have a name and a role, thus the examination knows which colour
//! is text and on which surface it is. The ratio is the one of WCAG 2.

use gpui::Rgba;

use crate::ui::theme::{Colours, Mode};

/// A text token, the surface that it is on, and the smallest ratio that is
/// readable.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContrastPair {
    pub text: &'static str,
    pub on: &'static str,
    pub minimum: f64,
}

const fn pair(text: &'static str, on: &'static str, minimum: f64) -> ContrastPair {
    ContrastPair { text, on, minimum }
}

/// The pairs that each mode must keep readable: text on its surfaces at 4.5:1
/// (WCAG AA), and the focus ring on the page at 3:1.
pub const CONTRAST_PAIRS: &[ContrastPair] = &[
    pair("text", "background", 4.5),
    pair("text", "surface", 4.5),
    pair("text-muted", "background", 4.5),
    pair("text-muted", "surface", 4.5),
    pair("status-backlog", "background", 4.5),
    pair("status-backlog", "surface", 4.5),
    pair("status-playing", "background", 4.5),
    pair("status-playing", "surface", 4.5),
    pair("status-finished", "background", 4.5),
    pair("status-finished", "surface", 4.5),
    pair("status-abandoned", "background", 4.5),
    pair("status-abandoned", "surface", 4.5),
    pair("accent", "background", 4.5),
    pair("accent", "surface", 4.5),
    pair("accent-hover", "surface", 4.5),
    pair("archive-accent-strong", "background", 4.5),
    pair("on-accent", "accent", 4.5),
    pair("on-accent", "command-accent", 4.5),
    pair("on-accent", "command-accent-hover", 4.5),
    pair("error", "surface-error", 4.5),
    pair("price-low", "surface", 4.5),
    // The answer card of "Do I have it?": the verdict on the surface of the
    // verdict. "You own it" writes its word in the archive accent on the
    // archive surface; the other verdicts write theirs in the text colour on
    // the accent, backlog or sunken surface, and their accent colour is the
    // edge of the block, which is not text. The accents on those surfaces were
    // measured below 4.5:1 for some included skins, thus the card does not
    // use them as text.
    pair("archive-accent-strong", "archive-surface", 4.5),
    pair("text", "archive-surface", 4.5),
    pair("text", "surface-accent", 4.5),
    pair("text", "surface-backlog", 4.5),
    pair("text", "surface-sunken", 4.5),
    pair("focus", "background", 3.0),
];

/// A colour as three channels from 0 to 255 and an alpha from 0 to 1.
type Channels = [f64; 4];

fn channels(colour: Rgba) -> Channels {
    // A token holds bytes. The round makes each channel a byte again, thus
    // the ratio is the one that the author calculates from the file.
    let byte = |value: f32| (f64::from(value) * 255.0).round();
    [
        byte(colour.r),
        byte(colour.g),
        byte(colour.b),
        byte(colour.a) / 255.0,
    ]
}

fn luminance(colour: Channels) -> f64 {
    let channel = |value: f64| {
        let x = value / 255.0;
        if x <= 0.03928 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(colour[0]) + 0.7152 * channel(colour[1]) + 0.0722 * channel(colour[2])
}

fn over(top: Channels, bottom: Channels) -> Channels {
    let alpha = top[3];
    let mix = |index: usize| top[index] * alpha + bottom[index] * (1.0 - alpha);
    [mix(0), mix(1), mix(2), 1.0]
}

fn ratio(a: Channels, b: Channels) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The WCAG contrast ratio of two opaque colours.
pub fn contrast_ratio(a: Rgba, b: Rgba) -> f64 {
    ratio(channels(a), channels(b))
}

fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Light => "light",
        Mode::Dark => "dark",
    }
}

/// Gives the first pair below its minimum, or `None`.
///
/// A colour with alpha is drawn on what is behind it first, as the interface
/// draws it: the surface on the page, and the text on that surface.
pub fn check_contrast(colours: &Colours, mode: Mode) -> Option<String> {
    let mode = mode_name(mode);
    let page = channels(colours.background);
    if page[3] < 1.0 {
        return Some(t!("skin-background-not-opaque", mode = mode));
    }
    for pair in CONTRAST_PAIRS {
        let (Some(text), Some(surface)) = (colours.get(pair.text), colours.get(pair.on)) else {
            return Some(t!(
                "skin-token-missing",
                mode = mode,
                text = pair.text,
                on = pair.on
            ));
        };
        let behind = over(channels(surface), page);
        let found = ratio(over(channels(text), behind), behind);
        if found < pair.minimum {
            return Some(t!(
                "skin-low-contrast",
                mode = mode,
                text = pair.text,
                on = pair.on,
                ratio = format!("{found:.2}"),
                minimum = pair.minimum.to_string()
            ));
        }
    }
    None
}
