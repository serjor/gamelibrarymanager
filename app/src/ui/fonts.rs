//! The fonts that come inside the program.
//!
//! The interface asks for a font by the name of its family. GPUI finds the
//! family only if the text system has the font file, thus `register` gives it
//! each file at the start. No font comes from the network, and a skin names a
//! family of `FAMILIES` or no family at all: the three systems show the same
//! text.
//!
//! The text system also loads the fonts of the system, and `register` cannot
//! remove them. When the system has a family with the same name as a bundled
//! family, the two are one family for the text system. On Linux a face of the
//! system then comes first for a weight that both have, and it gives the
//! weights that the bundle does not have. The family is the same design, thus
//! the change is small; a test of this file does not examine those families.
//!
//! Each family lives in `app/assets/fonts/<family>/` with its `OFL.txt`, and
//! `NOTICE` records where it comes from. The files are static TrueType: a
//! variable font became a Regular and a Bold file, because the text system of
//! Linux reads one weight from a file and does not move the weight axis.
//!
//! The interface uses three weights: regular (400), `FontWeight::SEMIBOLD`
//! (600) and `FontWeight::BOLD` (700). `DEFAULT_FONT` has a file for each of
//! the three. The other families have one or two files. When a weight has no
//! file, the text system uses the rule of CSS: for 600 and 700 it takes the
//! nearest heavier file, then the nearest lighter one; for 400 it takes the
//! nearest lighter file, then the nearest heavier one. It does not make a
//! synthetic bold. Thus a semibold text in a skin font is bold when the
//! family has a Bold file, and regular when it has only a Regular file.

use std::borrow::Cow;

use gpui::App;

use super::theme::DEFAULT_FONT;

/// The families that the interface can ask for, as the font files name them.
/// The first one is the font of the interface with no skin.
pub const FAMILIES: &[&str] = &[
    DEFAULT_FONT,
    "Press Start 2P",
    "VT323",
    "DotGothic16",
    "Anton",
    "Archivo Narrow",
    "Rajdhani",
    "JetBrains Mono",
    "IBM Plex Mono",
    "Saira",
    "Silkscreen",
    "Cinzel",
    "EB Garamond",
    "Pixelify Sans",
];

macro_rules! font_files {
    ($( $path:literal, )*) => {
        &[ $( ($path, include_bytes!(concat!("../../assets/fonts/", $path))), )* ]
    };
}

/// Each font file, with its path below `app/assets/fonts/`.
const FILES: &[(&str, &[u8])] = font_files![
    "ibm-plex-sans/IBMPlexSans-Regular.ttf",
    "ibm-plex-sans/IBMPlexSans-SemiBold.ttf",
    "ibm-plex-sans/IBMPlexSans-Bold.ttf",
    "press-start-2p/PressStart2P-Regular.ttf",
    "vt323/VT323-Regular.ttf",
    "dotgothic16/DotGothic16-Regular.ttf",
    "anton/Anton-Regular.ttf",
    "archivo-narrow/ArchivoNarrow-Regular.ttf",
    "archivo-narrow/ArchivoNarrow-Bold.ttf",
    "rajdhani/Rajdhani-SemiBold.ttf",
    "rajdhani/Rajdhani-Bold.ttf",
    "jetbrains-mono/JetBrainsMono-Regular.ttf",
    "jetbrains-mono/JetBrainsMono-Bold.ttf",
    "ibm-plex-mono/IBMPlexMono-Regular.ttf",
    "ibm-plex-mono/IBMPlexMono-Bold.ttf",
    "saira/Saira-Regular.ttf",
    "saira/Saira-Bold.ttf",
    "silkscreen/Silkscreen-Regular.ttf",
    "silkscreen/Silkscreen-Bold.ttf",
    "cinzel/Cinzel-Regular.ttf",
    "cinzel/Cinzel-Bold.ttf",
    "eb-garamond/EBGaramond-Regular.ttf",
    "eb-garamond/EBGaramond-Bold.ttf",
    "pixelify-sans/PixelifySans-Regular.ttf",
    "pixelify-sans/PixelifySans-Bold.ttf",
];

/// `true` when the program has the family.
pub fn is_bundled(family: &str) -> bool {
    FAMILIES.contains(&family)
}

/// Gives each font file to the text system. Call it one time, before the first
/// window opens.
pub fn register(cx: &mut App) -> gpui::Result<()> {
    cx.text_system().add_fonts(
        FILES
            .iter()
            .map(|(_, bytes)| Cow::Borrowed(*bytes))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::Path;

    use super::*;
    use crate::skin::included_skins;

    fn u16_at(bytes: &[u8], at: usize) -> usize {
        u16::from_be_bytes([bytes[at], bytes[at + 1]]) as usize
    }

    fn u32_at(bytes: &[u8], at: usize) -> usize {
        u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]) as usize
    }

    /// The family that a font file declares in its `name` table: the
    /// typographic family (16) if the file has one, or the family (1). The
    /// text systems read the same two records, in the same order.
    pub(super) fn declared_family(font: &[u8]) -> Option<String> {
        let tables = u16_at(font, 4);
        let name = (0..tables)
            .map(|index| 12 + index * 16)
            .find(|record| &font[*record..*record + 4] == b"name")
            .map(|record| u32_at(font, record + 8))?;
        let count = u16_at(font, name + 2);
        let strings = name + u16_at(font, name + 4);
        let read = |wanted: usize| {
            (0..count)
                .map(|index| name + 6 + index * 12)
                .find_map(|record| {
                    // Platform 3 is Windows: its strings are UTF-16, big end first.
                    if u16_at(font, record) != 3 || u16_at(font, record + 6) != wanted {
                        return None;
                    }
                    let start = strings + u16_at(font, record + 10);
                    let units: Vec<u16> = font[start..start + u16_at(font, record + 8)]
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|pair| u16::from_be_bytes(*pair))
                        .collect();
                    String::from_utf16(&units).ok()
                })
        };
        read(16).or_else(|| read(1))
    }

    /// The weight that a font file declares in its `OS/2` table.
    pub(super) fn declared_weight(font: &[u8]) -> Option<usize> {
        let tables = u16_at(font, 4);
        (0..tables)
            .map(|index| 12 + index * 16)
            .find(|record| &font[*record..*record + 4] == b"OS/2")
            .map(|record| u16_at(font, u32_at(font, record + 8) + 4))
    }

    #[test]
    fn each_file_is_a_static_truetype_or_opentype_font() {
        for (path, bytes) in FILES {
            assert!(bytes.len() > 12, "{path} is empty");
            let magic = &bytes[..4];
            assert!(
                magic == [0, 1, 0, 0] || magic == b"OTTO" || magic == b"true",
                "{path} does not start as a font that GPUI can load"
            );
            // A variable font has an `fvar` table. The text system of Linux
            // would show only its default weight.
            let tables = u16_at(bytes, 4);
            let has_fvar =
                (0..tables).any(|index| &bytes[12 + index * 16..16 + index * 16] == b"fvar");
            assert!(!has_fvar, "{path} is a variable font");
        }
    }

    #[test]
    fn the_files_declare_exactly_the_families_of_the_list() {
        let declared: BTreeSet<String> = FILES
            .iter()
            .map(|(path, bytes)| {
                declared_family(bytes).unwrap_or_else(|| panic!("{path} has no family name"))
            })
            .collect();
        let listed: BTreeSet<String> = FAMILIES.iter().map(|family| family.to_string()).collect();
        assert_eq!(declared, listed);
    }

    #[test]
    fn the_default_font_is_bundled() {
        assert!(is_bundled(DEFAULT_FONT));
        assert!(!is_bundled("Comic Sans MS"));
    }

    #[test]
    fn the_default_font_has_a_file_for_each_weight_that_the_interface_uses() {
        let weights = weights_of(DEFAULT_FONT);
        let used = [
            gpui::FontWeight::NORMAL,
            gpui::FontWeight::SEMIBOLD,
            gpui::FontWeight::BOLD,
        ];
        assert_eq!(
            weights,
            used.iter()
                .map(|weight| weight.0 as usize)
                .collect::<BTreeSet<_>>()
        );
    }

    /// The weights of the files of a family.
    fn weights_of(family: &str) -> BTreeSet<usize> {
        FILES
            .iter()
            .filter(|(_, bytes)| declared_family(bytes).as_deref() == Some(family))
            .map(|(path, bytes)| declared_weight(bytes).unwrap_or_else(|| panic!("{path}")))
            .collect()
    }

    #[test]
    fn the_guide_says_which_weights_each_family_has() {
        let guide = include_str!("../../../SKINS.md");
        let one: Vec<&str> = FAMILIES
            .iter()
            .copied()
            .filter(|family| weights_of(family).len() == 1)
            .collect();
        let (last, first) = one.split_last().unwrap();
        let sentence = format!("{} and {last} have one weight", first.join(", "));
        assert!(guide.contains(&sentence), "{sentence}");
        for family in FAMILIES {
            let weights: Vec<usize> = weights_of(family).into_iter().collect();
            match weights.as_slice() {
                [400, 600, 700] => assert_eq!(*family, DEFAULT_FONT),
                [_] => assert!(one.contains(family)),
                [600, 700] => {
                    let sentence = format!("{family} has semibold and bold");
                    assert!(guide.contains(&sentence), "{sentence}");
                }
                // "The other families have regular and bold."
                [400, 700] => {}
                other => {
                    panic!("{family} has the weights {other:?}, and the guide does not say so")
                }
            }
        }
    }

    #[test]
    fn each_font_of_an_included_skin_is_bundled() {
        for skin in included_skins() {
            for family in [skin.fonts.body, skin.fonts.display, skin.fonts.mono]
                .into_iter()
                .flatten()
            {
                assert!(is_bundled(family), "{}: {family}", skin.id);
            }
        }
    }

    #[test]
    fn the_fonts_are_only_those_that_the_default_or_an_included_skin_uses() {
        let mut used = BTreeSet::from([DEFAULT_FONT]);
        for skin in included_skins() {
            used.extend(
                [skin.fonts.body, skin.fonts.display, skin.fonts.mono]
                    .into_iter()
                    .flatten(),
            );
        }
        assert_eq!(used, FAMILIES.iter().copied().collect::<BTreeSet<_>>());
    }

    #[test]
    fn each_family_folder_has_its_licence_and_no_file_that_is_not_registered() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/fonts");
        let mut on_disk = BTreeSet::new();
        for folder in std::fs::read_dir(&root).unwrap() {
            let folder = folder.unwrap().path();
            let licence = std::fs::read_to_string(folder.join("OFL.txt")).unwrap();
            assert!(
                licence.to_uppercase().contains("SIL OPEN FONT LICENSE"),
                "{}",
                folder.display()
            );
            for file in std::fs::read_dir(&folder).unwrap() {
                let file = file.unwrap().path();
                if file.extension().is_some_and(|ext| ext != "txt") {
                    let relative = file.strip_prefix(&root).unwrap();
                    on_disk.insert(relative.to_string_lossy().replace('\\', "/"));
                }
            }
        }
        let registered: BTreeSet<String> = FILES.iter().map(|(path, _)| path.to_string()).collect();
        assert_eq!(on_disk, registered);
    }

    #[test]
    fn the_fonts_weigh_no_more_than_3_mb_in_total() {
        // The files are TrueType with no compression: the same glyphs as the
        // WOFF2 files of the old interface, and about three times their size.
        let total: usize = FILES.iter().map(|(_, bytes)| bytes.len()).sum();
        assert!(total <= 3 * 1024 * 1024, "{total} bytes");
    }
}

#[cfg(all(test, target_os = "linux"))]
mod text_system_tests {
    use std::collections::HashMap;

    use gpui::{Font, FontWeight, font};

    use super::tests::{declared_family, declared_weight};
    use super::*;

    /// The weights that the interface asks for.
    const USED: [FontWeight; 3] = [FontWeight::NORMAL, FontWeight::SEMIBOLD, FontWeight::BOLD];

    /// The weight of the file that the rule of CSS selects, among the weights
    /// of the files of a family.
    fn css_match(wanted: usize, files: &[usize]) -> usize {
        let lighter = files.iter().copied().filter(|w| *w <= wanted).max();
        let heavier = files.iter().copied().filter(|w| *w >= wanted).min();
        let first = if wanted <= 500 {
            lighter.or(heavier)
        } else {
            heavier.or(lighter)
        };
        first.expect("a family has a file")
    }

    /// The real text system of Linux, with no window. The test platform of
    /// GPUI has a text system that loads nothing, thus it cannot say if a
    /// family is found.
    #[test]
    fn the_text_system_finds_each_family_and_its_weights() {
        gpui::Application::headless().run(|cx| {
            let text_system = cx.text_system().clone();
            // The families that the system has before `register`. Their
            // faces mix with the bundled faces, thus the rule of CSS on the
            // bundled files alone does not tell which face comes.
            let on_the_system = text_system.all_font_names();
            register(cx).unwrap();
            let names = text_system.all_font_names();
            // A family that is not found resolves to a font of the fallback
            // stack. Each face must thus belong to one family only.
            let mut owner = HashMap::new();
            for family in FAMILIES {
                assert!(names.iter().any(|name| name == family), "{family}");
                let files: Vec<usize> = FILES
                    .iter()
                    .filter(|(_, bytes)| declared_family(bytes).as_deref() == Some(*family))
                    .map(|(_, bytes)| declared_weight(bytes).unwrap())
                    .collect();
                let faces = USED.map(|weight| {
                    let face = text_system.resolve_font(&Font {
                        weight,
                        ..font(*family)
                    });
                    let first = *owner.entry(face).or_insert(*family);
                    assert_eq!(first, *family, "{family} gives a face of {first}");
                    (face, css_match(weight.0 as usize, &files))
                });
                if on_the_system.iter().any(|name| name == family) {
                    continue;
                }
                // Two weights give the same face exactly when the rule of CSS
                // selects the same file for them.
                for (face, file) in faces {
                    for (other_face, other_file) in faces {
                        assert_eq!(face == other_face, file == other_file, "{family}");
                    }
                }
            }
            // The loop starts after this function, and it forgets a `quit`
            // that comes before it. A task runs inside the loop.
            cx.spawn(async |cx: &mut gpui::AsyncApp| cx.update(|cx| cx.quit()))
                .detach();
        });
    }
}
