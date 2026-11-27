//! The two text rules that the filters and the sorts share: how a search
//! reads a title, and which of two titles goes first.
//!
//! The interface in TypeScript used `String.normalize("NFD")` and
//! `localeCompare(…, "en")`. This module does the same work with a table and
//! with no Unicode library, because the crate has none. The table has the
//! letters of the Latin alphabets that game titles use. A letter that is not
//! in it stays as it is, and thus a search finds it only when the user writes
//! it with its accent.

use std::cmp::Ordering;

/// No accents and no capitals: a search for "pokemon" must find "Pokémon".
pub fn fold(text: &str) -> String {
    folded(text).collect()
}

/// The characters of `text` with no accents and no capitals, one at a time
/// and with no allocation. A sort compares thousands of titles, and a new
/// `String` for each comparison is work that the user feels.
pub fn folded(text: &str) -> impl Iterator<Item = char> + '_ {
    text.chars()
        .flat_map(char::to_lowercase)
        .filter(|c| !is_combining_mark(*c))
        .map(deaccent)
}

/// Whether `haystack` contains `needle` when you ignore accents and capitals.
/// `needle` must be already folded: the caller folds it one time for all of
/// the rows.
pub fn contains_folded(haystack: &str, needle: &str) -> bool {
    needle.is_empty() || fold(haystack).contains(needle)
}

/// Which of two titles goes first, in the language of the application.
///
/// The language is set to English and the system does not decide: the same
/// library must have the same order on two machines. The order is the order
/// of a dictionary: accents and capitals do not count, spaces go before
/// punctuation, punctuation before digits, and digits before letters. When
/// two titles are equal in that reading, the text as written decides, so that
/// the order stays.
pub fn compare_titles(a: &str, b: &str) -> Ordering {
    folded(a)
        .map(weight)
        .cmp(folded(b).map(weight))
        .then_with(|| a.cmp(b))
}

fn weight(c: char) -> (u8, char) {
    let class = if c.is_whitespace() {
        0
    } else if c.is_numeric() {
        2
    } else if c.is_alphabetic() {
        3
    } else {
        1
    };
    (class, c)
}

/// The accents that are written as a character of their own, after a letter.
fn is_combining_mark(c: char) -> bool {
    ('\u{0300}'..='\u{036f}').contains(&c)
}

/// A lower-case letter with no accent. Only the letters that Unicode
/// decomposes into a letter and an accent are here: "ø" and "ß" are letters
/// of their own, and they stay.
fn deaccent(c: char) -> char {
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' | 'ǎ' => 'a',
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => 'c',
        'ď' => 'd',
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => 'e',
        'ĝ' | 'ğ' | 'ġ' | 'ģ' => 'g',
        'ĥ' => 'h',
        'ì' | 'í' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ǐ' => 'i',
        'ĵ' => 'j',
        'ķ' => 'k',
        'ĺ' | 'ļ' | 'ľ' => 'l',
        'ñ' | 'ń' | 'ņ' | 'ň' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ō' | 'ŏ' | 'ő' | 'ǒ' => 'o',
        'ŕ' | 'ŗ' | 'ř' => 'r',
        'ś' | 'ŝ' | 'ş' | 'š' | 'ș' => 's',
        'ţ' | 'ť' | 'ț' => 't',
        'ù' | 'ú' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' | 'ǔ' | 'ǖ' | 'ǘ' | 'ǚ' | 'ǜ' => {
            'u'
        }
        'ŵ' => 'w',
        'ý' | 'ÿ' | 'ŷ' => 'y',
        'ź' | 'ż' | 'ž' => 'z',
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_accents_and_capitals() {
        assert_eq!(fold("Pokémon"), "pokemon");
        assert_eq!(fold("ÉDITION Ñ"), "edition n");
    }

    #[test]
    fn folds_an_accent_that_is_a_character_of_its_own() {
        // "e" and then the combining acute accent: the same text for a reader.
        assert_eq!(fold("Poke\u{0301}mon"), "pokemon");
    }

    #[test]
    fn keeps_the_letters_that_have_no_accent_to_remove() {
        assert_eq!(fold("Søren ß"), "søren ß");
    }

    #[test]
    fn compares_titles_with_no_accents_and_no_capitals() {
        assert_eq!(compare_titles("alba", "Zelda"), Ordering::Less);
        assert_eq!(compare_titles("Zelda", "alba"), Ordering::Greater);
        assert_eq!(compare_titles("pokémon", "pokemon z"), Ordering::Less);
        assert_eq!(compare_titles("doom", "doom"), Ordering::Equal);
    }

    #[test]
    fn puts_digits_before_letters_and_punctuation_before_digits() {
        assert_eq!(compare_titles("2064", "abzu"), Ordering::Less);
        assert_eq!(compare_titles("[redacted]", "2064"), Ordering::Less);
        assert_eq!(compare_titles("doom", "doom eternal"), Ordering::Less);
    }
}
