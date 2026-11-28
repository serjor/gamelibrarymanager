//! Puts each Fluent catalogue of `i18n/` inside the binary.
//!
//! Each folder of `i18n/` is a language, and each `.ftl` file in it is a part
//! of its catalogue. A translation platform (Weblate, Crowdin) commits a new
//! folder, and the next build includes it with no change to the code. See
//! `TRANSLATING.md` and `src/i18n/mod.rs`.

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("set by cargo"));
    let root = manifest.join("i18n");
    println!("cargo:rerun-if-changed=i18n");

    let mut languages: Vec<(String, Vec<String>)> = Vec::new();
    for folder in sorted_entries(&root) {
        if !folder.is_dir() {
            continue;
        }
        println!("cargo:rerun-if-changed={}", folder.display());
        let Some(tag) = folder.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let files: Vec<String> = sorted_entries(&folder)
            .into_iter()
            .filter(|file| file.extension().is_some_and(|extension| extension == "ftl"))
            .filter_map(|file| {
                println!("cargo:rerun-if-changed={}", file.display());
                file.file_name()
                    .and_then(|name| name.to_str())
                    .map(str::to_owned)
            })
            .collect();
        if !files.is_empty() {
            languages.push((tag.to_owned(), files));
        }
    }

    let mut code = String::from("&[\n");
    for (tag, files) in &languages {
        writeln!(code, "    ({tag:?}, &[").expect("a String takes the text");
        for file in files {
            writeln!(
                code,
                "        ({file:?}, include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/i18n/{tag}/{file}\"))),"
            )
            .expect("a String takes the text");
        }
        code.push_str("    ]),\n");
    }
    code.push(']');

    let out = PathBuf::from(env::var_os("OUT_DIR").expect("set by cargo"));
    fs::write(out.join("catalogues.rs"), code).expect("OUT_DIR is writable");
}

/// The entries of a folder in a fixed order: the order of the file system
/// differs between systems, and the binary must not.
fn sorted_entries(folder: &Path) -> Vec<PathBuf> {
    let mut entries: Vec<PathBuf> = fs::read_dir(folder)
        .map(|entries| {
            entries
                .filter_map(|entry| entry.ok().map(|entry| entry.path()))
                .collect()
        })
        .unwrap_or_default();
    entries.sort();
    entries
}
