//! Currencies from ISO 4217.
//!
//! Lookups ignore surrounding space and ASCII letter case.

use crate::generated::CURRENCIES;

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

/// Returns all currencies, sorted by code.
pub fn all() -> &'static [Currency] {
    CURRENCIES
}

/// Finds a currency by its three-letter code.
pub fn by_code(code: &str) -> Option<&'static Currency> {
    let code = code.trim();
    CURRENCIES
        .iter()
        .find(|currency| currency.code.eq_ignore_ascii_case(code))
}

/// Finds a currency by its three-digit numeric code, including leading zeroes.
pub fn by_numeric(code: &str) -> Option<&'static Currency> {
    let code = code.trim();
    CURRENCIES.iter().find(|currency| currency.numeric == code)
}
