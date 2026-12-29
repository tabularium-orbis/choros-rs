//! Offline country, currency and subdivision lookups from a pinned Choros data export.
#![doc = ""]
#![doc = include_str!("../README.md")]

pub mod country;
pub mod currency;
mod fold;
#[rustfmt::skip]
mod generated;
pub mod subdivision;

pub use country::{Coordinates, Country};
pub use currency::Currency;
pub use subdivision::Subdivision;

/// The Choros release that the bundled data comes from, such as `v1.20261228.3`.
pub const DATA_VERSION: &str = generated::DATA_VERSION;
