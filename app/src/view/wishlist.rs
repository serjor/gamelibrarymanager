//! The filter and the sort of the wishlist, pure and out of the interface, as
//! the ones of the library are.
//!
//! They are not the filters of the library: this screen makes its own division
//! (see `docs/ui/one-state-for-the-two-view-modes.md`), and the questions are
//! different. Here you do not ask about a status or about hours, you ask what
//! is inexpensive now, where you want it, and whether Luna already gives it to
//! you.

use std::borrow::Cow;
use std::collections::BTreeSet;

use domain::PlatformFamily;
use storage::repositories::{LibraryRow, PriceRow};

use super::prices::{Wish, at_all_time_low};
use super::sort::{SortKey, compare_keys};
use super::text::{compare_titles, contains_folded, fold};

/// What the filter by price asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PriceFilter {
    /// The games with a price.
    Priced,
    /// The games with no price.
    NoPrice,
    /// The games with a discount. No discount is not a discount.
    Discounted,
    /// The games at their all-time low.
    Low,
}

/// What the filter by Luna asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LunaFilter {
    On,
    Off,
}

/// The filters of the wishlist. `None` in a field is "do not filter by this",
/// and [`WishFilters::default`] filters nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WishFilters {
    pub search: String,
    /// A store whose wishlist has the game.
    pub store: Option<String>,
    /// A device family of a wish that the user added by hand.
    pub device: Option<PlatformFamily>,
    pub price: Option<PriceFilter>,
    pub luna: Option<LunaFilter>,
}

impl WishFilters {
    /// Whether no filter is set.
    pub fn is_empty(&self) -> bool {
        self.search.trim().is_empty()
            && self.store.is_none()
            && self.device.is_none()
            && self.price.is_none()
            && self.luna.is_none()
    }
}

/// The wishes that pass the filters, in the order of `list`. `rows` and
/// `prices` must be the ones that `wishes` received.
pub fn apply_wish_filters(
    rows: &[LibraryRow],
    prices: &[PriceRow],
    list: &[Wish],
    filters: &WishFilters,
) -> Vec<Wish> {
    let needle = fold(filters.search.trim());

    list.iter()
        .copied()
        .filter(|wish| matches(wish.game(rows), wish.price(prices), filters, &needle))
        .collect()
}

fn matches(
    game: &LibraryRow,
    price: Option<&PriceRow>,
    filters: &WishFilters,
    needle: &str,
) -> bool {
    if !contains_folded(&game.title, needle) {
        return false;
    }
    if let Some(store) = &filters.store
        && !game.wishlist_stores.contains(store)
    {
        return false;
    }
    if let Some(device) = filters.device
        && !game.manual_wishes.iter().any(|wish| wish.family == device)
    {
        return false;
    }
    let price_passes = match filters.price {
        None => true,
        Some(PriceFilter::Priced) => price.is_some(),
        Some(PriceFilter::NoPrice) => price.is_none(),
        Some(PriceFilter::Discounted) => price.is_some_and(|price| price.cut > 0),
        Some(PriceFilter::Low) => price.is_some_and(at_all_time_low),
    };
    if !price_passes {
        return false;
    }
    match filters.luna {
        None => true,
        Some(LunaFilter::On) => game.luna.is_some(),
        Some(LunaFilter::Off) => game.luna.is_none(),
    }
}

/// The stores whose wishlist has a game of the list, with no repeats and
/// sorted.
pub fn collect_wish_stores(rows: &[LibraryRow], list: &[Wish]) -> Vec<String> {
    list.iter()
        .flat_map(|wish| &wish.game(rows).wishlist_stores)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .cloned()
        .collect()
}

/// The device families of the wishes that the user added by hand, with no
/// repeats and in the order in which the list has them.
pub fn collect_wish_devices(rows: &[LibraryRow], list: &[Wish]) -> Vec<PlatformFamily> {
    let mut devices = Vec::new();
    for wish in list {
        for manual in &wish.game(rows).manual_wishes {
            if !devices.contains(&manual.family) {
                devices.push(manual.family);
            }
        }
    }
    devices
}

/// The columns that the wishlist can sort by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WishSortField {
    Title,
    Price,
    Discount,
    /// The all-time low.
    Low,
    /// The low of the last year.
    Year,
}

/// A column and a direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WishSort {
    pub field: WishSortField,
    pub desc: bool,
}

/// The largest discount first: what turns a wishlist into a decision to buy.
impl Default for WishSort {
    fn default() -> Self {
        Self {
            field: WishSortField::Discount,
            desc: true,
        }
    }
}

/// The direction that a first click on a column gives, as the value of
/// `desc`. A discount is read from the largest; a price, from the lowest.
pub fn first_direction(field: WishSortField) -> bool {
    field == WishSortField::Discount
}

fn value<'a>(
    game: &'a LibraryRow,
    price: Option<&PriceRow>,
    field: WishSortField,
) -> Option<SortKey<'a>> {
    match field {
        WishSortField::Title => Some(SortKey::Text(Cow::Borrowed(&game.sort_title))),
        WishSortField::Price => price.map(|price| SortKey::Number(price.amount)),
        WishSortField::Discount => price.map(|price| SortKey::Number(price.cut)),
        WishSortField::Low => price
            .and_then(|price| price.low_all_time)
            .map(SortKey::Number),
        WishSortField::Year => price.and_then(|price| price.low_year).map(SortKey::Number),
    }
}

/// The wishes in order. `rows` and `prices` must be the ones that `wishes`
/// received. The list that comes in does not change.
///
/// The games with no data go last **in the two directions**, as in the
/// library: to invert the order to see the most expensive must not fill the
/// first screen with the games that have no price. Between equal games the
/// title decides, so that the order stays.
pub fn apply_wish_sort(
    rows: &[LibraryRow],
    prices: &[PriceRow],
    list: &[Wish],
    sort: WishSort,
) -> Vec<Wish> {
    let mut sorted = list.to_vec();
    sorted.sort_by(|a, b| {
        let (game_a, game_b) = (a.game(rows), b.game(rows));
        compare_keys(
            value(game_a, a.price(prices), sort.field),
            value(game_b, b.price(prices), sort.field),
            sort.desc,
            || compare_titles(&game_a.sort_title, &game_b.sort_title),
        )
    });
    sorted
}

#[cfg(test)]
mod tests {
    use domain::LunaMark;

    use super::*;
    use crate::view::fixtures::{manual_wish, price, wished};
    use crate::view::prices::wishes;

    struct List {
        rows: Vec<LibraryRow>,
        prices: Vec<PriceRow>,
        list: Vec<Wish>,
    }

    impl List {
        fn titles(&self, list: &[Wish]) -> Vec<&str> {
            list.iter()
                .map(|wish| wish.game(&self.rows).title.as_str())
                .collect()
        }

        fn filtered(&self, filters: &WishFilters) -> Vec<&str> {
            self.titles(&apply_wish_filters(
                &self.rows,
                &self.prices,
                &self.list,
                filters,
            ))
        }

        fn sorted(&self, field: WishSortField, desc: bool) -> Vec<&str> {
            self.titles(&apply_wish_sort(
                &self.rows,
                &self.prices,
                &self.list,
                WishSort { field, desc },
            ))
        }
    }

    fn list() -> List {
        let hades = LibraryRow {
            wishlist_stores: vec!["gog".to_owned()],
            ..wished("Hades")
        };
        let mut pokemon = wished("Pokémon Legends");
        pokemon.wishlist_stores.clear();
        pokemon.manual_wishes = vec![manual_wish(&pokemon, PlatformFamily::Nintendo, "Switch 2")];
        let silksong = LibraryRow {
            luna: Some(LunaMark {
                title: "Silksong".to_owned(),
                url: "https://luna.amazon.com/x".to_owned(),
            }),
            ..wished("Silksong")
        };
        let tunic = wished("Tunic");

        let prices = vec![
            PriceRow {
                amount: 2399,
                cut: 40,
                low_all_time: Some(1999),
                low_year: Some(2399),
                ..price(&hades)
            },
            PriceRow {
                amount: 899,
                cut: 75,
                low_all_time: Some(899),
                low_year: None,
                ..price(&silksong)
            },
            PriceRow {
                amount: 2499,
                cut: 0,
                regular: 2499,
                low_all_time: None,
                low_year: None,
                ..price(&tunic)
            },
        ];
        let rows = vec![hades, pokemon, silksong, tunic];
        let list = wishes(&rows, &prices);
        List { rows, prices, list }
    }

    #[test]
    fn with_no_filter_nothing_goes_away() {
        let all = list();
        assert!(WishFilters::default().is_empty());
        assert_eq!(all.filtered(&WishFilters::default()).len(), 4);
    }

    #[test]
    fn the_search_ignores_accents_and_capitals() {
        let all = list();
        let found = all.filtered(&WishFilters {
            search: "POKEMON".to_owned(),
            ..WishFilters::default()
        });
        assert_eq!(found, ["Pokémon Legends"]);
    }

    #[test]
    fn filters_by_the_store_of_the_wishlist_and_by_the_device_of_a_manual_wish() {
        let all = list();
        assert_eq!(
            all.filtered(&WishFilters {
                store: Some("gog".to_owned()),
                ..WishFilters::default()
            }),
            ["Hades"]
        );
        assert_eq!(
            all.filtered(&WishFilters {
                device: Some(PlatformFamily::Nintendo),
                ..WishFilters::default()
            }),
            ["Pokémon Legends"]
        );
    }

    #[test]
    fn filters_by_what_the_price_says() {
        let all = list();
        let by = |value: PriceFilter| {
            let mut found = all.filtered(&WishFilters {
                price: Some(value),
                ..WishFilters::default()
            });
            found.sort_unstable();
            found
        };

        assert_eq!(by(PriceFilter::Priced), ["Hades", "Silksong", "Tunic"]);
        assert_eq!(by(PriceFilter::NoPrice), ["Pokémon Legends"]);
        // No discount is not a discount.
        assert_eq!(by(PriceFilter::Discounted), ["Hades", "Silksong"]);
        assert_eq!(by(PriceFilter::Low), ["Silksong"]);
    }

    #[test]
    fn filters_by_luna() {
        let all = list();
        assert_eq!(
            all.filtered(&WishFilters {
                luna: Some(LunaFilter::On),
                ..WishFilters::default()
            }),
            ["Silksong"]
        );
        assert_eq!(
            all.filtered(&WishFilters {
                luna: Some(LunaFilter::Off),
                ..WishFilters::default()
            })
            .len(),
            3
        );
    }

    #[test]
    fn offers_only_the_stores_and_the_devices_that_the_list_has() {
        let all = list();
        assert_eq!(collect_wish_stores(&all.rows, &all.list), ["gog", "steam"]);
        assert_eq!(
            collect_wish_devices(&all.rows, &all.list),
            [PlatformFamily::Nintendo]
        );
    }

    #[test]
    fn by_default_the_largest_discount_first_and_no_price_last() {
        let all = list();
        let sort = WishSort::default();
        assert_eq!(
            all.sorted(sort.field, sort.desc),
            ["Silksong", "Hades", "Tunic", "Pokémon Legends"]
        );
    }

    #[test]
    fn by_price_in_the_two_directions_and_no_price_is_last_in_both() {
        let all = list();
        assert_eq!(
            all.sorted(WishSortField::Price, false),
            ["Silksong", "Hades", "Tunic", "Pokémon Legends"]
        );
        assert_eq!(
            all.sorted(WishSortField::Price, true),
            ["Tunic", "Hades", "Silksong", "Pokémon Legends"]
        );
    }

    #[test]
    fn by_title() {
        let all = list();
        assert_eq!(
            all.sorted(WishSortField::Title, false),
            ["Hades", "Pokémon Legends", "Silksong", "Tunic"]
        );
    }

    #[test]
    fn by_the_lows_with_a_game_that_was_never_discounted_last() {
        let all = list();
        assert_eq!(
            all.sorted(WishSortField::Low, false),
            ["Silksong", "Hades", "Pokémon Legends", "Tunic"]
        );
        assert_eq!(
            all.sorted(WishSortField::Year, true),
            ["Hades", "Pokémon Legends", "Silksong", "Tunic"]
        );
    }

    #[test]
    fn a_first_click_reads_a_discount_from_the_largest_and_a_price_from_the_lowest() {
        assert!(first_direction(WishSortField::Discount));
        assert!(!first_direction(WishSortField::Price));
        assert!(!first_direction(WishSortField::Title));
    }

    #[test]
    fn the_sort_does_not_touch_the_list_that_it_receives() {
        let all = list();
        let before = all.list.clone();
        let _ = all.sorted(WishSortField::Title, true);
        assert_eq!(all.list, before);
    }
}
