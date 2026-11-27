//! Domain core: entities and rules. No network, no database, no interface.
//!
//! If a dependency on IO appears here one day, the architecture has broken. The
//! `architecture` step of CI runs `cargo tree -p domain` and fails if it finds
//! reqwest, sqlx or gpui in the tree.

pub mod family;
pub mod library;
pub mod luna;
pub mod matching;
pub mod model;
pub mod ports;
pub mod prices;

pub use family::{FamilyApp, FamilyGroup, FamilyIndex, FamilyMark, FamilyOwner};
pub use library::{
    Game, GameLink, LinkMethod, ManualWish, StoreAccount, StoreEntry, TimeToBeat, UserState,
};
pub use luna::{LunaCatalog, LunaIndex, LunaMark, LunaOffer};
pub use matching::{Candidate, MatchDecision, ScoredCandidate};
pub use model::{
    ConnectorState, EntryKind, GameId, ManualWishId, PlatformFamily, PlayStatus, StoreAccountId,
    StoreEntryId, StoreId,
};
pub use ports::{AuthContext, ClientCredentials, ConnectorError, StoreConnector, StoreSession};
pub use prices::{Deal, GamePrices, Money};
