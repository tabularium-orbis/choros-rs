//! Offline country, currency, subdivision, holiday and timezone lookups from a pinned Choros data export.
#![doc = ""]
#![doc = include_str!("../README.md")]

pub mod country;
pub mod currency;
mod fold;
#[rustfmt::skip]
mod generated;
#[rustfmt::skip]
mod generated_groups;
#[rustfmt::skip]
mod generated_holidays;
#[rustfmt::skip]
mod generated_locales;
#[rustfmt::skip]
mod generated_timezones;
#[rustfmt::skip]
mod generated_names;
#[rustfmt::skip]
mod generated_search;
pub mod group;
pub mod holidays;
pub mod locale;
pub mod names;
pub mod search;
pub mod subdivision;
pub mod timezone;

pub use country::{Coordinates, Country};
pub use currency::Currency;
pub use group::{Category as GroupCategory, Group};
pub use holidays::{Calendar, Date, Holiday, HolidayStatus, HolidayType, NoCoverage, Weekday};
pub use locale::{
    CountryLanguage, Direction, InvalidTag, Language, LanguageScope, LanguageStatus, LanguageType,
    Script, Tag, WeightedTag,
};
pub use subdivision::Subdivision;
pub use timezone::Zone;

/// The Choros release that the bundled data comes from, such as `v1.20261229.1`.
pub const DATA_VERSION: &str = generated::DATA_VERSION;
