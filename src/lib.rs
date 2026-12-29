//! Offline country, currency and subdivision lookups from a pinned Choros data export.
#![doc = ""]
#![doc = include_str!("../README.md")]

#[rustfmt::skip]
mod generated;
pub mod subdivision;

pub use subdivision::Subdivision;

/// Country data from ISO 3166-1, plus Kosovo under its user-assigned code `XK`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Country {
    /// Two-letter ISO 3166-1 code.
    pub alpha2: &'static str,
    /// Three-letter ISO 3166-1 code.
    pub alpha3: &'static str,
    /// Three-digit ISO numeric code, preserving leading zeroes. Empty for Kosovo,
    /// which has none.
    pub numeric: &'static str,
    /// Short country name.
    pub name: &'static str,
    /// Official country name when present in the source data.
    pub official_name: Option<&'static str>,
    /// Flag emoji.
    pub flag: &'static str,
    /// Other names in common use, such as `Czech Republic`.
    pub aliases: &'static [&'static str],
    /// English word for the people of the country, such as `Brazilian`.
    pub demonym: Option<&'static str>,
    /// Capital city.
    pub capital: Option<&'static str>,
    /// UN M49 region code, such as `019`.
    pub region: &'static str,
    /// UN M49 region name, such as `Americas`.
    pub region_name: &'static str,
    /// UN M49 subregion code, such as `005`.
    pub subregion: &'static str,
    /// UN M49 subregion name, such as `South America`.
    pub subregion_name: &'static str,
    /// ISO 4217 codes of the currencies in use.
    pub currencies: &'static [&'static str],
    /// Language codes, such as `pt`.
    pub languages: &'static [&'static str],
    /// International calling codes without the plus sign, such as `55`.
    pub calling_codes: &'static [&'static str],
    /// Country-code top-level domain, such as `.br`.
    pub tld: Option<&'static str>,
    /// International Olympic Committee code.
    pub ioc: Option<&'static str>,
    /// FIFA code.
    pub fifa: Option<&'static str>,
    /// International vehicle registration code.
    pub vehicle_code: Option<&'static str>,
    /// Whether the country is independent, rather than a dependent territory.
    pub independent: bool,
    /// Whether the code is user-assigned instead of part of ISO 3166-1.
    pub user_assigned: bool,
}

/// Currency data from ISO 4217.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Currency {
    /// Three-letter ISO 4217 code.
    pub code: &'static str,
    /// Three-digit ISO numeric code, preserving leading zeroes.
    pub numeric: &'static str,
    /// Currency name from the source data.
    pub name: &'static str,
    /// Symbol, such as `R$`, when there is one.
    pub symbol: Option<&'static str>,
    /// Number of decimal places. Follows Unicode CLDR where available, which can
    /// differ from ISO 4217.
    pub minor_units: u8,
    /// Two-letter codes of the countries that use the currency.
    pub countries: &'static [&'static str],
}

/// The Choros release that the bundled data comes from, such as `v1.20261228.3`.
pub const DATA_VERSION: &str = generated::DATA_VERSION;

/// Returns all country records, sorted by two-letter code.
pub fn countries() -> &'static [Country] {
    generated::COUNTRIES
}

/// Returns all currency records, sorted by code.
pub fn currencies() -> &'static [Currency] {
    generated::CURRENCIES
}

/// Finds a country by its two-letter code, ignoring ASCII letter case.
pub fn by_alpha2(code: &str) -> Option<&'static Country> {
    generated::COUNTRIES
        .iter()
        .find(|country| country.alpha2.eq_ignore_ascii_case(code))
}

/// Finds a country by its three-letter code, ignoring ASCII letter case.
pub fn by_alpha3(code: &str) -> Option<&'static Country> {
    generated::COUNTRIES
        .iter()
        .find(|country| country.alpha3.eq_ignore_ascii_case(code))
}

/// Finds a country by its exact three-digit numeric code.
pub fn by_country_numeric(code: &str) -> Option<&'static Country> {
    generated::COUNTRIES
        .iter()
        .find(|country| !code.is_empty() && country.numeric == code)
}

/// Finds a currency by its three-letter code, ignoring ASCII letter case.
pub fn by_currency_code(code: &str) -> Option<&'static Currency> {
    generated::CURRENCIES
        .iter()
        .find(|currency| currency.code.eq_ignore_ascii_case(code))
}

/// Finds a currency by its exact three-digit numeric code.
pub fn by_currency_numeric(code: &str) -> Option<&'static Currency> {
    generated::CURRENCIES
        .iter()
        .find(|currency| currency.numeric == code)
}
