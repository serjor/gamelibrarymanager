//! The languages of the interface: Fluent catalogues, one for each language.
//!
//! The catalogues are the `.ftl` files of `app/i18n/<language>/`, and
//! `build.rs` puts each of them inside the binary. English (`en`) is the
//! source: the code names a message by its identifier, and the English
//! catalogue gives the text that the other languages translate. A message that
//! a language does not have yet is written in English, thus a part
//! translation is never an empty label.
//!
//! The text of a screen comes from [`t!`](crate::t): an identifier that is a
//! literal, and the variables of the message.
//!
//! ```ignore
//! t!("record-played-hours", hours = 12)
//! ```
//!
//! The tests in `tests.rs` read each `t!` of the source and examine it against
//! the English catalogue: the identifier must be there, with the same
//! variables. See `docs/ui/every-text-comes-from-the-catalogue.md`, the plan
//! `.agents/plans/0013-languages/plan.html` and `TRANSLATING.md`.
//!
//! One language is active for all of the process. The interface changes it
//! from Utilities and draws again; nothing else changes it. In the unit tests
//! the active language is local to the thread of the test, thus a test in
//! Spanish does not change the text of a test that runs beside it.

use std::borrow::Cow;
use std::sync::{Arc, LazyLock, RwLock};

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentResource, FluentValue};
use fluent_langneg::{NegotiationStrategy, negotiate_languages};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use unic_langid::LanguageIdentifier;

pub use fluent_bundle::FluentArgs;

/// The language of the source text, and the language of the fallback.
pub const SOURCE: &str = "en";

/// Each language and its files, as `build.rs` found them: `(tag, [(file, text)])`.
static CATALOGUES: &[(&str, &[(&str, &str)])] =
    include!(concat!(env!("OUT_DIR"), "/catalogues.rs"));

/// The text of a message in the active language, or in English if the active
/// language does not have it. Use [`t!`](crate::t), which gives the
/// identifier and the variables.
///
/// An identifier that no catalogue has gives the identifier itself: the test
/// of the catalogues fails before that reaches a user.
pub fn text(id: &str, args: Option<&FluentArgs>) -> String {
    let active = active();
    if let Some(text) = active.format(id, args) {
        return text;
    }
    let source = source();
    if !Arc::ptr_eq(&active, &source)
        && let Some(text) = source.format(id, args)
    {
        return text;
    }
    id.to_owned()
}

/// The text of a message, with its variables.
///
/// ```ignore
/// t!("library-count", count = rows.len())
/// t!("ask-own-it-in", store = store_name(store))
/// ```
///
/// The identifier must be a literal: the test of the catalogues finds it in
/// the source. A number is a number for Fluent, thus `one` and `other` select
/// the plural form of the language; give it as an integer, not as text.
#[macro_export]
macro_rules! t {
    ($id:literal $(,)?) => {
        $crate::i18n::text($id, None)
    };
    ($id:literal, $($name:ident = $value:expr),+ $(,)?) => {{
        let mut args = $crate::i18n::FluentArgs::new();
        $( args.set(stringify!($name), $crate::i18n::arg($value)); )+
        $crate::i18n::text($id, Some(&args))
    }};
}

/// A value for a variable of a message. Integers stay numbers, so that the
/// catalogue can select a plural form; text stays text.
pub fn arg<'a>(value: impl IntoArg<'a>) -> FluentValue<'a> {
    value.into_arg()
}

/// What a variable of [`t!`](crate::t) accepts.
pub trait IntoArg<'a> {
    fn into_arg(self) -> FluentValue<'a>;
}

macro_rules! number_args {
    ($($number:ty)+) => {$(
        impl<'a> IntoArg<'a> for $number {
            fn into_arg(self) -> FluentValue<'a> {
                FluentValue::from(self)
            }
        }
    )+};
}
number_args!(i8 i16 i32 i64 isize u8 u16 u32 u64 usize);

impl<'a> IntoArg<'a> for &'a str {
    fn into_arg(self) -> FluentValue<'a> {
        FluentValue::from(self)
    }
}

impl<'a> IntoArg<'a> for &'a String {
    fn into_arg(self) -> FluentValue<'a> {
        FluentValue::from(self.as_str())
    }
}

impl<'a> IntoArg<'a> for String {
    fn into_arg(self) -> FluentValue<'a> {
        FluentValue::from(self)
    }
}

impl<'a> IntoArg<'a> for Cow<'a, str> {
    fn into_arg(self) -> FluentValue<'a> {
        FluentValue::from(self)
    }
}

impl<'a> IntoArg<'a> for &'a gpui::SharedString {
    fn into_arg(self) -> FluentValue<'a> {
        FluentValue::from(self.as_ref())
    }
}

impl<'a> IntoArg<'a> for gpui::SharedString {
    fn into_arg(self) -> FluentValue<'a> {
        FluentValue::from(self.to_string())
    }
}

/// One language that the catalogues hold.
pub struct Catalogue {
    tag: &'static str,
    bundle: FluentBundle<FluentResource>,
    style: NumberStyle,
}

/// How a language writes a number: `1,412.50` in English and `1412,50` or
/// `10.000,50` in Spanish of Spain. Each catalogue gives it in three
/// messages, thus a translator decides it and not the code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumberStyle {
    /// Between the units and the cents.
    pub decimal: String,
    /// Between each group of three digits.
    pub group: String,
    /// The fewest digits before the first separator that make a group: 1 in
    /// English (`1,412`), 2 in Spanish (`1412` but `10.000`).
    pub minimum_grouping: usize,
}

impl Catalogue {
    fn load(tag: &'static str, files: &[(&str, &'static str)]) -> Option<Self> {
        let language: LanguageIdentifier = tag.parse().ok()?;
        let mut bundle = FluentBundle::new_concurrent(vec![language]);
        // No marks of isolation around a variable: the window draws them as
        // characters, and no text of this interface mixes directions.
        bundle.set_use_isolating(false);
        bundle.set_formatter(Some(format_number));
        for (_, text) in files {
            // A file with an error still gives the messages that it can
            // read: one bad line of a translation does not remove the others.
            let resource = FluentResource::try_new((*text).to_owned()).unwrap_or_else(|(r, _)| r);
            // A message twice keeps the first one. The test of the
            // catalogues refuses that.
            let _ = bundle.add_resource(resource);
        }
        let mut catalogue = Self {
            tag,
            bundle,
            style: NumberStyle {
                decimal: ".".to_owned(),
                group: ",".to_owned(),
                minimum_grouping: 1,
            },
        };
        if let Some(decimal) = catalogue.format("number-decimal-separator", None) {
            catalogue.style.decimal = decimal;
        }
        if let Some(group) = catalogue.format("number-group-separator", None) {
            catalogue.style.group = group;
        }
        if let Some(minimum) = catalogue
            .format("number-group-minimum", None)
            .and_then(|text| text.trim().parse().ok())
        {
            catalogue.style.minimum_grouping = minimum;
        }
        Some(catalogue)
    }

    fn format(&self, id: &str, args: Option<&FluentArgs>) -> Option<String> {
        let pattern = self.bundle.get_message(id)?.value()?;
        let mut errors = Vec::new();
        Some(
            self.bundle
                .format_pattern(pattern, args, &mut errors)
                .into_owned(),
        )
    }

    pub fn tag(&self) -> &'static str {
        self.tag
    }

    /// The name of the language in the language itself: "English",
    /// "Español (España)". A catalogue with no name gives its tag.
    pub fn name(&self) -> String {
        self.format("language-name", None)
            .unwrap_or_else(|| self.tag.to_owned())
    }

    pub fn number_style(&self) -> &NumberStyle {
        &self.style
    }
}

/// A whole number that a message holds goes through the style of the active
/// language, as each count that the code writes.
fn format_number<M>(value: &FluentValue, _: &M) -> Option<String> {
    match value {
        FluentValue::Number(number) if number.value.fract() == 0.0 && number.value.abs() < 9e15 => {
            Some(crate::view::format::grouped(number.value as i64))
        }
        _ => None,
    }
}

/// Each catalogue of the binary, read one time. The source is the first.
static LOADED: LazyLock<Vec<Arc<Catalogue>>> = LazyLock::new(|| {
    let mut loaded: Vec<Arc<Catalogue>> = CATALOGUES
        .iter()
        .filter_map(|(tag, files)| Catalogue::load(tag, files))
        .map(Arc::new)
        .collect();
    loaded.sort_by_key(|catalogue| (catalogue.tag != SOURCE, catalogue.tag));
    loaded
});

/// The English catalogue. With no English catalogue the binary is broken, and
/// the test of the catalogues says so; an empty bundle keeps the window up.
fn source() -> Arc<Catalogue> {
    static EMPTY: LazyLock<Arc<Catalogue>> =
        LazyLock::new(|| Arc::new(Catalogue::load(SOURCE, &[]).expect("`en` is a language tag")));
    LOADED
        .iter()
        .find(|catalogue| catalogue.tag == SOURCE)
        .cloned()
        .unwrap_or_else(|| EMPTY.clone())
}

/// The languages that the user can select, English first.
pub fn languages() -> Vec<Arc<Catalogue>> {
    LOADED.clone()
}

fn find(tag: &str) -> Option<Arc<Catalogue>> {
    LOADED
        .iter()
        .find(|catalogue| catalogue.tag.eq_ignore_ascii_case(tag))
        .cloned()
}

static ACTIVE: RwLock<Option<Arc<Catalogue>>> = RwLock::new(None);

#[cfg(test)]
thread_local! {
    static ACTIVE_IN_TEST: std::cell::RefCell<Option<Arc<Catalogue>>> =
        const { std::cell::RefCell::new(None) };
}

/// The active catalogue. The lock is held only to copy the pointer: a
/// formatter that asks for the style during a format takes it again.
pub fn active() -> Arc<Catalogue> {
    #[cfg(test)]
    if let Some(catalogue) = ACTIVE_IN_TEST.with(|active| active.borrow().clone()) {
        return catalogue;
    }
    ACTIVE
        .read()
        .ok()
        .and_then(|active| active.clone())
        .unwrap_or_else(source)
}

/// The tag of the active language.
pub fn current() -> &'static str {
    active().tag
}

/// Makes `tag` the active language and gives the tag that is now active. A
/// tag that no catalogue has gives English.
pub fn set(tag: &str) -> &'static str {
    let catalogue = find(tag).unwrap_or_else(source);
    let applied = catalogue.tag;
    #[cfg(test)]
    {
        ACTIVE_IN_TEST.with(|active| *active.borrow_mut() = Some(catalogue));
    }
    #[cfg(not(test))]
    if let Ok(mut active) = ACTIVE.write() {
        *active = Some(catalogue);
    }
    applied
}

/// The language that the user selected in Utilities: what the system says,
/// or one language.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum LanguagePreference {
    #[default]
    System,
    /// A tag, as the folder of its catalogue: `es-ES`. It stays also when
    /// this binary has no such catalogue, as a skin that is not in the folder.
    Fixed(String),
}

/// The value that `preferences.json` writes for [`LanguagePreference::System`].
const SYSTEM: &str = "system";

impl LanguagePreference {
    pub fn parse(text: &str) -> Self {
        let text = text.trim();
        if text.is_empty() || text.eq_ignore_ascii_case(SYSTEM) {
            Self::System
        } else {
            Self::Fixed(text.to_owned())
        }
    }

    /// The value of the selector and of the file.
    pub fn key(&self) -> &str {
        match self {
            Self::System => SYSTEM,
            Self::Fixed(tag) => tag,
        }
    }

    /// The tag of the catalogue for this preference, when the system asks
    /// for the languages in `system`, in its order. See [`negotiate`].
    pub fn resolve(&self, system: &[String]) -> &'static str {
        match self {
            Self::Fixed(tag) => match find(tag) {
                Some(catalogue) => catalogue.tag,
                None => negotiate(std::slice::from_ref(tag)),
            },
            Self::System => negotiate(system),
        }
    }

    /// Makes the language of this preference active, and gives its tag.
    pub fn apply(&self) -> &'static str {
        set(self.resolve(&system_languages()))
    }
}

impl Serialize for LanguagePreference {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.key())
    }
}

impl<'de> Deserialize<'de> for LanguagePreference {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|text| Self::parse(&text))
    }
}

/// The languages that the operating system asks for, in its order. The
/// system writes them in more than one form (`es_ES.UTF-8`, `es-ES`); the
/// negotiation reads each of them.
///
/// In the unit tests the system asks for nothing, thus each test reads
/// English on each machine, also on a machine in Spanish.
pub fn system_languages() -> Vec<String> {
    if cfg!(test) {
        return Vec::new();
    }
    sys_locale::get_locales().collect()
}

/// The best catalogue for the languages in `requested`: the same language and
/// region, then the same language in a different region (`es-MX` reads
/// `es-ES`), then English.
pub fn negotiate(requested: &[String]) -> &'static str {
    let requested: Vec<LanguageIdentifier> = requested
        .iter()
        .filter_map(|tag| {
            // `es_ES.UTF-8@euro` → `es-ES`.
            let tag = tag.split(['.', '@']).next().unwrap_or_default();
            tag.replace('_', "-").parse().ok()
        })
        .collect();
    let available: Vec<LanguageIdentifier> = LOADED
        .iter()
        .filter_map(|catalogue| catalogue.tag.parse().ok())
        .collect();
    let default: LanguageIdentifier = SOURCE.parse().expect("`en` is a language tag");
    let chosen = negotiate_languages(
        &requested,
        &available,
        Some(&default),
        NegotiationStrategy::Lookup,
    );
    chosen
        .first()
        .and_then(|language| find(&language.to_string()))
        .map_or(SOURCE, |catalogue| catalogue.tag)
}

// After the macro, so that the tests can call it.
#[cfg(test)]
mod tests;
