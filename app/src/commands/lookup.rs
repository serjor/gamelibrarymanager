//! The price of a game that is not wished, asked and not kept.
//!
//! "Do I have it?" asks ITAD what a game costs when the answer is not "you own
//! it" and not "in your wishlist". The answer goes to the card and nowhere
//! else: no `price_snapshot`, no `price_low`, no `game.itad_id`. A game that is
//! not wished is not a target of the price pass, thus the next pass would
//! delete a row written for it, and a cache that holds rows for games that
//! nobody wished is not the cache of
//! `docs/storage/prices-are-a-cache-that-is-replaced.md`.
//!
//! The body, [`price_for_title_with`], takes no handle to the library: that
//! is the proof that it writes nothing. It takes no guard of the long
//! operations either, as `refresh_time_to_beat`: a question during a
//! synchronisation must still get its price.

use domain::GamePrices;
use metadata::ItadClient;
use metadata::itad::{ItadCredentials, ItadGame};

use super::itad_credentials;
use crate::error::AppError;
use crate::state::AppState;

/// What ITAD says about one game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriceLookup {
    /// The game that ITAD resolved: its name goes on the card, so that the
    /// user sees which game the price is of.
    pub game: ItadGame,
    /// `None` when nobody sells the game at this moment.
    pub prices: Option<GamePrices>,
}

/// The price of `title`, or of the Steam appid when the answer has one.
///
/// Two requests: the lookup and the prices. `Ok(None)` when ITAD does not know
/// the game, after one request.
pub async fn price_for_title_with(
    itad: &ItadClient,
    credentials: &ItadCredentials,
    title: &str,
    steam_app_id: Option<&str>,
) -> Result<Option<PriceLookup>, AppError> {
    let game = match steam_app_id {
        Some(app_id) => itad.lookup_by_steam_app_id(credentials, app_id).await?,
        None => itad.lookup_by_title(credentials, title).await?,
    };
    let Some(game) = game else {
        return Ok(None);
    };
    let prices = itad
        .prices(credentials, std::slice::from_ref(&game.id))
        .await?
        .into_iter()
        .find(|prices| prices.provider_id == game.id);
    Ok(Some(PriceLookup { game, prices }))
}

/// The use case that the window calls: the key from the store of secrets,
/// then [`price_for_title_with`]. With no key it is
/// [`AppError::MissingItadCredentials`], and the card says what it did not
/// ask.
pub async fn price_for_title(
    state: &AppState,
    title: String,
    steam_app_id: Option<String>,
) -> Result<Option<PriceLookup>, AppError> {
    let credentials = itad_credentials(state).await?;
    price_for_title_with(&state.itad, &credentials, &title, steam_app_id.as_deref()).await
}
