//! Offline country, currency, subdivision, holiday, timezone, locale, geographic,
//! historic, regional preferences, travel, phone, address, and name lookups from a pinned Choros data export.
#![doc = ""]
#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

pub mod address;
pub mod country;
pub mod currency;
mod fold;
pub mod geo;
#[rustfmt::skip]
mod generated;
#[rustfmt::skip]
mod generated_address;
#[rustfmt::skip]
mod generated_geo;
#[rustfmt::skip]
mod generated_groups;
#[rustfmt::skip]
mod generated_historic;
#[rustfmt::skip]
mod generated_holidays;
#[rustfmt::skip]
mod generated_locales;
#[rustfmt::skip]
mod generated_names;
#[rustfmt::skip]
mod generated_phone;
#[rustfmt::skip]
mod generated_preferences;
#[rustfmt::skip]
mod generated_search;
#[rustfmt::skip]
mod generated_timezones;
#[rustfmt::skip]
mod generated_travel;
pub mod group;
pub mod historic;
pub mod holidays;
pub mod locale;
pub mod names;
mod pattern;
pub mod phone;
pub mod preferences;
pub mod search;
pub mod subdivision;
pub mod timezone;
pub mod travel;

pub use address::{
    Field as AddressField, Format as AddressFormat, Input as AddressInput, Issue as AddressIssue,
    IssueCode as AddressIssueCode, SubdivisionFormat as AddressSubdivisionFormat,
};
pub use country::{Coordinates, Country};
pub use currency::Currency;
pub use group::{Category as GroupCategory, Group};
pub use historic::Country as HistoricCountry;
pub use holidays::{
    Calendar, Date, Holiday, HolidayStatus, HolidayType, MakeupWorkday, NoCoverage, ParseDateError,
    Source as HolidaySource, Weekday,
};
pub use locale::{
    CountryLanguage, Direction, InvalidTag, Language, LanguageScope, LanguageStatus, LanguageType,
    Script, Tag, WeightedTag,
};
pub use names::Entry as NameEntry;
pub use phone::{
    InvalidNumber, Metadata as PhoneMetadata, Number as PhoneNumber, Type as PhoneType,
};
pub use preferences::{
    CalendarSystem, DateOrder, HourCycle, MeasurementSystem, NumberingSystem, PaperSize,
    Preferences, TemperatureUnit,
};
pub use subdivision::Subdivision;
pub use timezone::Zone;
pub use travel::{
    DrivingSide, ElectricalSupply, Info as TravelInfo, PlugInfo, PlugStatus, PlugType, PlugUsage,
    PlugVariant, SocketInfo,
};

/// The Choros release that the bundled data comes from, such as `v1.20261230.1`.
pub const DATA_VERSION: &str = generated::DATA_VERSION;
