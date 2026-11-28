//! The skins of other persons: the files of the skins folder, examined.
//!
//! `crate::commands::skins` reads the files and examines nothing of the skin.
//! Here each text goes through `validate_skin`, as an included skin does. The
//! result is the list for the selector and the list of problems that
//! Utilities shows with the name of the file.

use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

use super::format::{Skin, validate_skin};
use super::included::included_skins;
use crate::commands::skins::UserSkins;
use crate::ui::theme::{Mode, Theme};

/// What Utilities says about one file of the folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkinNotice {
    pub file: String,
    pub message: String,
}

/// The skins folder, examined.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UserSkinSet {
    /// The skins that the selector offers, in the order of their files.
    pub skins: Vec<Skin>,
    /// The files that are not applied, and why.
    pub refused: Vec<SkinNotice>,
    /// What a skin that is applied has and this version ignores.
    pub warnings: Vec<SkinNotice>,
}

/// Examines each file that the folder gave.
pub fn load_user_skins(files: &UserSkins) -> UserSkinSet {
    let mut accepted: Vec<(&str, Skin)> = Vec::new();
    let mut refused = Vec::new();
    let mut warnings = Vec::new();

    for file in &files.files {
        let name = file.file.as_str();
        let mut refuse = |message: String| {
            refused.push(SkinNotice {
                file: name.to_string(),
                message,
            });
        };
        let Some(text) = &file.text else {
            refuse(
                file.error
                    .clone()
                    .unwrap_or_else(|| "it was not read".to_string()),
            );
            continue;
        };
        match validate_skin(text) {
            Err(reason) => refuse(reason),
            // The selector would show two skins that the user cannot tell
            // apart, and the included one is the one that the name promises.
            Ok((skin, _)) if included_skins().iter().any(|known| known.id == skin.id) => {
                refuse(format!(
                    "the id \"{}\" is the id of an included skin: give it a different id",
                    skin.id
                ));
            }
            Ok((skin, notes)) => {
                warnings.extend(notes.into_iter().map(|message| SkinNotice {
                    file: name.to_string(),
                    message,
                }));
                accepted.push((name, skin));
            }
        }
    }

    // Two files with one id: no one can say which of the two the user chose.
    let mut count: HashMap<String, usize> = HashMap::new();
    for (_, skin) in &accepted {
        *count.entry(skin.id.clone()).or_default() += 1;
    }
    let mut skins = Vec::new();
    for (file, skin) in accepted {
        if count[&skin.id] == 1 {
            skins.push(skin);
            continue;
        }
        warnings.retain(|warning| warning.file != file);
        refused.push(SkinNotice {
            file: file.to_string(),
            message: format!("the id \"{}\" is in more than one file", skin.id),
        });
    }

    UserSkinSet {
        skins,
        refused,
        warnings,
    }
}

/// The choice of the selector, as the preferences keep it.
///
/// The text is `default`, `builtin:<id>` for an included skin and `user:<id>`
/// for a skin of the folder. The two prefixes keep the two lists apart: a file
/// of the folder can never take the place of an included skin.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum SkinKey {
    #[default]
    Default,
    Included(String),
    User(String),
}

const INCLUDED_PREFIX: &str = "builtin:";
const USER_PREFIX: &str = "user:";

impl SkinKey {
    /// Reads a stored key. `None` says that the text is not a key.
    pub fn parse(text: &str) -> Option<Self> {
        if text == "default" {
            return Some(Self::Default);
        }
        let id = |prefix: &str| {
            text.strip_prefix(prefix)
                .filter(|id| !id.is_empty())
                .map(str::to_string)
        };
        id(INCLUDED_PREFIX)
            .map(Self::Included)
            .or_else(|| id(USER_PREFIX).map(Self::User))
    }

    pub fn included(skin: &Skin) -> Self {
        Self::Included(skin.id.clone())
    }

    pub fn user(skin: &Skin) -> Self {
        Self::User(skin.id.clone())
    }
}

impl fmt::Display for SkinKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Default => f.write_str("default"),
            Self::Included(id) => write!(f, "{INCLUDED_PREFIX}{id}"),
            Self::User(id) => write!(f, "{USER_PREFIX}{id}"),
        }
    }
}

impl FromStr for SkinKey {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse(text).ok_or_else(|| format!("\"{text}\" is not the key of a skin"))
    }
}

/// Gives the skin of a key. `None` is the Default skin: the key says so, or
/// no skin has that key now.
pub fn resolve<'a>(key: &SkinKey, user: &'a UserSkinSet) -> Option<&'a Skin> {
    match key {
        SkinKey::Default => None,
        SkinKey::Included(id) => included_skins().iter().find(|skin| skin.id == *id),
        SkinKey::User(id) => user.skins.iter().find(|skin| skin.id == *id),
    }
}

/// The tokens to draw with: those of the skin, or those of the Default skin.
pub fn theme_for(skin: Option<&Skin>, mode: Mode) -> Theme {
    match skin {
        Some(skin) => skin.apply(mode),
        None => Theme::standard(mode),
    }
}

/// Why the stored skin is not applied, or `None`.
///
/// A file that goes away for a moment does not change the choice of the user:
/// the key stays in the preferences, Default is applied, and this says why.
pub fn missing_skin_notice(key: &SkinKey, user: &UserSkinSet) -> Option<String> {
    match key {
        SkinKey::User(id) if resolve(key, user).is_none() => Some(format!(
            "The skin \"{id}\" is not in the skins folder or is not valid. \
             Default is applied until it comes back."
        )),
        _ => None,
    }
}

/// One option of the selector.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkinChoice {
    pub key: SkinKey,
    pub name: String,
}

/// The options of the selector, in two groups.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkinChoices {
    /// The Default skin and the included skins.
    pub included: Vec<SkinChoice>,
    /// The skins of the folder, each with its author if the file gives one.
    pub user: Vec<SkinChoice>,
}

pub fn skin_choices(user: &UserSkinSet) -> SkinChoices {
    let default = SkinChoice {
        key: SkinKey::Default,
        name: "Default".to_string(),
    };
    SkinChoices {
        included: std::iter::once(default)
            .chain(included_skins().iter().map(|skin| SkinChoice {
                key: SkinKey::included(skin),
                name: skin.name.clone(),
            }))
            .collect(),
        user: user
            .skins
            .iter()
            .map(|skin| SkinChoice {
                key: SkinKey::user(skin),
                name: skin.label(),
            })
            .collect(),
    }
}
