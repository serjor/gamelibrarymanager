//! The rules of the wishlist, pure and out of the interface, as the filter and
//! the sort of the library are.
//!
//! What turns a wishlist into a decision to buy is the order: the largest
//! discount first. A wishlist sorted by title is a list of good intentions.

use std::cmp::Ordering;
use std::collections::HashMap;

use domain::{GameId, PlatformFamily};
use storage::repositories::{LibraryRow, PriceRow};

use super::format::grouped;
use super::text::compare_titles;

/// A wished-for game with its price beside it. The two fields are positions:
/// `game` in the rows and `price` in the prices that [`wishes`] received.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wish {
    pub game: usize,
    /// Absent while nobody has asked for the prices, or if nobody sells it.
    pub price: Option<usize>,
}

impl Wish {
    /// The record of this wish. `rows` must be the rows that [`wishes`]
    /// received.
    pub fn game<'a>(&self, rows: &'a [LibraryRow]) -> &'a LibraryRow {
        &rows[self.game]
    }

    /// The price of this wish. `prices` must be the prices that [`wishes`]
    /// received.
    pub fn price<'a>(&self, prices: &'a [PriceRow]) -> Option<&'a PriceRow> {
        self.price.map(|at| &prices[at])
    }
}

/// The wished-for games with their price beside them, the largest discount
/// first. The result holds positions in `rows` and in `prices`.
///
/// A game with a wish for a console only gets no price: the prices are prices
/// of PC stores.
///
/// The games with no price go last, not first and not mixed in: that is "no
/// data", as with the hours that no store publishes, and they are two
/// different questions. Between equal games the title decides, so that the
/// order stays.
pub fn wishes(rows: &[LibraryRow], prices: &[PriceRow]) -> Vec<Wish> {
    let by_game: HashMap<GameId, usize> = prices
        .iter()
        .enumerate()
        .map(|(at, price)| (price.game_id, at))
        .collect();

    let mut list: Vec<Wish> = rows
        .iter()
        .enumerate()
        .filter(|(_, row)| !row.wishlist_stores.is_empty() || !row.manual_wishes.is_empty())
        .map(|(at, game)| Wish {
            game: at,
            price: if has_pc_price(game) {
                by_game.get(&game.game_id).copied()
            } else {
                None
            },
        })
        .collect();

    list.sort_by(|a, b| by_discount(rows, prices, a, b));
    list
}

/// Whether a price of a PC store says something about this wish.
fn has_pc_price(game: &LibraryRow) -> bool {
    !game.wishlist_stores.is_empty()
        || game
            .manual_wishes
            .iter()
            .any(|wish| wish.family == PlatformFamily::Pc)
}

fn by_discount(rows: &[LibraryRow], prices: &[PriceRow], a: &Wish, b: &Wish) -> Ordering {
    let by_title = || compare_titles(&a.game(rows).sort_title, &b.game(rows).sort_title);
    match (a.price(prices), b.price(prices)) {
        (None, None) => by_title(),
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(a), Some(b)) => b.cut.cmp(&a.cut).then_with(by_title),
    }
}

/// Whether the price now is equal to or better than the all-time low.
///
/// It is the only question that a person who looks at this screen really
/// asks: a −60 % tells you nothing if the game was at −75 % two months ago.
/// The comparison uses `<=` because the ITAD low includes the offer in
/// progress: without that, the best discount in the history of a game would
/// never be marked.
pub fn at_all_time_low(price: &PriceRow) -> bool {
    price.low_all_time.is_some_and(|low| price.amount <= low)
}

/// Cents to text, in the currency that the price itself gives: `€15.99`.
///
/// The form is the form of English, as with the tie break by title of the
/// library: it is the language of the application, and to let the system
/// decide would make the same quantity appear in two forms on two machines.
///
/// The arithmetic is with integers from start to end: see
/// `docs/domain/money-in-cents.md`. A currency that has no cents is written in
/// whole units, to the nearest one. A currency with no known symbol is written
/// with its code and a space that does not break the line.
pub fn money(cents: i64, currency: &str) -> String {
    let code = currency.to_ascii_uppercase();
    let sign = if cents < 0 { "-" } else { "" };
    let cents = cents.unsigned_abs();

    let amount = if has_no_cents(&code) {
        group_unsigned((cents + 50) / 100)
    } else {
        format!("{}.{:02}", group_unsigned(cents / 100), cents % 100)
    };

    match symbol(&code) {
        Some(symbol) => format!("{sign}{symbol}{amount}"),
        None => format!("{sign}{code}\u{a0}{amount}"),
    }
}

fn group_unsigned(units: u64) -> String {
    i64::try_from(units).map_or_else(|_| units.to_string(), grouped)
}

/// The symbol that British English gives to a currency. The dollar has the
/// country before it, because more than one country has a dollar.
fn symbol(code: &str) -> Option<&'static str> {
    Some(match code {
        "EUR" => "€",
        "GBP" => "£",
        "USD" => "US$",
        "AUD" => "A$",
        "CAD" => "CA$",
        "NZD" => "NZ$",
        "HKD" => "HK$",
        "MXN" => "MX$",
        "TWD" => "NT$",
        "BRL" => "R$",
        "JPY" => "JP¥",
        "CNY" => "CN¥",
        "INR" => "₹",
        "KRW" => "₩",
        "ILS" => "₪",
        "VND" => "₫",
        "PHP" => "₱",
        _ => return None,
    })
}

/// The currencies that have no smaller unit.
fn has_no_cents(code: &str) -> bool {
    matches!(
        code,
        "JPY" | "KRW" | "VND" | "CLP" | "ISK" | "PYG" | "UGX" | "RWF" | "XAF" | "XOF" | "XPF"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::fixtures::{manual_wish, price, row, wished};

    fn wish_titles<'a>(rows: &'a [LibraryRow], list: &[Wish]) -> Vec<&'a str> {
        list.iter()
            .map(|wish| wish.game(rows).title.as_str())
            .collect()
    }

    fn with_cut(game: &LibraryRow, cut: i64) -> PriceRow {
        PriceRow { cut, ..price(game) }
    }

    #[test]
    fn only_the_wished_for_games_come_in_with_or_without_an_owned_copy() {
        let owned = row("Hades");
        let only_wished = wished("Silksong");
        // To want in Steam what you already have in GOG is a real condition,
        // and the user will know why: the list does not hide it from them.
        let both = LibraryRow {
            owned_stores: vec!["gog".to_owned()],
            ..wished("Doom")
        };
        let rows = [owned, only_wished, both];

        let list = wishes(&rows, &[]);

        assert_eq!(wish_titles(&rows, &list), ["Doom", "Silksong"]);
    }

    #[test]
    fn shows_manual_wishes_for_several_devices_as_one_game() {
        let mut game = wished("Metroid Prime 4");
        game.wishlist_stores.clear();
        game.manual_wishes = vec![
            manual_wish(&game, PlatformFamily::Nintendo, "Switch 2"),
            manual_wish(&game, PlatformFamily::Pc, "PC"),
        ];
        let rows = [game];

        let list = wishes(&rows, &[]);

        assert_eq!(list.len(), 1);
        assert_eq!(list[0].game(&rows).manual_wishes.len(), 2);
    }

    #[test]
    fn uses_itad_prices_for_pc_wishes_and_hides_them_for_console_only_wishes() {
        let by_hand = |title: &str, family: PlatformFamily, model: &str| {
            let mut game = wished(title);
            game.wishlist_stores.clear();
            game.manual_wishes = vec![manual_wish(&game, family, model)];
            game
        };
        let rows = [
            by_hand("Hades II", PlatformFamily::Pc, "Windows PC"),
            by_hand("The Last of Us Part II", PlatformFamily::Playstation, "PS5"),
        ];
        let prices = [price(&rows[0]), price(&rows[1])];

        let list = wishes(&rows, &prices);
        let price_of = |title: &str| {
            list.iter()
                .find(|wish| wish.game(&rows).title == title)
                .expect("the game is on the list")
                .price(&prices)
        };

        assert_eq!(
            price_of("Hades II").map(|price| price.shop.as_str()),
            Some("GOG")
        );
        assert_eq!(price_of("The Last of Us Part II"), None);
    }

    #[test]
    fn sorts_by_discount_and_puts_last_the_games_with_no_price() {
        let rows = [wished("Small"), wished("Large"), wished("No price")];
        let prices = [with_cut(&rows[0], 20), with_cut(&rows[1], 75)];

        let list = wishes(&rows, &prices);

        assert_eq!(wish_titles(&rows, &list), ["Large", "Small", "No price"]);
        assert_eq!(list[2].price, None);
    }

    #[test]
    fn with_the_same_discount_the_title_decides_so_that_the_order_stays() {
        let rows = [wished("Bastion"), wished("Ape Out")];
        let prices = [with_cut(&rows[0], 50), with_cut(&rows[1], 50)];

        let list = wishes(&rows, &prices);

        assert_eq!(wish_titles(&rows, &list), ["Ape Out", "Bastion"]);
    }

    #[test]
    fn tells_an_all_time_low_from_any_other_discount() {
        let game = wished("x");
        let at = |amount: i64, low_all_time: Option<i64>| PriceRow {
            amount,
            low_all_time,
            ..price(&game)
        };
        // A −60 % tells you nothing if the game was less expensive two months
        // ago.
        assert!(!at_all_time_low(&at(1599, Some(899))));
        assert!(at_all_time_low(&at(899, Some(899))));
        // And a game that has never been on offer has no low to be equal to.
        assert!(!at_all_time_low(&at(3999, None)));
    }

    #[test]
    fn writes_the_money_in_its_own_currency_and_not_in_the_currency_of_the_system() {
        assert!(money(1599, "EUR").contains("15.99"));
        assert!(money(0, "EUR").contains("0.00"));
        assert!(money(1599, "USD").contains("15.99"));
        assert_ne!(money(1599, "USD"), money(1599, "EUR"));
    }

    /// The exact text, which the test in TypeScript left to the browser.
    #[test]
    fn writes_the_money_as_english_does() {
        assert_eq!(money(1599, "EUR"), "€15.99");
        assert_eq!(money(1599, "GBP"), "£15.99");
        assert_eq!(money(1599, "USD"), "US$15.99");
        assert_eq!(money(5, "EUR"), "€0.05");
        assert_eq!(money(123_456_789, "EUR"), "€1,234,567.89");
        assert_eq!(money(-1599, "EUR"), "-€15.99");
        assert_eq!(money(1599, "eur"), "€15.99");
    }

    #[test]
    fn a_currency_with_no_symbol_shows_its_code() {
        assert_eq!(money(1599, "PLN"), "PLN\u{a0}15.99");
    }

    #[test]
    fn a_currency_with_no_cents_is_written_in_whole_units() {
        assert_eq!(money(150_000, "JPY"), "JP¥1,500");
        assert_eq!(money(150_050, "JPY"), "JP¥1,501");
    }
}
