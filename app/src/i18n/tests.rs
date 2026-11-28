//! The catalogues against the code, and against each other.
//!
//! A translation platform commits `.ftl` files that no programmer reads. These
//! tests are what stops a broken file, a message that the code does not have,
//! or a variable that the code does not give.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use fluent_bundle::FluentResource;
use fluent_syntax::ast::{Entry, Expression, InlineExpression, Pattern, PatternElement};

use super::*;

/// The language that must be complete: the owner reads it.
const COMPLETE: &[&str] = &["es-ES"];

/// The messages that the code reads with no `t!`: the name of the language
/// and how it writes a number.
const READ_BY_THE_LOADER: &[&str] = &[
    "language-name",
    "number-decimal-separator",
    "number-group-separator",
    "number-group-minimum",
];

/// Each message of a language and the variables that it uses.
type Messages = BTreeMap<String, BTreeSet<String>>;

fn catalogue(tag: &str) -> Messages {
    let (_, files) = CATALOGUES
        .iter()
        .find(|(found, _)| *found == tag)
        .unwrap_or_else(|| panic!("no catalogue for {tag}"));
    let mut messages = Messages::new();
    for (file, text) in *files {
        let resource = match FluentResource::try_new((*text).to_owned()) {
            Ok(resource) => resource,
            Err((_, errors)) => panic!("{tag}/{file} does not parse: {errors:?}"),
        };
        for entry in resource.entries() {
            match entry {
                Entry::Message(message) => {
                    let mut variables = BTreeSet::new();
                    if let Some(value) = &message.value {
                        pattern_variables(value, &mut variables);
                    }
                    let id = message.id.name.to_owned();
                    assert!(
                        messages.insert(id.clone(), variables).is_none(),
                        "{tag} has the message {id} twice ({file})"
                    );
                }
                Entry::Junk { content } => {
                    panic!("{tag}/{file} has text that is not Fluent: {content}")
                }
                _ => {}
            }
        }
    }
    messages
}

fn pattern_variables(pattern: &Pattern<&str>, into: &mut BTreeSet<String>) {
    for element in &pattern.elements {
        if let PatternElement::Placeable { expression } = element {
            expression_variables(expression, into);
        }
    }
}

fn expression_variables(expression: &Expression<&str>, into: &mut BTreeSet<String>) {
    match expression {
        Expression::Select { selector, variants } => {
            inline_variables(selector, into);
            for variant in variants {
                pattern_variables(&variant.value, into);
            }
        }
        Expression::Inline(inline) => inline_variables(inline, into),
    }
}

fn inline_variables(inline: &InlineExpression<&str>, into: &mut BTreeSet<String>) {
    match inline {
        InlineExpression::VariableReference { id } => {
            into.insert(id.name.to_owned());
        }
        InlineExpression::FunctionReference { arguments, .. } => {
            for argument in &arguments.positional {
                inline_variables(argument, into);
            }
            for argument in &arguments.named {
                inline_variables(&argument.value, into);
            }
        }
        InlineExpression::Placeable { expression } => expression_variables(expression, into),
        _ => {}
    }
}

/// Each `t!` in the source: the file, the identifier and the names of the
/// variables.
fn uses() -> Vec<(PathBuf, String, BTreeSet<String>)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&root, &mut files);
    let mut uses = Vec::new();
    for file in files {
        let text = fs::read_to_string(&file).expect("the source is readable");
        for (id, variables) in macro_calls(&text) {
            uses.push((file.clone(), id, variables));
        }
    }
    uses
}

fn rust_files(folder: &Path, into: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).expect("the source is readable") {
        let path = entry.expect("the source is readable").path();
        if path.is_dir() {
            rust_files(&path, into);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            into.push(path);
        }
    }
}

/// The calls of `t!` in a Rust file. It skips comments, strings and
/// characters, thus `assert!(` and a `t!` in a comment are not calls.
fn macro_calls(text: &str) -> Vec<(String, BTreeSet<String>)> {
    let bytes = text.as_bytes();
    let mut calls = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'/' if bytes.get(at + 1) == Some(&b'/') => {
                at = text[at..].find('\n').map_or(bytes.len(), |end| at + end);
            }
            b'/' if bytes.get(at + 1) == Some(&b'*') => {
                at = text[at + 2..]
                    .find("*/")
                    .map_or(bytes.len(), |end| at + end + 4);
            }
            b'"' => at = skip_string(bytes, at),
            b'\'' => at = skip_char(bytes, at),
            b'r' if (at == 0 || !is_ident(bytes[at - 1])) && raw_string_end(text, at).is_some() => {
                at = raw_string_end(text, at).unwrap_or(bytes.len());
            }
            b't' if text[at..].starts_with("t!(") && (at == 0 || !is_ident(bytes[at - 1])) => {
                let (call, end) = parse_call(text, at + 3);
                calls.push(call);
                at = end;
            }
            _ => at += 1,
        }
    }
    calls
}

fn is_ident(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// The position after a raw string (`r"…"`, `r#"…"#`) that starts at `at`, if
/// one starts there.
fn raw_string_end(text: &str, at: usize) -> Option<usize> {
    let rest = &text[at + 1..];
    let hashes = rest.bytes().take_while(|&byte| byte == b'#').count();
    if rest.as_bytes().get(hashes) != Some(&b'"') {
        return None;
    }
    let close = format!("\"{}", "#".repeat(hashes));
    let body = at + 1 + hashes + 1;
    Some(
        text[body..]
            .find(&close)
            .map_or(text.len(), |end| body + end + close.len()),
    )
}

/// The position after the string that starts at `at`.
fn skip_string(bytes: &[u8], at: usize) -> usize {
    let mut at = at + 1;
    while at < bytes.len() {
        match bytes[at] {
            b'\\' => at += 2,
            b'"' => return at + 1,
            _ => at += 1,
        }
    }
    at
}

/// The position after a character literal, or after the `'` of a lifetime.
fn skip_char(bytes: &[u8], at: usize) -> usize {
    if bytes.get(at + 1) == Some(&b'\\') {
        let close = bytes[at + 2..].iter().position(|&byte| byte == b'\'');
        return close.map_or(bytes.len(), |close| at + 2 + close + 1);
    }
    // `'x'` (one character of one or more bytes) or a lifetime `'a`.
    let rest = std::str::from_utf8(&bytes[at + 1..]).unwrap_or_default();
    let mut chars = rest.chars();
    if let Some(first) = chars.next()
        && chars.next() == Some('\'')
    {
        return at + 1 + first.len_utf8() + 1;
    }
    at + 1
}

/// The identifier and the variables of a `t!` whose arguments start at `at`.
fn parse_call(text: &str, at: usize) -> ((String, BTreeSet<String>), usize) {
    let bytes = text.as_bytes();
    let mut start = at;
    while bytes[start].is_ascii_whitespace() {
        start += 1;
    }
    assert_eq!(
        bytes[start],
        b'"',
        "a t! must name its message with a literal: {}",
        &text[at..(at + 60).min(text.len())]
    );
    let end_of_id = skip_string(bytes, start);
    let id = text[start + 1..end_of_id - 1].to_owned();

    // The arguments, divided at each comma that is not inside a bracket.
    let mut variables = BTreeSet::new();
    let mut depth = 0usize;
    let mut segment_start = end_of_id;
    let mut position = end_of_id;
    let mut segments = Vec::new();
    loop {
        match bytes[position] {
            b'"' => {
                position = skip_string(bytes, position);
                continue;
            }
            b'\'' => {
                position = skip_char(bytes, position);
                continue;
            }
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' if depth > 0 => depth -= 1,
            b')' => {
                segments.push(&text[segment_start..position]);
                break;
            }
            b',' if depth == 0 => {
                segments.push(&text[segment_start..position]);
                segment_start = position + 1;
            }
            _ => {}
        }
        position += 1;
    }
    for segment in segments {
        let segment = segment.trim();
        if let Some((name, _)) = segment.split_once('=') {
            let name = name.trim();
            if !name.is_empty() && name.bytes().all(is_ident) {
                variables.insert(name.to_owned());
            }
        }
    }
    ((id, variables), position + 1)
}

#[test]
fn each_folder_is_a_language_tag_and_english_is_there() {
    for (tag, _) in CATALOGUES {
        assert!(
            tag.parse::<LanguageIdentifier>().is_ok(),
            "i18n/{tag} is not a language tag"
        );
    }
    assert!(CATALOGUES.iter().any(|(tag, _)| *tag == SOURCE));
    for tag in COMPLETE {
        assert!(CATALOGUES.iter().any(|(found, _)| found == tag), "no {tag}");
    }
}

#[test]
fn each_language_has_a_name_in_the_language_itself() {
    for (tag, _) in CATALOGUES {
        assert!(
            catalogue(tag).contains_key("language-name"),
            "{tag} has no language-name"
        );
    }
}

#[test]
fn each_text_of_the_code_is_in_english_with_the_same_variables() {
    let english = catalogue(SOURCE);
    let mut errors = Vec::new();
    for (file, id, variables) in uses() {
        match english.get(&id) {
            None => errors.push(format!("{}: {id} is not in en", file.display())),
            Some(expected) if *expected != variables => errors.push(format!(
                "{}: {id} gives {variables:?}, and en uses {expected:?}",
                file.display()
            )),
            Some(_) => {}
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
fn each_english_message_is_used_by_the_code() {
    let used: BTreeSet<String> = uses().into_iter().map(|(_, id, _)| id).collect();
    let unused: Vec<String> = catalogue(SOURCE)
        .into_keys()
        .filter(|id| !used.contains(id) && !READ_BY_THE_LOADER.contains(&id.as_str()))
        .collect();
    assert!(unused.is_empty(), "no t! reads: {unused:?}");
}

#[test]
fn a_translation_has_only_messages_and_variables_of_english() {
    let english = catalogue(SOURCE);
    let mut errors = Vec::new();
    for (tag, _) in CATALOGUES.iter().filter(|(tag, _)| *tag != SOURCE) {
        for (id, variables) in catalogue(tag) {
            match english.get(&id) {
                None => errors.push(format!("{tag}: {id} is not in en")),
                Some(expected) if !variables.is_subset(expected) => errors.push(format!(
                    "{tag}: {id} uses {variables:?}, and en gives only {expected:?}"
                )),
                Some(_) => {}
            }
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
fn spanish_of_spain_is_complete() {
    let english = catalogue(SOURCE);
    for tag in COMPLETE {
        let translated = catalogue(tag);
        let missing: Vec<&String> = english
            .keys()
            .filter(|id| !translated.contains_key(*id))
            .collect();
        assert!(missing.is_empty(), "{tag} has no {missing:?}");
    }
}

#[test]
fn the_scanner_finds_calls_and_skips_what_is_not_a_call() {
    let source = r#"
        // t!("in-a-comment")
        let a = t!("plain");
        let b = t!("with-variables", count = rows.len(), store = name(x, y));
        assert!(a == "t!(\"in-a-string\")");
        let c = '(';
        let d = t!(
            "on-lines",
            when = format!("{}", 1),
        );
    "#;
    let calls = macro_calls(source);
    let ids: Vec<&str> = calls.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(ids, ["plain", "with-variables", "on-lines"]);
    assert_eq!(
        calls[1].1,
        BTreeSet::from(["count".to_owned(), "store".to_owned()])
    );
    assert_eq!(calls[2].1, BTreeSet::from(["when".to_owned()]));
}

#[test]
fn the_system_language_selects_the_nearest_catalogue() {
    let tags = |list: &[&str]| list.iter().map(|tag| (*tag).to_owned()).collect::<Vec<_>>();
    assert_eq!(negotiate(&tags(&["es_ES.UTF-8"])), "es-ES");
    assert_eq!(negotiate(&tags(&["es-ES"])), "es-ES");
    assert_eq!(negotiate(&tags(&["es-MX"])), "es-ES");
    assert_eq!(negotiate(&tags(&["es"])), "es-ES");
    assert_eq!(negotiate(&tags(&["en-US"])), "en");
    assert_eq!(negotiate(&tags(&["xx-YY", "es-AR"])), "es-ES");
    assert_eq!(negotiate(&tags(&["ja-JP"])), "en");
    assert_eq!(negotiate(&[]), "en");
    assert_eq!(negotiate(&tags(&["C", "POSIX"])), "en");
}

#[test]
fn the_preference_reads_and_writes_one_word() {
    assert_eq!(
        LanguagePreference::parse("system"),
        LanguagePreference::System
    );
    assert_eq!(LanguagePreference::parse(""), LanguagePreference::System);
    assert_eq!(
        LanguagePreference::parse("es-ES"),
        LanguagePreference::Fixed("es-ES".to_owned())
    );
    assert_eq!(
        LanguagePreference::System.resolve(&["es-ES".to_owned()]),
        "es-ES"
    );
    assert_eq!(
        LanguagePreference::Fixed("en".to_owned()).resolve(&["es-ES".to_owned()]),
        "en"
    );
    // A tag that this binary has no catalogue for is negotiated, not lost.
    assert_eq!(
        LanguagePreference::Fixed("es-AR".to_owned()).resolve(&[]),
        "es-ES"
    );
    let json = serde_json::to_string(&LanguagePreference::Fixed("es-ES".to_owned())).unwrap();
    assert_eq!(json, "\"es-ES\"");
    assert_eq!(
        serde_json::from_str::<LanguagePreference>("\"system\"").unwrap(),
        LanguagePreference::System
    );
}

#[test]
fn the_active_language_is_local_to_the_test_and_falls_back_to_english() {
    assert_eq!(current(), "en");
    assert_eq!(text("no-such-message", None), "no-such-message");
    assert_eq!(set("es-ES"), "es-ES");
    assert_eq!(current(), "es-ES");
    assert_eq!(set("xx"), "en");
    assert_eq!(current(), "en");
}

#[test]
fn spanish_writes_numbers_as_spain_does() {
    set("es-ES");
    assert_eq!(crate::view::format::grouped(999), "999");
    assert_eq!(crate::view::format::grouped(1412), "1412");
    assert_eq!(crate::view::format::grouped(10_000), "10.000");
    assert_eq!(crate::view::format::grouped(-1_000_000), "-1.000.000");
    assert_eq!(crate::view::prices::money(1599, "EUR"), "15,99\u{a0}€");
    assert_eq!(
        crate::view::prices::money(-1_234_599, "EUR"),
        "-12.345,99\u{a0}€"
    );
    assert_eq!(crate::view::prices::money(1599, "CHF"), "15,99\u{a0}CHF");
    set("en");
    assert_eq!(crate::view::format::grouped(1412), "1,412");
    assert_eq!(crate::view::prices::money(1599, "EUR"), "€15.99");
}

#[test]
fn a_number_in_a_message_selects_the_plural_and_takes_the_style() {
    assert_eq!(t!("common-games", count = 1), "1 game");
    assert_eq!(t!("common-games", count = 1412), "1,412 games");
    set("es-ES");
    assert_eq!(t!("common-games", count = 1), "1 juego");
    assert_eq!(t!("common-games", count = 10_000), "10.000 juegos");
    set("en");
}
