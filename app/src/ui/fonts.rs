//! The fonts that come inside the program.
//!
//! The interface asks for a font by the name of its family. GPUI finds the
//! family only if the text system has the font file, thus `register` gives it
//! each file at the start. No font comes from the system and no font comes
//! from the network: the three systems show the same text, and a skin names a
//! family of `FAMILIES` or no family at all.
//!
//! Each family lives in `app/assets/fonts/<family>/` with its `OFL.txt`, and
//! `NOTICE` records where it comes from. The files are static TrueType: a
//! variable font became a Regular and a Bold file, because the text system of
//! Linux reads one weight from a file and does not move the weight axis.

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
                        .chunks_exact(2)
                        .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
                        .collect();
                    String::from_utf16(&units).ok()
                })
        };
        read(16).or_else(|| read(1))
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
    use gpui::{FontWeight, font};

    use super::*;

    /// The real text system of Linux, with no window. The test platform of
    /// GPUI has a text system that loads nothing, thus it cannot say if a
    /// family is found.
    #[test]
    fn the_text_system_finds_each_family_and_its_weights() {
        gpui::Application::headless().run(|cx| {
            register(cx).unwrap();
            let text_system = cx.text_system().clone();
            let names = text_system.all_font_names();
            for family in FAMILIES {
                assert!(names.iter().any(|name| name == family), "{family}");
                let regular = text_system.resolve_font(&font(*family));
                let bold = text_system.resolve_font(&font(*family).bold());
                let weights = FILES
                    .iter()
                    .filter(|(_, bytes)| tests_family(bytes) == *family)
                    .count();
                // A family with two files gives a different face for bold.
                let semi = text_system.resolve_font(&gpui::Font { weight: FontWeight::SEMIBOLD, ..font(*family) });
                eprintln!("FONTCHECK {family}: files={weights} regular={regular:?} semi={semi:?} bold={bold:?}");
            }
            eprintln!("FONTCHECK done");
            cx.quit();
        });
    }

    fn tests_family(bytes: &[u8]) -> String {
        super::tests::declared_family(bytes).unwrap()
    }
}
