//! The page of the project in `site/`, in each language.
//!
//! A translation of the page is a copy of `site/index.html` with other text,
//! and a translation platform writes it. The room of the page reads what each
//! thing says from the markup, and the downloads find their files by the
//! markup. These tests demand that a translation keeps that markup, and that
//! each page offers each language.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

fn site() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../site")
}

/// `index.html` and each `index.<tag>.html`, by tag.
fn pages() -> BTreeMap<String, String> {
    let mut pages = BTreeMap::new();
    for entry in fs::read_dir(site()).expect("site/ is readable") {
        let path = entry.expect("site/ is readable").path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let tag = if name == "index.html" {
            "en".to_owned()
        } else if let Some(tag) = name
            .strip_prefix("index.")
            .and_then(|rest| rest.strip_suffix(".html"))
        {
            tag.to_owned()
        } else {
            continue;
        };
        pages.insert(tag, fs::read_to_string(&path).expect("a page is readable"));
    }
    pages
}

/// Each value of `attribute="…"` in the page, in its order.
fn values(page: &str, attribute: &str) -> Vec<String> {
    let needle = format!(" {attribute}=\"");
    let mut found = Vec::new();
    let mut rest = page;
    while let Some(at) = rest.find(&needle) {
        rest = &rest[at + needle.len()..];
        let end = rest.find('"').expect("an attribute ends");
        found.push(rest[..end].to_owned());
        rest = &rest[end..];
    }
    found
}

/// The markup that the script and the links read: the things of the room, the
/// verbs, the files of the downloads, the links and the files of the page.
const KEPT: &[&str] = &[
    "data-id",
    "data-kind",
    "data-verb",
    "data-asset",
    "href",
    "src",
    "hreflang",
    "class",
];

#[test]
fn english_and_spanish_are_there() {
    let pages = pages();
    assert!(pages.contains_key("en"));
    assert!(pages.contains_key("es"));
}

#[test]
fn a_translation_keeps_the_markup_of_the_english_page() {
    let pages = pages();
    let english = &pages["en"];
    for (tag, page) in &pages {
        for attribute in KEPT {
            assert_eq!(
                values(page, attribute),
                values(english, attribute),
                "index.{tag}.html changed the {attribute} of the English page"
            );
        }
    }
}

#[test]
fn each_thing_of_the_room_has_a_name_and_a_text() {
    for (tag, page) in pages() {
        let things = page.matches("<li data-id=").count();
        assert_eq!(page.matches("<span data-name>").count(), things, "{tag}");
        let verbs = page.matches("<li data-verb=").count();
        assert_eq!(
            page.matches("<span data-text>").count(),
            things + verbs,
            "{tag}"
        );
    }
}

#[test]
fn each_page_offers_each_language() {
    let pages = pages();
    let mut expected: Vec<String> = pages.keys().cloned().collect();
    expected.sort();
    for (tag, page) in &pages {
        let start = page.find("class=\"langs\"").expect("a list of languages");
        let end = start + page[start..].find("</ul>").expect("the list ends");
        let mut offered = values(&page[start..end], "hreflang");
        offered.sort();
        assert_eq!(offered, expected, "the languages of index.{tag}.html");
    }
}

#[test]
fn the_page_names_no_version() {
    // The downloads open the latest release. A number in the text gets old
    // at the next release; the script reads the number from GitHub.
    for (tag, page) in pages() {
        let text = page
            .split('<')
            .filter_map(|part| part.split_once('>').map(|(_, text)| text))
            .collect::<String>();
        let versioned = text.split_whitespace().find(|word| {
            word.trim_end_matches('.').split('.').count() == 3 && word.starts_with("0.")
        });
        assert_eq!(versioned, None, "index.{tag}.html names a version");
    }
}
