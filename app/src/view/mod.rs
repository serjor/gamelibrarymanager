//! What the screens show, with no window: the answer to "Do I have it?", the
//! filters, the sorts, the groups of "On sale", the ages of the data and the
//! labels. The screens in `crate::ui` only draw what these give.
//!
//! Nothing here knows GPUI. Each function takes the rows that the use cases
//! give and returns positions in them or text, thus you can test each rule
//! without you open a window.
//!
//! A function that selects or sorts rows returns **positions** (`Vec<usize>`)
//! in the slice that it received, and not references or copies. A screen keeps
//! the rows and the positions in the same state with no borrow between them,
//! and a list of thousands of rows moves integers and not records.

pub mod activity;
pub mod answer;
pub mod artwork;
pub mod family;
pub mod filters;
pub mod format;
pub mod freshness;
pub mod luna;
pub mod prices;
pub mod shelves;
pub mod sort;
pub mod status;
pub mod text;
pub mod time_to_beat;
pub mod wishlist;

/// The rows that the tests of this module build.
#[cfg(test)]
pub(crate) mod fixtures {
    use domain::{
        EntryKind, FamilyApp, FamilyOwner, GameId, LunaOffer, ManualWish, ManualWishId,
        PlatformFamily,
    };
    use storage::repositories::{LibraryRow, PriceRow};

    use crate::commands::ReviewItem;

    /// A record with one owned copy in Steam and no other data. The sort title
    /// is the title in lower case, as the storage writes it.
    pub(crate) fn row(title: &str) -> LibraryRow {
        LibraryRow {
            game_id: GameId::new(),
            title: title.to_owned(),
            sort_title: title.to_lowercase(),
            cover_url: None,
            summary: None,
            release_year: None,
            genres: Vec::new(),
            time_to_beat: None,
            owned_stores: vec!["steam".to_owned()],
            wishlist_stores: Vec::new(),
            manual_wishes: Vec::new(),
            store_cover_url: None,
            store_url: None,
            playtime_minutes: 0,
            last_played_at: None,
            status: None,
            rating: None,
            notes: None,
            luna: None,
            steam_family: None,
            store_titles: Vec::new(),
            steam_app_ids: Vec::new(),
            igdb_id: None,
        }
    }

    /// A record that is only on the wishlist of Steam.
    pub(crate) fn wished(title: &str) -> LibraryRow {
        LibraryRow {
            owned_stores: Vec::new(),
            wishlist_stores: vec!["steam".to_owned()],
            ..row(title)
        }
    }

    /// A wish that the user added by hand for `game`.
    pub(crate) fn manual_wish(
        game: &LibraryRow,
        family: PlatformFamily,
        model: &str,
    ) -> ManualWish {
        ManualWish {
            id: ManualWishId::new(),
            game_id: game.game_id,
            family,
            model: model.to_owned(),
        }
    }

    /// A price of `game` with a discount of 60 %.
    pub(crate) fn price(game: &LibraryRow) -> PriceRow {
        PriceRow {
            game_id: game.game_id,
            shop: "GOG".to_owned(),
            amount: 1599,
            regular: 3999,
            cut: 60,
            currency: "EUR".to_owned(),
            shops: 3,
            low_all_time: Some(899),
            low_year: Some(1349),
            itad_slug: Some("a-game".to_owned()),
            captured_at: 1_755_000_000,
        }
    }

    /// A copy that waits in the review queue, with no candidate.
    pub(crate) fn queued(title: &str, store: &'static str, kind: EntryKind) -> ReviewItem {
        ReviewItem {
            store_app_id: String::new(),
            last_played_at: None,
            playtime_minutes: None,
            store_entry_id: format!("entry-{title}"),
            store,
            title: title.to_owned(),
            cover_url: None,
            store_url: None,
            candidates: Vec::new(),
            kind,
            tie: false,
        }
    }

    /// A game that `owner` of the Steam family can lend.
    pub(crate) fn family_app(
        app_id: &str,
        title: &str,
        owner: &str,
        igdb_id: Option<i64>,
    ) -> FamilyApp {
        FamilyApp {
            app_id: app_id.to_owned(),
            title: title.to_owned(),
            last_played_at: None,
            playtime_minutes: None,
            owners: vec![FamilyOwner {
                steam_id: format!("7656119{app_id}"),
                name: Some(owner.to_owned()),
            }],
            igdb_id,
        }
    }

    /// A game of the Luna catalogue.
    pub(crate) fn luna_offer(title: &str) -> LunaOffer {
        LunaOffer {
            product_id: format!("amzn1.adg.product.{title}"),
            title: title.to_owned(),
            path: format!("/game/{}", title.to_lowercase().replace(' ', "-")),
            asin: None,
        }
    }

    /// The titles at `positions`, in that order.
    pub(crate) fn titles<'a>(rows: &'a [LibraryRow], positions: &[usize]) -> Vec<&'a str> {
        positions
            .iter()
            .map(|&at| rows[at].title.as_str())
            .collect()
    }
}
