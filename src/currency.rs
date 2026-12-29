//! Currencies from ISO 4217.
//!
//! Lookups ignore surrounding space and letter case. Name lookups also ignore Latin
//! diacritics.

use crate::fold::{cmp_ascii_upper, fold};
use crate::generated::{CURRENCIES, CURRENCY_BY_NAME, CURRENCY_BY_NUMERIC};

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
    if code.is_empty() || !code.is_ascii() {
        return None;
    }
    let index = CURRENCIES
        .binary_search_by(|currency| cmp_ascii_upper(currency.code, code))
        .ok()?;
    CURRENCIES.get(index)
}

/// Finds a currency by its three-digit numeric code, including leading zeroes.
pub fn by_numeric(code: &str) -> Option<&'static Currency> {
    let code = code.trim();
    if code.is_empty() {
        return None;
    }
    let pos = CURRENCY_BY_NUMERIC
        .binary_search_by(|(key, _)| (*key).cmp(code))
        .ok()?;
    CURRENCIES.get(CURRENCY_BY_NUMERIC[pos].1)
}

/// Finds a currency by its name, ignoring case and Latin diacritics.
///
/// When currencies share a name, the one that a country uses is found: `Bolívar
/// Soberano` is `VES`, not `VED`.
pub fn by_name(name: &str) -> Option<&'static Currency> {
    let key = fold(name);
    if key.is_empty() {
        return None;
    }
    let pos = CURRENCY_BY_NAME
        .binary_search_by(|(entry, _)| (*entry).cmp(key.as_str()))
        .ok()?;
    CURRENCIES.get(CURRENCY_BY_NAME[pos].1)
}
