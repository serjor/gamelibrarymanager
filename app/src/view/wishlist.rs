//! The filter and the sort of the wishlist, pure and out of the interface, as
//! the ones of the library are.
//!
//! They are not the filters of the library: this screen makes its own division
//! (see `docs/ui/one-state-for-the-two-view-modes.md`), and the questions are
//! different. Here you do not ask about a status or about hours, you ask what
//! is inexpensive now, where you want it, and whether Luna already gives it to
//! you.

use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::BTreeSet;

use domain::PlatformFamily;
use storage::repositories::{LibraryRow, PriceRow};

use super::prices::{PriceVerdict, Wish, at_all_time_low, price_verdict, wishes};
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

/// The groups of "On sale", in the order in which the screen shows them.
///
/// The order is the decision: first what not to buy, then what is free to
/// play, then the two kinds of discount, then the rest. A wish is in one group
/// only, the first one whose rule is true.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SaleGroup {
    /// The user owns the game, and wishes it in a store or by hand for PC.
    AlreadyYours,
    /// The Steam family can lend it, or Luna gives it with Prime.
    WithoutBuying,
    /// At its all-time low, with a price of today.
    LowestNow,
    /// A discount that is not its best, or a low that is not of today.
    Discounted,
    /// No discount.
    FullPrice,
    /// Nobody asked the price, nobody sells it, or a wish for a console only.
    NoPrice,
}

/// The group of one wish. `price` is its kept price; `now` is in seconds from
/// the epoch.
///
/// A wish by hand for a console of a game that the user owns on PC is a real
/// wish (plan 0007), thus it is not "you already have these". A low that is not
/// of today is not "at its lowest price now": the group and the card of the
/// answer must not say two different things about one price.
pub fn sale_group(game: &LibraryRow, price: Option<&PriceRow>, now: i64) -> SaleGroup {
    let pc_wish = !game.wishlist_stores.is_empty()
        || game
            .manual_wishes
            .iter()
            .any(|wish| wish.family == PlatformFamily::Pc);
    if !game.owned_stores.is_empty() && pc_wish {
        return SaleGroup::AlreadyYours;
    }
    if game.steam_family.is_some() || game.luna.is_some() {
        return SaleGroup::WithoutBuying;
    }
    let Some(price) = price else {
        return SaleGroup::NoPrice;
    };
    if price_verdict(price.amount, price.low_all_time, price.captured_at, now)
        == PriceVerdict::Lowest
    {
        SaleGroup::LowestNow
    } else if price.cut > 0 {
        SaleGroup::Discounted
    } else {
        SaleGroup::FullPrice
    }
}

/// One group of "On sale" and its wishes, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub group: SaleGroup,
    pub wishes: Vec<Wish>,
}

/// The wishes whose title contains `search`, in their groups.
///
/// Only the groups that have wishes, in the order of [`SaleGroup`]. Inside a
/// group the order of [`wishes`] stays: the largest discount first, then the
/// title. "Full price" goes by the distance to its all-time low instead, the
/// smallest first: see [`distance_to_low`].
pub fn sale_groups(rows: &[LibraryRow], prices: &[PriceRow], search: &str, now: i64) -> Vec<Group> {
    let needle = fold(search.trim());
    let mut groups: Vec<Group> = Vec::new();
    for wish in wishes(rows, prices) {
        let game = wish.game(rows);
        if !contains_folded(&game.title, &needle) {
            continue;
        }
        let group = sale_group(game, wish.price(prices), now);
        match groups.iter_mut().find(|g| g.group == group) {
            Some(found) => found.wishes.push(wish),
            None => groups.push(Group {
                group,
                wishes: vec![wish],
            }),
        }
    }
    groups.sort_by_key(|g| g.group);
    if let Some(full) = groups.iter_mut().find(|g| g.group == SaleGroup::FullPrice) {
        full.wishes.sort_by(|a, b| {
            let (game_a, game_b) = (a.game(rows), b.game(rows));
            let key = |wish: &Wish| wish.price(prices).and_then(distance_to_low);
            match (key(a), key(b)) {
                (Some(x), Some(y)) => x.cmp(&y),
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (None, None) => Ordering::Equal,
            }
            .then_with(|| compare_titles(&game_a.sort_title, &game_b.sort_title))
        });
    }
    groups
}

/// How far a price is from its all-time low, in thousandths of the price:
/// `(amount − low) × 1000 / amount`. A ratio and not cents, because the prices
/// have different sizes; integers only, as `docs/domain/money-in-cents.md`
/// asks. `None` with no low.
pub fn distance_to_low(price: &PriceRow) -> Option<i64> {
    let low = price.low_all_time?;
    if price.amount <= 0 {
        return Some(0);
    }
    Some((price.amount - low).max(0) * 1000 / price.amount)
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

    /// The time of the tests, and a price read one hour before it.
    const NOW: i64 = 1_800_000_000;

    fn at(game: &LibraryRow, amount: i64, cut: i64, low: Option<i64>) -> PriceRow {
        PriceRow {
            amount,
            regular: 3999,
            cut,
            low_all_time: low,
            captured_at: NOW - 60 * 60,
            ..price(game)
        }
    }

    fn grouped(
        rows: &[LibraryRow],
        prices: &[PriceRow],
        search: &str,
    ) -> Vec<(SaleGroup, Vec<String>)> {
        sale_groups(rows, prices, search, NOW)
            .into_iter()
            .map(|g| {
                let titles = g
                    .wishes
                    .iter()
                    .map(|wish| wish.game(rows).title.clone())
                    .collect();
                (g.group, titles)
            })
            .collect()
    }

    #[test]
    fn a_wish_that_you_own_in_another_store_comes_first() {
        let saltmarsh = LibraryRow {
            owned_stores: vec!["gog".to_owned()],
            wishlist_stores: vec!["epic".to_owned()],
            ..wished("Saltmarsh")
        };
        let kestrel = wished("Kestrel Point");
        let prices = [
            at(&kestrel, 749, 70, Some(749)),
            at(&saltmarsh, 749, 70, Some(749)),
        ];
        let rows = [kestrel, saltmarsh];

        let groups = grouped(&rows, &prices, "");

        assert_eq!(
            groups,
            [
                (SaleGroup::AlreadyYours, vec!["Saltmarsh".to_owned()]),
                (SaleGroup::LowestNow, vec!["Kestrel Point".to_owned()]),
            ]
        );
    }

    #[test]
    fn a_console_wish_of_an_owned_game_is_not_already_yours() {
        let mut hades = LibraryRow {
            owned_stores: vec!["steam".to_owned()],
            ..wished("Hades")
        };
        hades.wishlist_stores.clear();
        hades.manual_wishes = vec![manual_wish(&hades, PlatformFamily::Playstation, "PS5")];
        let mut on_pc = hades.clone();
        on_pc.manual_wishes = vec![manual_wish(&on_pc, PlatformFamily::Pc, "PC")];

        assert_eq!(sale_group(&hades, None, NOW), SaleGroup::NoPrice);
        assert_eq!(sale_group(&on_pc, None, NOW), SaleGroup::AlreadyYours);
    }

    #[test]
    fn family_and_luna_go_to_without_buying() {
        let orchard = LibraryRow {
            steam_family: Some(domain::FamilyMark {
                app_id: "10".to_owned(),
                title: "Orchard Signal".to_owned(),
                owners: vec!["Ana".to_owned()],
                url: "https://store.steampowered.com/app/10".to_owned(),
            }),
            ..wished("Orchard Signal")
        };
        let lanterns = LibraryRow {
            luna: Some(LunaMark {
                title: "Lanterns of Oru".to_owned(),
                url: "https://luna.amazon.es/game/x".to_owned(),
            }),
            ..wished("Lanterns of Oru")
        };
        // A price at its low does not take them out of the group: what you
        // can play without buying goes before what you can buy.
        let prices = [at(&orchard, 999, 75, Some(999))];

        assert_eq!(
            sale_group(&orchard, Some(&prices[0]), NOW),
            SaleGroup::WithoutBuying
        );
        assert_eq!(sale_group(&lanterns, None, NOW), SaleGroup::WithoutBuying);
    }

    #[test]
    fn an_old_low_is_not_lowest_now() {
        let game = wished("Tidewater");
        let today = at(&game, 1199, 40, Some(1199));
        let old = PriceRow {
            captured_at: NOW - 3 * 24 * 60 * 60,
            ..today.clone()
        };
        let old_full = PriceRow {
            cut: 0,
            ..old.clone()
        };

        assert_eq!(sale_group(&game, Some(&today), NOW), SaleGroup::LowestNow);
        assert_eq!(sale_group(&game, Some(&old), NOW), SaleGroup::Discounted);
        assert_eq!(
            sale_group(&game, Some(&old_full), NOW),
            SaleGroup::FullPrice
        );
    }

    #[test]
    fn full_price_goes_by_the_distance_to_its_low() {
        let near = wished("Near");
        let far = wished("Far");
        let unknown = wished("Unknown");
        let also_near = wished("Also near");
        let prices = [
            // (2000 − 1800) × 1000 / 2000 = 100
            at(&near, 2000, 0, Some(1800)),
            // (4000 − 1000) × 1000 / 4000 = 750
            at(&far, 4000, 0, Some(1000)),
            at(&unknown, 1000, 0, None),
            // (1000 − 900) × 1000 / 1000 = 100, the same as "Near": the title
            at(&also_near, 1000, 0, Some(900)),
        ];
        let rows = [far, unknown, near, also_near];

        assert_eq!(distance_to_low(&prices[0]), Some(100));
        assert_eq!(
            grouped(&rows, &prices, ""),
            [(
                SaleGroup::FullPrice,
                vec![
                    "Also near".to_owned(),
                    "Near".to_owned(),
                    "Far".to_owned(),
                    "Unknown".to_owned(),
                ]
            )]
        );
    }

    #[test]
    fn an_empty_group_is_not_given() {
        let rows = [wished("Only one")];

        let groups = sale_groups(&rows, &[], "", NOW);

        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].group, SaleGroup::NoPrice);
        assert!(sale_groups(&[], &[], "", NOW).is_empty());
    }

    #[test]
    fn the_search_keeps_the_groups_and_ignores_accents() {
        let pokemon = wished("Pokémon Legends");
        let poker = wished("Poker Night");
        let other = wished("Tunic");
        let prices = [at(&poker, 1999, 50, Some(999))];
        let rows = [pokemon, poker, other];

        assert_eq!(
            grouped(&rows, &prices, "POKE"),
            [
                (SaleGroup::Discounted, vec!["Poker Night".to_owned()]),
                (SaleGroup::NoPrice, vec!["Pokémon Legends".to_owned()]),
            ]
        );
        assert_eq!(
            grouped(&rows, &prices, "pokemon"),
            [(SaleGroup::NoPrice, vec!["Pokémon Legends".to_owned()])]
        );
    }
}
