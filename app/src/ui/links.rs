//! The addresses that the interface can open in the browser of the user.
//!
//! The interface opens a link through [`open`], and [`open`] opens only what
//! [`is_allowed`] accepts. A link comes from data — the page of a game in a
//! store, as the store wrote it — and data of another person must not decide
//! what the system opens. See `docs/shell/links-go-through-an-allow-list.md`.

use gpui::App;
use metadata::luna::LunaRegion;

/// The pages of the setup screens. They are compared complete.
pub const STEAM_API_KEY: &str = "https://steamcommunity.com/dev/apikey";
pub const STEAM_ID: &str = "https://steamid.io";
pub const TWITCH_APPS: &str = "https://dev.twitch.tv/console/apps";
pub const GOG_CLIENT_SOURCE: &str =
    "https://github.com/Heroic-Games-Launcher/heroic-gogdl/blob/main/gogdl/auth.py";
pub const EPIC_CLIENT_SOURCE: &str =
    "https://github.com/legendary-gl/legendary/blob/master/legendary/api/egs.py";
pub const ITAD_APPS: &str = "https://isthereanydeal.com/apps/";

const EXACT: [&str; 6] = [
    STEAM_API_KEY,
    STEAM_ID,
    TWITCH_APPS,
    GOG_CLIENT_SOURCE,
    EPIC_CLIENT_SOURCE,
    ITAD_APPS,
];

/// The pages of a game. The address must start with one of these, and each of
/// them ends after the host and a path: an address cannot keep the start and
/// change the site.
const GAME_PAGES: [&str; 4] = [
    "https://www.igdb.com/games/",
    "https://store.steampowered.com/app/",
    "https://www.gog.com/game/",
    "https://isthereanydeal.com/game/",
];

/// Says if the interface can open this address.
pub fn is_allowed(url: &str) -> bool {
    // A control character or a space has no place in an address that a store
    // gave, and a browser can read it in more than one way.
    if url.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return false;
    }
    if EXACT.contains(&url) {
        return true;
    }
    if GAME_PAGES.iter().any(|page| has_page(url, page)) {
        return true;
    }
    // Luna: one site for each country that the catalogue supports, and only
    // the page of a game.
    LunaRegion::supported()
        .iter()
        .any(|region| has_page(url, &format!("https://{}/game/", region.domain)))
}

/// The address is under the page, and it names something there.
fn has_page(url: &str, page: &str) -> bool {
    url.len() > page.len() && url.starts_with(page)
}

/// Opens an address in the browser, if the interface can open it. `false`
/// says that the address was refused and nothing opened.
pub fn open(url: &str, cx: &App) -> bool {
    if !is_allowed(url) {
        return false;
    }
    cx.open_url(url);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_setup_pages_open() {
        for url in EXACT {
            assert!(is_allowed(url), "{url}");
        }
    }

    #[test]
    fn the_page_of_a_game_opens_in_each_store() {
        assert!(is_allowed("https://www.igdb.com/games/hades"));
        assert!(is_allowed("https://store.steampowered.com/app/1145360"));
        assert!(is_allowed("https://www.gog.com/game/hades"));
        assert!(is_allowed("https://isthereanydeal.com/game/hades/info/"));
    }

    #[test]
    fn each_country_of_luna_opens_the_page_of_a_game_and_nothing_else() {
        for region in LunaRegion::supported() {
            let site = region.domain;
            assert!(
                is_allowed(&format!("https://{site}/game/hades/B0")),
                "{site}"
            );
            assert!(!is_allowed(&format!("https://{site}/")), "{site}");
            assert!(!is_allowed(&format!("https://{site}/settings")), "{site}");
        }
    }

    #[test]
    fn an_address_that_is_not_in_the_list_does_not_open() {
        assert!(!is_allowed("https://example.com/"));
        assert!(!is_allowed("http://store.steampowered.com/app/1"));
        assert!(!is_allowed("file:///etc/passwd"));
        // The start of an allowed page, and a different site.
        assert!(!is_allowed("https://www.igdb.com.example.com/games/hades"));
        assert!(!is_allowed("https://steamid.io.example.com"));
        // The page itself, with nothing after it, names no game.
        assert!(!is_allowed("https://www.gog.com/game/"));
        assert!(!is_allowed("https://steamid.io/lookup"));
    }

    #[test]
    fn an_address_with_a_space_or_a_control_character_does_not_open() {
        assert!(!is_allowed("https://www.gog.com/game/hades\n--flag"));
        assert!(!is_allowed("https://www.gog.com/game/ha des"));
    }
}
