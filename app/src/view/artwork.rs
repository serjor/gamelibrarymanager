//! Which artwork a record shows, and what replaces the artwork that is
//! missing.
//!
//! Portrait art comes from IGDB. Wide art comes from a store copy. Missing art
//! gets a deterministic monogram and token pattern, so the empty state remains
//! useful without inventing an image or downloading a filler asset.

use storage::repositories::LibraryRow;

/// The four token-based patterns that can replace missing artwork.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArtworkPattern {
    A,
    B,
    C,
    D,
}

impl ArtworkPattern {
    pub const ALL: [Self; 4] = [Self::A, Self::B, Self::C, Self::D];

    /// A stable name, for the identifier of an element of the interface.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::A => "a",
            Self::B => "b",
            Self::C => "c",
            Self::D => "d",
        }
    }
}

/// The two forms in which the interface shows artwork.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ArtworkSurface {
    /// The 3:4 cover of IGDB: the wall and the game record.
    #[default]
    Portrait,
    /// The wide header of the store: the top of the record sheet.
    Wide,
}

/// What a surface shows for a record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Artwork<'a> {
    /// The address of the image.
    Image(&'a str),
    /// There is no image for this surface: the monogram on a pattern.
    Fallback {
        monogram: String,
        pattern: ArtworkPattern,
    },
}

/// The address of the image of a record for a surface, or `None` when the
/// record has none. An empty address is no address.
///
/// A surface does not use the image of the other one: a wide header cut to a
/// portrait shows one half of a logo.
pub fn artwork_source(row: &LibraryRow, surface: ArtworkSurface) -> Option<&str> {
    let source = match surface {
        ArtworkSurface::Portrait => &row.cover_url,
        ArtworkSurface::Wide => &row.store_cover_url,
    };
    source.as_deref().filter(|url| !url.is_empty())
}

/// A copy without a record has no IGDB cover. Use Steam's portrait artwork
/// when available. The image loader supplies the usual monogram on failure.
pub fn steam_cover(app_id: &str) -> Option<String> {
    let id = app_id.parse::<u32>().ok()?;
    Some(format!(
        "https://cdn.cloudflare.steamstatic.com/steam/apps/{id}/library_600x900.jpg"
    ))
}

/// The artwork that belongs to a record: its image, or the fallback from its
/// title.
pub fn artwork(row: &LibraryRow, surface: ArtworkSurface) -> Artwork<'_> {
    match artwork_source(row, surface) {
        Some(url) => Artwork::Image(url),
        None => Artwork::Fallback {
            monogram: monogram(&row.title),
            pattern: artwork_variant(&row.title),
        },
    }
}

/// Gets the title words that define a fallback artwork identity.
///
/// Punctuation and spacing do not change the identity. Letters and numbers
/// from every writing system stay in the result, so a title does not need an
/// English translation to get a useful fallback.
///
/// An accent that is written as a character of its own is removed and does
/// not divide a word.
fn title_words(title: &str) -> Vec<String> {
    let letters: String = title
        .chars()
        .filter(|c| !('\u{0300}'..='\u{036f}').contains(c))
        .collect();
    letters
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Creates a short, readable fallback label for a game title.
///
/// One-word titles use their first two letters. Longer titles use the first
/// letter of the first and last words. A title with no letters or numbers uses
/// a question mark instead of rendering an empty cover.
pub fn monogram(title: &str) -> String {
    let words = title_words(title);
    let label: String = match words.as_slice() {
        [] => return "?".to_owned(),
        [only] => only.chars().take(2).collect(),
        [first, .., last] => first.chars().take(1).chain(last.chars().take(1)).collect(),
    };
    label.to_uppercase()
}

/// Selects one of four stable patterns for a title with no artwork.
///
/// The hash uses normalized title text. It does not use time, randomness, or
/// object identity, so the same record keeps the same pattern each time that
/// the screen is drawn.
pub fn artwork_variant(title: &str) -> ArtworkPattern {
    let mut hash: u32 = 2_166_136_261;
    for character in title_words(title)
        .iter()
        .flat_map(|word| word.chars())
        .flat_map(char::to_lowercase)
    {
        hash ^= u32::from(character);
        hash = hash.wrapping_mul(16_777_619);
    }
    ArtworkPattern::ALL[hash as usize % ArtworkPattern::ALL.len()]
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::view::fixtures::row;

    #[test]
    fn creates_a_two_letter_monogram_for_a_one_word_title() {
        assert_eq!(monogram("Hades"), "HA");
        assert_eq!(monogram("X"), "X");
    }

    #[test]
    fn uses_the_first_and_last_words_for_a_multi_word_title() {
        assert_eq!(monogram("The Legend of Zelda"), "TZ");
    }

    #[test]
    fn ignores_punctuation_and_keeps_non_ascii_letters() {
        assert_eq!(monogram("Pokémon: Édition!"), "PÉ");
        assert_eq!(monogram("NieR:Automata™"), "NA");
    }

    #[test]
    fn uses_a_visible_marker_when_normalized_text_is_empty() {
        assert_eq!(monogram("— … !"), "?");
    }

    #[test]
    fn keeps_the_same_pattern_for_equivalent_title_punctuation() {
        assert_eq!(
            artwork_variant("The Witcher 3: Wild Hunt"),
            artwork_variant("The Witcher 3 Wild Hunt")
        );
    }

    #[test]
    fn returns_one_of_four_stable_patterns() {
        let patterns: HashSet<_> = ["Alpha", "Bravo", "Charlie", "Delta", "Echo"]
            .into_iter()
            .map(artwork_variant)
            .collect();

        assert!(!patterns.is_empty());
        assert!(
            patterns
                .iter()
                .all(|pattern| ArtworkPattern::ALL.contains(pattern))
        );
        assert_eq!(artwork_variant("Same title"), artwork_variant("Same title"));
    }

    /// The hash is the hash that the interface in TypeScript used (FNV-1a over
    /// the code points), thus a record keeps the pattern that it had.
    #[test]
    fn the_pattern_of_a_title_does_not_change_between_two_versions() {
        assert_eq!(artwork_variant(""), ArtworkPattern::B);
        assert_eq!(artwork_variant("Hades"), artwork_variant("hades!"));
    }

    #[test]
    fn an_accent_of_its_own_does_not_divide_a_word() {
        assert_eq!(monogram("Poke\u{0301}mon"), "PO");
    }

    #[test]
    fn each_surface_uses_its_own_image_and_never_the_image_of_the_other() {
        let game = storage::repositories::LibraryRow {
            cover_url: Some("https://images.igdb.com/cover.jpg".to_owned()),
            store_cover_url: None,
            ..row("Hades")
        };

        assert_eq!(
            artwork(&game, ArtworkSurface::Portrait),
            Artwork::Image("https://images.igdb.com/cover.jpg")
        );
        assert_eq!(
            artwork(&game, ArtworkSurface::Wide),
            Artwork::Fallback {
                monogram: "HA".to_owned(),
                pattern: artwork_variant("Hades"),
            }
        );
    }

    #[test]
    fn an_empty_address_is_no_image() {
        let game = storage::repositories::LibraryRow {
            cover_url: Some(String::new()),
            ..row("Hades")
        };
        assert_eq!(artwork_source(&game, ArtworkSurface::Portrait), None);
    }
}
