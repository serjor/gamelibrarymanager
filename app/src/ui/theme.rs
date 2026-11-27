//! The design tokens: the only place where the interface gets a colour, a
//! font or a corner.
//!
//! No element declares a colour. It reads `cx.global::<Theme>()` and names the
//! purpose — `surface`, `text_muted`, `status_playing` — and the value comes
//! from here, or from the skin that the user selected. See
//! `docs/ui/tokens-as-the-only-source-of-colour.md`.

use gpui::{App, Global, Pixels, Rgba, SharedString, px, rgba};

/// Defines the colour tokens one time: the field, the name that a skin file
/// uses, and the value in the light and in the dark mode.
macro_rules! colour_tokens {
    ($( $field:ident => $name:literal, $light:literal, $dark:literal; )*) => {
        /// Every colour of the interface, by purpose.
        #[derive(Clone, Debug, PartialEq)]
        pub struct Colours {
            $( pub $field: Rgba, )*
        }

        impl Colours {
            /// The names of the tokens, as a skin file writes them.
            pub const NAMES: &'static [&'static str] = &[ $( $name, )* ];

            pub fn light() -> Self {
                Self { $( $field: rgba($light), )* }
            }

            pub fn dark() -> Self {
                Self { $( $field: rgba($dark), )* }
            }

            /// The value of a token by the name of the skin file.
            pub fn get(&self, name: &str) -> Option<Rgba> {
                match name {
                    $( $name => Some(self.$field), )*
                    _ => None,
                }
            }

            /// Gives a value to a token by name. `false` says that there is no
            /// such token.
            pub fn set(&mut self, name: &str, value: Rgba) -> bool {
                match name {
                    $( $name => { self.$field = value; true } )*
                    _ => false,
                }
            }
        }
    };
}

colour_tokens! {
    // Ink and surfaces. The page is warm paper in the light mode and deep ink
    // in the dark mode.
    background => "background", 0xf5f1e8ff, 0x0f141dff;
    surface => "surface", 0xfffdf8ff, 0x171f2cff;
    surface_raised => "surface-raised", 0xffffffff, 0x202a3aff;
    surface_sunken => "surface-sunken", 0xe8e3d9ff, 0x0b1018ff;
    surface_accent => "surface-accent", 0xedf1ffff, 0x222f5bff;
    surface_selected => "surface-selected", 0xe1e8ffff, 0x293965ff;
    surface_backlog => "surface-backlog", 0xfbf0d8ff, 0x3a2d1aff;
    surface_error => "surface-error", 0xfcebeaff, 0x4b2523ff;
    placeholder => "placeholder", 0xe6e1d7ff, 0x273243ff;
    border => "border", 0xd1d6dfff, 0x344154ff;
    border_strong => "border-strong", 0x9da6b5ff, 0x55657dff;
    text => "text", 0x182230ff, 0xedf2f7ff;
    text_muted => "text-muted", 0x536074ff, 0xa8b4c7ff;
    // The command accent is exact and cool. The archive accent is warm and
    // reserved for collection surfaces. They do not say the same state.
    accent => "accent", 0x3157d5ff, 0x91a7ffff;
    accent_hover => "accent-hover", 0x2444b5ff, 0xb0beffff;
    on_accent => "on-accent", 0xffffffff, 0x101622ff;
    command_accent => "command-accent", 0x3157d5ff, 0x91a7ffff;
    command_accent_hover => "command-accent-hover", 0x2444b5ff, 0xb0beffff;
    archive_accent => "archive-accent", 0xb9532fff, 0xf1946dff;
    archive_accent_strong => "archive-accent-strong", 0x923e24ff, 0xffb093ff;
    archive_surface => "archive-surface", 0xf9e7ddff, 0x4a2a25ff;
    focus => "focus", 0xb84f31ff, 0xffb093ff;
    error => "error", 0xb42318ff, 0xff9c91ff;
    scrim => "scrim", 0x0c131e94, 0x000000ad;
    // The mark and the patterns of a record with no art.
    icon_frame => "icon-frame", 0x182230ff, 0xedf2f7ff;
    icon_card_a => "icon-card-a", 0xd86f45ff, 0xf1946dff;
    icon_card_b => "icon-card-b", 0x3157d5ff, 0x91a7ffff;
    icon_card_c => "icon-card-c", 0xe4ab57ff, 0xf2c56fff;
    art_pattern_a => "art-pattern-a", 0xe8b18fff, 0x6f4638ff;
    art_pattern_b => "art-pattern-b", 0x9eafeaff, 0x3e4c83ff;
    art_pattern_c => "art-pattern-c", 0x9bc8b5ff, 0x2e6254ff;
    art_pattern_d => "art-pattern-d", 0xc3a5d7ff, 0x614778ff;
    // The status of a game has a meaning apart from the command accent.
    status_backlog => "status-backlog", 0x8b5e00ff, 0xe7b762ff;
    status_playing => "status-playing", 0x075b7aff, 0x83d0edff;
    status_finished => "status-finished", 0x166b4fff, 0x72d3abff;
    status_abandoned => "status-abandoned", 0x9f3c32ff, 0xf09a91ff;
    price_low => "price-low", 0x08734cff, 0x70d5a9ff;
}

/// The font of the interface when no skin gives one. It comes inside the
/// program, thus the three systems show the same text.
pub const DEFAULT_FONT: &str = "IBM Plex Sans";

/// The type scale, in pixels at the standard size.
pub const T_XS: Pixels = px(12.);
pub const T_S: Pixels = px(13.);
pub const T_M: Pixels = px(14.);
pub const T_BASE: Pixels = px(16.);
pub const T_L: Pixels = px(20.);
pub const T_XL: Pixels = px(28.);
pub const T_2XL: Pixels = px(36.);

/// Spacing, in predictable steps.
pub const E_1: Pixels = px(4.);
pub const E_2: Pixels = px(6.);
pub const E_3: Pixels = px(8.);
pub const E_4: Pixels = px(12.);
pub const E_5: Pixels = px(16.);
pub const E_6: Pixels = px(24.);
pub const E_7: Pixels = px(32.);
pub const E_8: Pixels = px(48.);

/// The mode that the tokens are in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Light,
    Dark,
}

/// What the interface reads to draw: the colours of the mode in use, the three
/// fonts and the three corners.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub mode: Mode,
    pub colours: Colours,
    /// The body font.
    pub font: SharedString,
    /// The font of the titles. A skin puts its character here and keeps the
    /// body legible.
    pub font_display: SharedString,
    /// The font of the figures.
    pub font_mono: SharedString,
    pub radius_s: Pixels,
    pub radius_m: Pixels,
    pub radius_l: Pixels,
}

impl Theme {
    /// The tokens with no skin, in one mode.
    pub fn standard(mode: Mode) -> Self {
        Self {
            mode,
            colours: match mode {
                Mode::Light => Colours::light(),
                Mode::Dark => Colours::dark(),
            },
            font: DEFAULT_FONT.into(),
            font_display: DEFAULT_FONT.into(),
            font_mono: DEFAULT_FONT.into(),
            radius_s: px(3.),
            radius_m: px(6.),
            radius_l: px(8.),
        }
    }
}

impl Global for Theme {}

/// The tokens in use. Every element reads its colours through this.
pub fn theme(cx: &App) -> &Theme {
    cx.global::<Theme>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_token_has_a_name_and_the_name_reaches_it() {
        let mut colours = Colours::light();
        for name in Colours::NAMES {
            assert!(colours.get(name).is_some(), "{name}");
            assert!(colours.set(name, rgba(0x010203ff)), "{name}");
            assert_eq!(colours.get(name), Some(rgba(0x010203ff)), "{name}");
        }
        assert!(!colours.set("not-a-token", rgba(0)));
    }

    #[test]
    fn the_two_modes_do_not_share_the_ink_and_the_paper() {
        assert_ne!(Colours::light().background, Colours::dark().background);
        assert_ne!(Colours::light().text, Colours::dark().text);
    }
}
