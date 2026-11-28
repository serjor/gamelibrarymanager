//! The screens. Each of them owns what is its own — a filter, a selection, an
//! open form — and reads everything else from `crate::ui::data::Data`.

pub mod ask;
pub mod game_detail;
pub mod library;
pub mod review;
pub mod setup;
pub mod today;
pub mod wishlist;
