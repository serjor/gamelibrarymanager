//! The commands of Luna. They control the use case in `crate::luna`.

use metadata::luna::LunaRegion;
use serde::Serialize;
use storage::repositories::{LunaRepository, LunaSettings};

use crate::error::AppError;
use crate::luna::{self, LunaReport};
use crate::state::AppState;

/// What the card of Luna in Utilities shows.
#[derive(Clone, Debug, Serialize)]
pub struct LunaView {
    /// `None` when Luna is switched off.
    pub settings: Option<LunaSettings>,
    /// The countries that the user can select.
    pub countries: Vec<&'static str>,
}

pub async fn luna_settings(state: &AppState) -> Result<LunaView, AppError> {
    Ok(LunaView {
        settings: LunaRepository(&state.db).settings().await?,
        countries: LunaRegion::supported()
            .iter()
            .map(|region| region.country)
            .collect(),
    })
}

/// Switches Luna on, or changes the country, and asks for the catalogue.
pub async fn set_luna_country(state: &AppState, country: String) -> Result<LunaReport, AppError> {
    let _guard = state.try_begin().ok_or(AppError::Busy)?;
    luna::enable(&state.db, &state.luna, &country).await
}

pub async fn disable_luna(state: &AppState) -> Result<(), AppError> {
    let _guard = state.try_begin().ok_or(AppError::Busy)?;
    luna::disable(&state.db).await
}

/// Asks for the catalogue again.
///
/// It has a button of its own and it is not a step of the synchronisation. It
/// takes the guard of the long operations, as the prices do: a refresh while a
/// synchronisation writes would be a second writer for nothing.
pub async fn refresh_luna(state: &AppState) -> Result<LunaReport, AppError> {
    let _guard = state.try_begin().ok_or(AppError::Busy)?;
    luna::refresh(&state.db, &state.luna).await
}
