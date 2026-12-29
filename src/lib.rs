//! Offline country and currency lookups from a pinned Choros data export.
#![doc = ""]
#![doc = include_str!("../README.md")]

mod generated;

/// Country data from ISO 3166-1, plus Kosovo under its user-assigned code `XK`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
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
}

/// Currency data from ISO 4217.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Currency {
    /// Three-letter ISO 4217 code.
    pub code: &'static str,
    /// Three-digit ISO numeric code, preserving leading zeroes.
    pub numeric: &'static str,
    /// Currency name from the source data.
    pub name: &'static str,
}

/// The Choros release that the bundled data comes from, such as `v1.20261228.2`.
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
