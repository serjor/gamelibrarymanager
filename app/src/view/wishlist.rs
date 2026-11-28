//! The groups of "On sale", pure and out of the interface, as the filter of the
//! library is.
//!
//! They are not the filters of the library: this screen makes its own division
//! (see `docs/ui/one-state-for-the-two-view-modes.md`), and the question is
//! different. Here you do not ask about a status or about hours, you ask what
//! to do with each wish: nothing, because you own it; nothing, because you can
//! play it without buying it; buy it now; or wait.

use std::cmp::Ordering;

use domain::PlatformFamily;
use storage::repositories::{LibraryRow, PriceRow};

use super::prices::{PriceVerdict, Wish, price_verdict, wishes};
use super::text::{compare_titles, contains_folded, fold};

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
