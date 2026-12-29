//! Offline country, currency, subdivision and holiday lookups from a pinned Choros data export.
#![doc = ""]
#![doc = include_str!("../README.md")]

pub mod country;
pub mod currency;
mod fold;
#[rustfmt::skip]
mod generated;
#[rustfmt::skip]
mod generated_holidays;
pub mod holidays;
pub mod subdivision;

pub use country::{Coordinates, Country};
pub use currency::Currency;
pub use holidays::{Calendar, Date, Holiday, HolidayStatus, HolidayType, NoCoverage, Weekday};
pub use subdivision::Subdivision;

/// The Choros release that the bundled data comes from, such as `v1.20261228.3`.
pub const DATA_VERSION: &str = generated::DATA_VERSION;
