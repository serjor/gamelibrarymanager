//! The skins that come inside the program.
//!
//! They come from the ten candidates of the landing page in commit 4007daf
//! (`site/NN-*/index.html`). None of those pages has two modes: the mode of
//! each page is translated to the roles of the tokens, and the other mode is
//! designed to match it. They have no short path: each file goes through
//! `validate_skin`, the same examination that a skin of another person gets,
//! and a test refuses a file with a warning.

use std::sync::LazyLock;

use super::format::{Skin, validate_skin};

macro_rules! skin_files {
    ($( $file:literal, )*) => {
        &[ $( ($file, include_str!(concat!("../../assets/skins/", $file))), )* ]
    };
}

/// The name and the text of each file, in the order of the landing page.
pub(super) const FILES: &[(&str, &str)] = skin_files![
    "arcade.json",
    "jrpg.json",
    "magazine.json",
    "speedrun.json",
    "demoscene.json",
    "memory-card.json",
    "handheld.json",
    "cards.json",
    "point-and-click.json",
    "souls.json",
];

static INCLUDED: LazyLock<Vec<Skin>> = LazyLock::new(|| {
    FILES
        .iter()
        .map(|(file, text)| match validate_skin(text) {
            Ok((skin, _)) => skin,
            // The files are part of the program, and a test examines each
            // one: this is an error of the build and not of the user.
            Err(reason) => panic!("the included skin {file} is not valid: {reason}"),
        })
        .collect()
});

/// The ten included skins, in the order of the selector. They are read one
/// time.
pub fn included_skins() -> &'static [Skin] {
    &INCLUDED
}
