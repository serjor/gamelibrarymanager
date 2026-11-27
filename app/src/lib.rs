pub mod commands;
pub mod error;
pub mod login;
mod family;
mod identity;
mod luna;
mod prices;
pub mod state;
mod sync;

/// The surface that the integration tests use. The application does not use it:
/// it exists so that you can test the complete use case with no window.
pub mod testing {
    pub use crate::commands::manual_wish::{
        WishTarget, add_manual_wish_for, remove_manual_wish_for, update_manual_wish_for,
    };
    pub use crate::commands::skins::{
        MAX_SKIN_BYTES, MAX_SKIN_FILES, UserSkinFile, UserSkins, read_skins_dir,
    };
    pub use crate::commands::{
        LibrarySummary, StateUpdate, disconnect_account_for, export::ExportFormat,
        export::export_library_for, save_states, summary,
    };
    pub use crate::error::AppError;
    pub use crate::family::{
        FamilyOutcome, FamilyTokenSource, FixedToken, disable as disable_family,
        enable as enable_family, sync_family,
    };
    pub use crate::identity::{IdentityReport, refresh_time_to_beat, resolve, resolve_local};
    pub use crate::luna::{
        LunaReport, disable as disable_luna, enable as enable_luna, refresh as refresh_luna,
    };
    pub use crate::prices::{PriceReport, refresh as refresh_prices};
    pub use crate::state::{
        AppState, OperationGuard, credential_key, http_client, http_client_with,
    };
    pub use crate::sync::{Silent, SyncReport, sync_account, sync_all, sync_stores};
}

/// Starts the application. The interface only controls the use cases: the
/// logic lives in the domain and adapter crates, never here.
pub fn run() {
    todo!("ui")
}
