//! The examination of the skins, examined.

use gpui::{px, rgba};
use serde_json::{Value, json};

use super::included::FILES;
use super::*;
use crate::commands::skins::{UserSkinFile, UserSkins};
use crate::ui::fonts::FAMILIES;
use crate::ui::theme::{Colours, DEFAULT_FONT, Mode, Theme};

const GUIDE: &str = include_str!("../../../SKINS.md");

/// A skin that changes one colour in each mode, with some fields replaced.
/// A `null` removes its field.
fn skin_text(overrides: Value) -> String {
    let mut skin = json!({
        "format": 2,
        "id": "test-skin",
        "name": "Test skin",
        "light": { "accent": "#3157d5" },
        "dark": { "accent": "#91a7ff" },
    });
    let fields = skin.as_object_mut().unwrap();
    for (key, value) in overrides.as_object().unwrap() {
        if value.is_null() {
            fields.remove(key);
        } else {
            fields.insert(key.clone(), value.clone());
        }
    }
    skin.to_string()
}

fn accepted(overrides: Value) -> (Skin, Vec<String>) {
    validate_skin(&skin_text(overrides)).unwrap()
}

fn refusal(text: &str) -> String {
    match validate_skin(text) {
        Ok(_) => panic!("the skin was accepted"),
        Err(reason) => reason,
    }
}

fn refused(overrides: Value) -> String {
    refusal(&skin_text(overrides))
}

fn folder(files: Vec<(&str, Result<String, &str>)>) -> UserSkins {
    UserSkins {
        dir: "/data/skins".to_string(),
        files: files
            .into_iter()
            .map(|(file, content)| UserSkinFile {
                file: file.to_string(),
                text: content.clone().ok(),
                error: content.err().map(str::to_string),
            })
            .collect(),
    }
}

/// A file as SKINS.md described it before format 2.
fn format_1_skin() -> String {
    json!({
        "format": 1,
        "id": "neon-night",
        "name": "Neon Night",
        "fonts": { "display": "Press Start 2P" },
        "shared": { "radius-s": "0px", "radius-m": "0px", "radius-l": "2px" },
        "light": { "accent": "#5a1cc8", "shadow-soft": "0 6px 18px rgba(17, 17, 17, 0.08)" },
        "dark": { "accent": "#b48cff", "scrim": "rgba(0, 0, 0, 0.68)" },
    })
    .to_string()
}

fn user_skin(id: &str) -> String {
    json!({ "format": 2, "id": id, "name": id, "light": {}, "dark": {} }).to_string()
}

// ---- The tokens ---------------------------------------------------------------

#[test]
fn the_default_skin_keeps_its_contrast_in_the_two_modes() {
    assert_eq!(check_contrast(&Colours::light(), Mode::Light), None);
    assert_eq!(check_contrast(&Colours::dark(), Mode::Dark), None);
}

#[test]
fn each_contrast_pair_names_two_tokens() {
    for pair in CONTRAST_PAIRS {
        assert!(Colours::NAMES.contains(&pair.text), "{}", pair.text);
        assert!(Colours::NAMES.contains(&pair.on), "{}", pair.on);
    }
}

#[test]
fn each_alias_gives_a_token_and_hides_none() {
    for (old, current) in TOKEN_ALIASES {
        assert!(Colours::NAMES.contains(current), "{current}");
        assert!(!Colours::NAMES.contains(old), "{old}");
    }
}

#[test]
fn black_on_white_is_21_to_1() {
    let ratio = contrast_ratio(rgba(0x000000ff), rgba(0xffffffff));
    assert!((ratio - 21.0).abs() < 1e-5, "{ratio}");
}

// ---- The values ---------------------------------------------------------------

#[test]
fn a_colour_has_the_two_forms_of_the_format() {
    assert_eq!(parse_colour("#3157D5"), Some(rgba(0x3157d5ff)));
    assert_eq!(parse_colour(" #3157d5 "), Some(rgba(0x3157d5ff)));
    assert_eq!(parse_colour("#00000080"), Some(rgba(0x00000080)));
}

#[test]
fn all_that_is_not_a_colour_of_the_format_is_refused() {
    for value in [
        "",
        "#",
        "#fff",
        "#fffff",
        "#fffffff",
        "#fffffffff",
        "#gggggg",
        "#+12345",
        "3157d5",
        "red",
        "transparent",
        "rgb(1, 2, 3)",
        "rgba(12, 19, 30, 0.58)",
        "var(--text)",
        "url(https://example.com/x.png)",
        "#ffffff; color: red",
        "#ffffff } body { display: none",
        "expression(alert(1))",
        "color-mix(in srgb, #fff 50%, #000)",
        "#ffffff #000000",
        "#ÿÿÿ",
    ] {
        assert_eq!(parse_colour(value), None, "{value}");
        let reason = refused(json!({ "light": { "background": value } }));
        assert_eq!(
            reason,
            format!("light.background: \"{value}\" is not a #rrggbb or #rrggbbaa colour")
        );
    }
}

#[test]
fn a_colour_that_is_not_a_string_is_refused_with_its_token() {
    assert_eq!(
        refused(json!({ "dark": { "accent": 9545727 } })),
        "dark.accent must be a string"
    );
    assert_eq!(
        refused(json!({ "light": ["#ffffff"] })),
        "light must be an object"
    );
}

#[test]
fn a_corner_is_a_number_of_pixels_in_its_limits() {
    let (skin, warnings) = accepted(json!({ "radius": { "s": 0, "m": 2.5, "l": 24 } }));
    assert_eq!(warnings, Vec::<String>::new());
    assert_eq!(
        skin.radius,
        SkinRadius {
            s: Some(0.0),
            m: Some(2.5),
            l: Some(24.0)
        }
    );

    assert_eq!(
        refused(json!({ "radius": { "m": "6px" } })),
        "radius.m: \"6px\" is not a number of pixels, with no unit"
    );
    assert_eq!(
        refused(json!({ "radius": { "m": "6" } })),
        "radius.m: \"6\" is not a number of pixels, with no unit"
    );
    assert_eq!(
        refused(json!({ "radius": { "l": 24.5 } })),
        "radius.l: 24.5 is outside 0–24"
    );
    assert_eq!(
        refused(json!({ "radius": { "s": -1 } })),
        "radius.s: -1 is outside 0–24"
    );
    assert_eq!(
        refused(json!({ "radius": { "s": true } })),
        "radius.s: true is not a number of pixels, with no unit"
    );
    assert_eq!(refused(json!({ "radius": 4 })), "radius must be an object");
}

// ---- validate_skin ------------------------------------------------------------

#[test]
fn a_skin_that_changes_some_tokens_is_accepted() {
    let (skin, warnings) = accepted(json!({ "author": "Ana", "radius": { "m": 0 } }));
    assert_eq!(warnings, Vec::<String>::new());
    assert_eq!(skin.id, "test-skin");
    assert_eq!(skin.name, "Test skin");
    assert_eq!(skin.author.as_deref(), Some("Ana"));
    assert_eq!(skin.fonts, SkinFonts::default());
    assert_eq!(
        skin.radius,
        SkinRadius {
            s: None,
            m: Some(0.0),
            l: None
        }
    );
    assert_eq!(
        skin.light.iter().collect::<Vec<_>>(),
        [("accent", rgba(0x3157d5ff))]
    );
    assert_eq!(
        skin.dark.iter().collect::<Vec<_>>(),
        [("accent", rgba(0x91a7ffff))]
    );
    assert_eq!(skin.light.get("accent"), Some(rgba(0x3157d5ff)));
    assert_eq!(skin.light.get("text"), None);
}

#[test]
fn a_file_that_is_not_a_skin_of_format_2_is_refused() {
    assert_eq!(refusal("{"), "the file is not JSON");
    assert_eq!(refusal(""), "the file is not JSON");
    assert_eq!(refusal("[]"), "the file is not a JSON object");
    assert_eq!(
        refused(json!({ "format": 3 })),
        "format 3 is not supported: this version reads format 2. See SKINS.md"
    );
    assert_eq!(
        refused(json!({ "format": "2" })),
        "format \"2\" is not supported: this version reads format 2. See SKINS.md"
    );
    assert_eq!(
        refused(json!({ "format": null })),
        "format null is not supported: this version reads format 2. See SKINS.md"
    );
    assert!(refused(json!({ "id": "Bad Id" })).starts_with("id must be"));
    assert!(refused(json!({ "id": "" })).starts_with("id must be"));
    assert!(refused(json!({ "id": "x".repeat(41) })).starts_with("id must be"));
    assert!(refused(json!({ "id": 7 })).starts_with("id must be"));
    assert_eq!(refused(json!({ "name": "" })), "name must be a text");
    assert_eq!(refused(json!({ "name": null })), "name must be a text");
    assert_eq!(
        refused(json!({ "name": "x".repeat(61) })),
        "name has more than 60 characters"
    );
    assert_eq!(
        refused(json!({ "author": "x".repeat(61) })),
        "author has more than 60 characters"
    );
    assert_eq!(refused(json!({ "author": 3 })), "author must be a text");
    assert_eq!(
        refused(json!({ "name": "one\ntwo" })),
        "name must be one line of text"
    );
}

#[test]
fn a_label_is_measured_in_characters_and_not_in_bytes() {
    let (skin, _) = accepted(json!({ "name": "ñ".repeat(60), "author": "  Ana  " }));
    assert_eq!(skin.name.chars().count(), 60);
    assert_eq!(skin.author.as_deref(), Some("Ana"));
}

#[test]
fn a_skin_of_format_1_is_refused_and_the_reason_points_to_the_guide() {
    let reason = refusal(&format_1_skin());
    assert!(reason.starts_with("format 1 is the format of an older version"));
    assert!(reason.contains("the format changed"));
    assert!(reason.contains("format 2"));
    assert!(reason.contains("SKINS.md"));
}

#[test]
fn a_file_that_is_too_large_is_refused_before_it_is_read() {
    let large = skin_text(json!({ "name": "x".repeat(70 * 1024) }));
    assert_eq!(refusal(&large), "it has more than 64 KB");
}

#[test]
fn a_skin_with_one_mode_only_is_refused() {
    assert_eq!(
        refused(json!({ "dark": null })),
        "dark is missing: a skin defines the two modes"
    );
    assert_eq!(
        refused(json!({ "light": null })),
        "light is missing: a skin defines the two modes"
    );
}

#[test]
fn a_skin_with_too_little_contrast_is_refused_with_the_pair_and_the_ratio() {
    assert_eq!(
        refused(json!({ "dark": { "text": "#0f141d" } })),
        "dark · text on background is 1.00:1, the minimum is 4.5:1"
    );
    assert_eq!(
        refused(json!({ "light": { "focus": "#f5f1e8" } })),
        "light · focus on background is 1.00:1, the minimum is 3:1"
    );
    assert_eq!(
        refused(json!({ "light": { "on-accent": "#3157d5" } })),
        "light · on-accent on accent is 1.00:1, the minimum is 4.5:1"
    );
}

#[test]
fn a_colour_with_alpha_is_measured_as_it_is_drawn_on_the_page() {
    // The ink of the Default skin at 20 %: on the paper it is a pale grey.
    assert!(
        refused(json!({ "light": { "text": "#18223033" } }))
            .starts_with("light · text on background is 1.")
    );
    // A surface with alpha goes on the page first. This one is black at 50 %
    // on the paper of the light mode: the ink is not readable on it.
    assert!(
        refused(json!({ "light": { "surface": "#00000080" } }))
            .starts_with("light · text on surface is ")
    );
    assert_eq!(
        refused(json!({ "light": { "background": "#f5f1e8fe" } })),
        "light · background must be opaque"
    );
}

#[test]
fn a_font_is_a_bundled_family_or_the_default() {
    assert_eq!(
        refused(json!({ "fonts": { "display": "Comic Sans MS" } })),
        "fonts.display: \"Comic Sans MS\" is not a bundled font family"
    );
    // A family is its exact name: not a file, and not a stack.
    for value in [
        "fonts/Evil.ttf",
        "/usr/share/fonts/x.ttf",
        "cinzel",
        "Cinzel, serif",
        "system",
        "",
    ] {
        assert_eq!(
            refused(json!({ "fonts": { "body": value } })),
            format!("fonts.body: \"{value}\" is not a bundled font family")
        );
    }
    assert_eq!(
        refused(json!({ "fonts": { "mono": 7 } })),
        "fonts.mono: 7 is not a bundled font family"
    );
    assert_eq!(
        refused(json!({ "fonts": "Cinzel" })),
        "fonts must be an object"
    );

    let (skin, warnings) = accepted(json!({
        "fonts": { "body": "default", "display": "Cinzel", "mono": "IBM Plex Mono" }
    }));
    assert_eq!(warnings, Vec::<String>::new());
    assert_eq!(
        skin.fonts,
        SkinFonts {
            body: None,
            display: Some("Cinzel"),
            mono: Some("IBM Plex Mono")
        }
    );
    for family in FAMILIES {
        let (skin, _) = accepted(json!({ "fonts": { "body": family } }));
        assert_eq!(skin.fonts.body, Some(*family));
    }
}

#[test]
fn what_a_later_version_can_add_is_ignored_with_a_warning() {
    let (skin, warnings) = accepted(json!({
        "images": { "wall": "wall.png" },
        "fonts": { "caption": "Cinzel" },
        "radius": { "xl": 40 },
        "light": { "accent": "#3157d5", "glow-strong": "url(x)" },
    }));
    assert_eq!(
        warnings,
        [
            "images is not a field of format 2, and it is ignored",
            "fonts.caption is not a font slot, and it is ignored",
            "radius.xl is not a corner, and it is ignored",
            "light.glow-strong is not a token of this version, and it is ignored",
        ]
    );
    assert_eq!(
        skin.light.iter().collect::<Vec<_>>(),
        [("accent", rgba(0x3157d5ff))]
    );
    assert_eq!(skin.radius, SkinRadius::default());
}

#[test]
fn what_format_2_does_not_have_any_more_is_ignored_with_a_warning() {
    // The parts of format 1 that are not skinnable now.
    let (_, warnings) = accepted(json!({
        "shared": { "motion-fast": "90ms" },
        "light": { "accent": "#3157d5", "radius-m": "0px" },
        "dark": { "accent": "#91a7ff", "shadow-soft": "0 6px 18px #000000" },
    }));
    assert_eq!(
        warnings,
        [
            "shared is not a field of format 2, and it is ignored",
            "light.radius-m is not a token of this version, and it is ignored",
            "dark.shadow-soft is not a token of this version, and it is ignored",
        ]
    );
}

#[test]
fn the_schema_field_of_an_editor_gives_no_warning() {
    let (_, warnings) = accepted(json!({ "$schema": "./skin.schema.json" }));
    assert_eq!(warnings, Vec::<String>::new());
}

// ---- Skin::apply --------------------------------------------------------------

#[test]
fn a_skin_gives_the_values_of_the_mode_on_the_default_tokens() {
    let (skin, _) = accepted(json!({
        "fonts": { "display": "Cinzel" },
        "radius": { "m": 0 },
    }));

    let dark = skin.apply(Mode::Dark);
    assert_eq!(dark.mode, Mode::Dark);
    assert_eq!(dark.colours.accent, rgba(0x91a7ffff));
    let light = skin.apply(Mode::Light);
    assert_eq!(light.mode, Mode::Light);
    assert_eq!(light.colours.accent, rgba(0x3157d5ff));

    // What the skin does not give is the Default skin.
    let standard = Theme::standard(Mode::Dark);
    assert_eq!(dark.colours.text, standard.colours.text);
    assert_eq!(dark.font.as_ref(), DEFAULT_FONT);
    assert_eq!(dark.font_display.as_ref(), "Cinzel");
    assert_eq!(dark.font_mono.as_ref(), DEFAULT_FONT);
    assert_eq!(dark.radius_s, standard.radius_s);
    assert_eq!(dark.radius_m, px(0.));
    assert_eq!(dark.radius_l, standard.radius_l);
}

#[test]
fn a_skin_with_no_value_is_the_default_skin() {
    let (skin, _) = validate_skin(&user_skin("empty")).unwrap();
    for mode in [Mode::Light, Mode::Dark] {
        assert_eq!(skin.apply(mode), Theme::standard(mode));
        assert_eq!(theme_for(Some(&skin), mode), Theme::standard(mode));
        assert_eq!(theme_for(None, mode), Theme::standard(mode));
    }
}

// ---- The included skins -------------------------------------------------------

#[test]
fn the_included_skins_are_ten_with_different_ids_and_names() {
    let skins = included_skins();
    assert_eq!(skins.len(), 10);
    for field in [
        |skin: &Skin| skin.id.clone(),
        |skin: &Skin| skin.name.clone(),
    ] {
        let mut values: Vec<String> = skins.iter().map(field).collect();
        values.sort();
        values.dedup();
        assert_eq!(values.len(), 10);
    }
}

#[test]
fn each_included_skin_passes_the_examination_of_a_skin_of_another_person() {
    for ((file, text), skin) in FILES.iter().zip(included_skins()) {
        let (examined, warnings) =
            validate_skin(text).unwrap_or_else(|reason| panic!("{file}: {reason}"));
        assert_eq!(warnings, Vec::<String>::new(), "{file}");
        assert_eq!(&examined, skin, "{file}");
        assert_eq!(*file, format!("{}.json", skin.id));
        // The examination measured the two modes. Measure what is applied too.
        for mode in [Mode::Light, Mode::Dark] {
            assert_eq!(
                check_contrast(&skin.apply(mode).colours, mode),
                None,
                "{file}"
            );
        }
    }
}

#[test]
fn each_included_skin_gives_each_colour_in_the_two_modes() {
    // A skin that gives only some colours takes the others from the Default
    // palette, which was not made for its background.
    let mut all: Vec<&str> = Colours::NAMES.to_vec();
    all.sort_unstable();
    for skin in included_skins() {
        for colours in [&skin.light, &skin.dark] {
            let mut given: Vec<&str> = colours.iter().map(|(token, _)| token).collect();
            given.sort_unstable();
            assert_eq!(given, all, "{}", skin.id);
        }
    }
}

// ---- The skins folder ---------------------------------------------------------

#[test]
fn the_folder_gives_the_skins_and_says_why_the_other_files_are_not_skins() {
    let pale = json!({
        "format": 2, "id": "pale", "name": "pale",
        "light": { "text": "#f5f1e8" }, "dark": {},
    });
    let set = load_user_skins(&folder(vec![
        ("good.json", Ok(user_skin("good"))),
        ("big.json", Err("it has more than 64 KB")),
        ("broken.json", Ok("{".to_string())),
        ("pale.json", Ok(pale.to_string())),
    ]));
    assert_eq!(
        set.skins
            .iter()
            .map(|skin| skin.id.as_str())
            .collect::<Vec<_>>(),
        ["good"]
    );
    let notice = |file: &str, message: &str| SkinNotice {
        file: file.to_string(),
        message: message.to_string(),
    };
    assert_eq!(
        set.refused,
        [
            notice("big.json", "it has more than 64 KB"),
            notice("broken.json", "the file is not JSON"),
            notice(
                "pale.json",
                "light · text on background is 1.00:1, the minimum is 4.5:1"
            ),
        ]
    );
    assert_eq!(set.warnings, []);
}

#[test]
fn a_file_with_no_text_and_no_error_is_refused() {
    let mut files = folder(vec![("odd.json", Err("x"))]);
    files.files[0].error = None;
    assert_eq!(
        load_user_skins(&files).refused[0].message,
        "it was not read"
    );
}

#[test]
fn two_files_with_one_id_are_both_refused() {
    let later = json!({
        "format": 2, "id": "same", "name": "same", "images": {}, "light": {}, "dark": {},
    });
    let set = load_user_skins(&folder(vec![
        ("a.json", Ok(user_skin("same"))),
        ("b.json", Ok(later.to_string())),
        ("c.json", Ok(user_skin("other"))),
    ]));
    assert_eq!(set.skins.len(), 1);
    assert_eq!(set.skins[0].id, "other");
    assert_eq!(
        set.refused
            .iter()
            .map(|notice| notice.file.as_str())
            .collect::<Vec<_>>(),
        ["a.json", "b.json"]
    );
    assert_eq!(
        set.refused[0].message,
        "the id \"same\" is in more than one file"
    );
    // A warning is for a skin that is applied.
    assert_eq!(set.warnings, []);
}

#[test]
fn a_file_with_the_id_of_an_included_skin_is_refused() {
    let set = load_user_skins(&folder(vec![("mine.json", Ok(user_skin("arcade")))]));
    assert_eq!(set.skins, []);
    assert_eq!(
        set.refused[0].message,
        "the id \"arcade\" is the id of an included skin: give it a different id"
    );
}

#[test]
fn a_skin_of_the_folder_keeps_its_warnings_with_the_name_of_the_file() {
    let later = json!({
        "format": 2, "id": "later", "name": "later",
        "images": { "wall": "wall.png" }, "light": {}, "dark": {},
    });
    let set = load_user_skins(&folder(vec![("later.json", Ok(later.to_string()))]));
    assert_eq!(set.skins.len(), 1);
    assert_eq!(
        set.warnings,
        [SkinNotice {
            file: "later.json".to_string(),
            message: "images is not a field of format 2, and it is ignored".to_string(),
        }]
    );
}

#[test]
fn an_old_skin_in_the_folder_is_refused_with_the_new_reason() {
    let set = load_user_skins(&folder(vec![("old.json", Ok(format_1_skin()))]));
    assert_eq!(set.skins, []);
    assert!(set.refused[0].message.contains("SKINS.md"));
}

// ---- The keys -----------------------------------------------------------------

#[test]
fn a_key_is_read_and_written_as_the_same_text() {
    for (text, key) in [
        ("default", SkinKey::Default),
        ("builtin:arcade", SkinKey::Included("arcade".to_string())),
        ("user:neon-night", SkinKey::User("neon-night".to_string())),
    ] {
        assert_eq!(SkinKey::parse(text), Some(key.clone()));
        assert_eq!(text.parse::<SkinKey>(), Ok(key.clone()));
        assert_eq!(key.to_string(), text);
    }
    for text in [
        "",
        "arcade",
        "builtin:",
        "user:",
        "included:arcade",
        "Default",
    ] {
        assert_eq!(SkinKey::parse(text), None, "{text}");
        assert!(text.parse::<SkinKey>().is_err(), "{text}");
    }
    assert_eq!(SkinKey::default(), SkinKey::Default);
}

#[test]
fn a_key_finds_its_skin_among_the_included_or_in_the_folder() {
    let set = load_user_skins(&folder(vec![("mine.json", Ok(user_skin("mine")))]));
    let arcade = &included_skins()[0];
    assert_eq!(arcade.id, "arcade");

    assert_eq!(resolve(&SkinKey::Default, &set), None);
    assert_eq!(resolve(&SkinKey::included(arcade), &set), Some(arcade));
    assert_eq!(
        resolve(&SkinKey::user(&set.skins[0]), &set),
        Some(&set.skins[0])
    );
    // The prefix decides the list: the two lists do not mix.
    assert_eq!(resolve(&SkinKey::User("arcade".to_string()), &set), None);
    assert_eq!(resolve(&SkinKey::Included("mine".to_string()), &set), None);
}

#[test]
fn a_skin_that_left_the_folder_gives_a_notice_and_no_other_key_does() {
    let empty = UserSkinSet::default();
    let gone = SkinKey::User("gone".to_string());
    assert_eq!(
        missing_skin_notice(&gone, &empty).as_deref(),
        Some(
            "The skin \"gone\" is not in the skins folder or is not valid. \
             Default is applied until it comes back."
        )
    );
    assert_eq!(missing_skin_notice(&SkinKey::Default, &empty), None);
    assert_eq!(
        missing_skin_notice(&SkinKey::Included("arcade".to_string()), &empty),
        None
    );
    let set = load_user_skins(&folder(vec![("gone.json", Ok(user_skin("gone")))]));
    assert_eq!(missing_skin_notice(&gone, &set), None);
}

#[test]
fn the_selector_offers_default_then_the_included_skins_then_the_folder() {
    let with_author = json!({
        "format": 2, "id": "neon", "name": "Neon", "author": "Ana", "light": {}, "dark": {},
    });
    let set = load_user_skins(&folder(vec![
        ("mine.json", Ok(user_skin("mine"))),
        ("neon.json", Ok(with_author.to_string())),
    ]));
    let choices = skin_choices(&set);

    assert_eq!(choices.included.len(), 11);
    assert_eq!(choices.included[0].key, SkinKey::Default);
    assert_eq!(choices.included[0].name, "Default");
    assert_eq!(choices.included[1].key.to_string(), "builtin:arcade");
    assert_eq!(choices.included[1].name, "Arcade");
    assert_eq!(choices.included[10].key.to_string(), "builtin:souls");

    assert_eq!(
        choices
            .user
            .iter()
            .map(|choice| (choice.key.to_string(), choice.name.clone()))
            .collect::<Vec<_>>(),
        [
            ("user:mine".to_string(), "mine".to_string()),
            ("user:neon".to_string(), "Neon · Ana".to_string()),
        ]
    );
}

// ---- The preferences ----------------------------------------------------------

#[test]
fn the_mode_follows_the_system_only_for_the_system_preference() {
    assert_eq!(ThemePreference::System.mode(false), Mode::Light);
    assert_eq!(ThemePreference::System.mode(true), Mode::Dark);
    assert_eq!(ThemePreference::Light.mode(true), Mode::Light);
    assert_eq!(ThemePreference::Dark.mode(false), Mode::Dark);
    assert_eq!(
        ThemePreference::ALL.map(ThemePreference::label),
        ["System", "Light", "Dark"]
    );
}

#[test]
fn the_preferences_with_no_file_are_system_and_default() {
    let dir = tempfile::tempdir().unwrap();
    let preferences = Preferences::load(dir.path());
    assert_eq!(preferences, Preferences::default());
    assert_eq!(preferences.theme, ThemePreference::System);
    assert_eq!(preferences.skin, "default");
    assert_eq!(preferences.skin_key(), SkinKey::Default);
    assert_eq!(
        preferences.language,
        crate::i18n::LanguagePreference::System
    );
    // To read makes no file.
    assert!(!dir.path().join(PREFERENCES_FILE).exists());
}

#[test]
fn the_preferences_come_back_as_they_were_saved() {
    let dir = tempfile::tempdir().unwrap();
    // The data directory does not exist at the first start.
    let data_dir = dir.path().join("data");
    let mut preferences = Preferences {
        theme: ThemePreference::Dark,
        language: crate::i18n::LanguagePreference::Fixed("es-ES".to_owned()),
        ..Preferences::default()
    };
    preferences.set_skin(&SkinKey::User("neon-night".to_string()));
    preferences.save(&data_dir).unwrap();

    assert_eq!(Preferences::load(&data_dir), preferences);
    let text = std::fs::read_to_string(data_dir.join(PREFERENCES_FILE)).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&text).unwrap(),
        json!({
            "theme": "dark",
            "skin": "user:neon-night",
            "auto_sync": true,
            "language": "es-ES",
        })
    );
    // The file was moved to its place, and nothing stays beside it.
    assert_eq!(std::fs::read_dir(&data_dir).unwrap().count(), 1);

    preferences.theme = ThemePreference::Light;
    preferences.save(&data_dir).unwrap();
    assert_eq!(Preferences::load(&data_dir).theme, ThemePreference::Light);
}

#[test]
fn a_preferences_file_that_cannot_be_read_gives_the_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(PREFERENCES_FILE);
    for text in ["", "{", "[]", "null", "\"dark\""] {
        std::fs::write(&file, text).unwrap();
        assert_eq!(
            Preferences::load(dir.path()),
            Preferences::default(),
            "{text}"
        );
    }
    std::fs::write(&file, [0xff, 0xfe, 0x00]).unwrap();
    assert_eq!(Preferences::load(dir.path()), Preferences::default());
    // A folder in the place of the file.
    std::fs::remove_file(&file).unwrap();
    std::fs::create_dir(&file).unwrap();
    assert_eq!(Preferences::load(dir.path()), Preferences::default());
}

#[test]
fn one_bad_preference_does_not_remove_the_other() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(PREFERENCES_FILE);

    std::fs::write(&file, r#"{ "theme": "sepia", "skin": "builtin:souls" }"#).unwrap();
    let preferences = Preferences::load(dir.path());
    assert_eq!(preferences.theme, ThemePreference::System);
    assert_eq!(preferences.skin, "builtin:souls");

    std::fs::write(&file, r#"{ "theme": "light", "skin": 7, "later": true }"#).unwrap();
    let preferences = Preferences::load(dir.path());
    assert_eq!(preferences.theme, ThemePreference::Light);
    assert_eq!(preferences.skin, "default");

    std::fs::write(&file, r#"{ "theme": "dark", "skin": "souls" }"#).unwrap();
    assert_eq!(Preferences::load(dir.path()).skin, "default");
}

#[test]
fn a_file_with_no_switch_gives_the_switch_on() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(PREFERENCES_FILE);
    // The file of a version before 0.16.0 has no switch.
    std::fs::write(&file, r#"{ "theme": "dark", "skin": "default" }"#).unwrap();
    let preferences = Preferences::load(dir.path());
    assert!(preferences.auto_sync);
    assert_eq!(preferences.theme, ThemePreference::Dark);
    assert!(Preferences::default().auto_sync);

    std::fs::write(&file, r#"{ "auto_sync": false }"#).unwrap();
    assert!(!Preferences::load(dir.path()).auto_sync);
}

#[test]
fn a_bad_switch_does_not_touch_the_theme() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(PREFERENCES_FILE);
    std::fs::write(
        &file,
        r#"{ "theme": "light", "skin": "builtin:souls", "auto_sync": "sometimes" }"#,
    )
    .unwrap();

    let preferences = Preferences::load(dir.path());

    assert!(preferences.auto_sync, "a bad value gives the default");
    assert_eq!(preferences.theme, ThemePreference::Light);
    assert_eq!(preferences.skin, "builtin:souls");
}

#[test]
fn the_preferences_give_the_tokens_of_their_skin_and_mode() {
    let set = load_user_skins(&folder(vec![("mine.json", Ok(skin_text(json!({}))))]));
    let mut preferences = Preferences::default();
    assert_eq!(preferences.theme(&set, true), Theme::standard(Mode::Dark));
    assert_eq!(preferences.active_skin(&set), None);

    preferences.set_skin(&SkinKey::User("test-skin".to_string()));
    assert_eq!(preferences.active_skin(&set), Some(&set.skins[0]));
    assert_eq!(
        preferences.theme(&set, false).colours.accent,
        rgba(0x3157d5ff)
    );
    preferences.theme = ThemePreference::Dark;
    assert_eq!(
        preferences.theme(&set, false).colours.accent,
        rgba(0x91a7ffff)
    );

    // The file leaves the folder: Default is drawn, and the choice stays.
    let empty = UserSkinSet::default();
    assert_eq!(
        preferences.theme(&empty, false),
        Theme::standard(Mode::Dark)
    );
    assert_eq!(preferences.skin, "user:test-skin");

    // A text that is not a key is the Default skin.
    preferences.skin = "nonsense".to_string();
    assert_eq!(preferences.skin_key(), SkinKey::Default);
}

// ---- SKINS.md -----------------------------------------------------------------

fn guide_example() -> &'static str {
    let start = GUIDE
        .find("## A complete example")
        .expect("SKINS.md has the section of the example");
    let section = &GUIDE[start..];
    let open = section.find("```json\n").expect("the example is JSON") + "```json\n".len();
    let close = section[open..].find("```").unwrap();
    &section[open..open + close]
}

#[test]
fn the_guide_gives_an_example_that_is_applied_with_no_warning() {
    let (skin, warnings) = validate_skin(guide_example()).unwrap();
    assert_eq!(warnings, Vec::<String>::new());
    // The example shows each part of the format.
    assert!(skin.author.is_some());
    assert!(skin.fonts.display.is_some());
    assert!(skin.radius.s.is_some() && skin.radius.m.is_some() && skin.radius.l.is_some());
    assert!(!skin.light.is_empty() && !skin.dark.is_empty());
    assert_eq!(skin.light.len(), skin.dark.len());
}

#[test]
fn the_guide_names_each_token_each_font_and_each_contrast_pair() {
    for token in Colours::NAMES {
        assert!(GUIDE.contains(&format!("`{token}`")), "{token}");
    }
    for family in FAMILIES {
        assert!(GUIDE.contains(family), "{family}");
    }
    for pair in CONTRAST_PAIRS {
        assert!(GUIDE.contains(&format!("`{}`", pair.text)), "{}", pair.text);
        assert!(GUIDE.contains(&format!("`{}`", pair.on)), "{}", pair.on);
    }
    assert!(GUIDE.contains(&format!("\"format\": {SKIN_FORMAT}")));
}

#[test]
fn the_guide_gives_the_folder_and_the_limits_of_the_code() {
    use crate::commands::skins::{MAX_SKIN_BYTES, MAX_SKIN_FILES, SKINS_DIR};
    use crate::state::SERVICE;

    // `crate::ui::data_dir` is the data folder of the system and `SERVICE`.
    for folder in [
        format!("`~/.local/share/{SERVICE}/{SKINS_DIR}`"),
        format!("`~/Library/Application Support/{SERVICE}/{SKINS_DIR}`"),
        format!("`%APPDATA%\\{SERVICE}\\{SKINS_DIR}`"),
    ] {
        assert!(GUIDE.contains(&folder), "{folder}");
    }
    for limit in [
        format!("{} KB or less", MAX_SKIN_BYTES / 1024),
        format!("The first {MAX_SKIN_FILES} files"),
        format!("from `{RADIUS_MIN}` to `{RADIUS_MAX}`"),
        format!("up to {MAX_LABEL} characters"),
        "The `id` of an included skin is refused".to_string(),
    ] {
        assert!(GUIDE.contains(&limit), "{limit}");
    }
}
