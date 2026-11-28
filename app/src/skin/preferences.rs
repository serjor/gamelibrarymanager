//! The mode, the skin and the language that the user selected, and whether
//! old data updates itself.
//!
//! They live in `preferences.json`, in the data directory, beside
//! `library.db`. They are not library data: they say how this installation
//! looks, and not what the user owns or wrote. The export does not carry
//! them, and no table of the database has them. See the plan
//! `.agents/plans/0006-theme-selector/plan.html`.
//!
//! A preference is never a reason to stop: a file that is not there, that
//! cannot be read or that holds something else gives the defaults.

use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::format::Skin;
use super::user::{SkinKey, UserSkinSet, resolve, theme_for};
use crate::i18n::LanguagePreference;
use crate::ui::theme::{Mode, Theme};

/// The name of the file, inside the data directory.
pub const PREFERENCES_FILE: &str = "preferences.json";

/// Light, Dark, or what the system says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemePreference {
    Light,
    Dark,
    #[default]
    System,
}

impl ThemePreference {
    /// The three preferences, in the order of the selector.
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];

    /// The mode to draw in. Only `System` reads what the system says.
    pub fn mode(self, system_is_dark: bool) -> Mode {
        match self {
            Self::Light => Mode::Light,
            Self::Dark => Mode::Dark,
            Self::System if system_is_dark => Mode::Dark,
            Self::System => Mode::Light,
        }
    }

    /// The text of the selector, in the active language.
    pub fn label(self) -> String {
        match self {
            Self::Light => t!("utilities-theme-light"),
            Self::Dark => t!("utilities-theme-dark"),
            Self::System => t!("utilities-theme-system"),
        }
    }
}

/// How this installation looks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Preferences {
    pub theme: ThemePreference,
    /// The key of the skin, as `SkinKey` writes it. It stays also when its
    /// skin is not in the folder now.
    pub skin: String,
    /// "Synchronise and update the prices when they are old". On by default:
    /// the owner does not press buttons to keep data current, and an old
    /// answer is a false answer. It covers the synchronisation and the prices,
    /// not Luna, which was automatic before it. It is local to the
    /// installation, as the theme, and the export does not carry it.
    pub auto_sync: bool,
    /// The language of the interface: what the system says, or one
    /// language. It is local to the installation, as the theme, and the
    /// export does not carry it. See the plan
    /// `.agents/plans/0013-languages/plan.html`.
    pub language: LanguagePreference,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            theme: ThemePreference::System,
            skin: SkinKey::Default.to_string(),
            auto_sync: true,
            language: LanguagePreference::System,
        }
    }
}

impl Preferences {
    /// Reads the preferences of a data directory. It gives no error: what
    /// cannot be read is the default. Each field is read alone, thus one bad
    /// value does not remove the other choice of the user.
    pub fn load(data_dir: &Path) -> Self {
        let mut preferences = Self::default();
        let Ok(text) = fs::read_to_string(data_dir.join(PREFERENCES_FILE)) else {
            return preferences;
        };
        let Ok(Value::Object(data)) = serde_json::from_str::<Value>(&text) else {
            return preferences;
        };
        if let Some(theme) = data
            .get("theme")
            .and_then(|value| ThemePreference::deserialize(value).ok())
        {
            preferences.theme = theme;
        }
        if let Some(key) = data
            .get("skin")
            .and_then(Value::as_str)
            .and_then(SkinKey::parse)
        {
            preferences.skin = key.to_string();
        }
        if let Some(auto_sync) = data.get("auto_sync").and_then(Value::as_bool) {
            preferences.auto_sync = auto_sync;
        }
        if let Some(language) = data.get("language").and_then(Value::as_str) {
            preferences.language = LanguagePreference::parse(language);
        }
        preferences
    }

    /// Writes the preferences. The file is written complete beside its place
    /// and then moved, thus a stop in the middle leaves the old file.
    ///
    /// The caller decides what to do with an error. The choice is already
    /// applied to the window, and the user loses only that it stays.
    pub fn save(&self, data_dir: &Path) -> io::Result<()> {
        fs::create_dir_all(data_dir)?;
        let text = serde_json::to_string_pretty(self).map_err(io::Error::other)?;
        let partial = data_dir.join(format!("{PREFERENCES_FILE}.partial"));
        fs::write(&partial, text + "\n")?;
        fs::rename(partial, data_dir.join(PREFERENCES_FILE))
    }

    /// The stored key. A text that is not a key is the Default skin.
    pub fn skin_key(&self) -> SkinKey {
        SkinKey::parse(&self.skin).unwrap_or_default()
    }

    pub fn set_skin(&mut self, key: &SkinKey) {
        self.skin = key.to_string();
    }

    /// The skin that the key names, or `None` for the Default skin.
    pub fn active_skin<'a>(&self, user: &'a UserSkinSet) -> Option<&'a Skin> {
        resolve(&self.skin_key(), user)
    }

    /// The tokens to draw with, for these preferences.
    pub fn theme(&self, user: &UserSkinSet, system_is_dark: bool) -> Theme {
        theme_for(self.active_skin(user), self.theme.mode(system_is_dark))
    }
}
