//! ISO 3166-2 country subdivisions, such as states and provinces.
//!
//! Lookups ignore surrounding space and letter case.

use crate::fold::{cmp_ascii_upper, fold};
use crate::generated::SUBDIVISIONS;

/// An administrative subdivision from ISO 3166-2.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Subdivision {
    /// ISO 3166-2 code, such as `BR-SC`.
    pub code: &'static str,
    /// Two-letter code of the country.
    pub country: &'static str,
    /// Name from the source data.
    pub name: &'static str,
    /// Category, such as `State` or `Province`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "str::is_empty"))]
    pub category: &'static str,
    /// Code of the subdivision that contains this one.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub parent: Option<&'static str>,
}

/// Returns all subdivisions, sorted by code.
pub fn all() -> &'static [Subdivision] {
    SUBDIVISIONS
}

/// Finds a subdivision by its ISO 3166-2 code.
pub fn by_code(code: &str) -> Option<&'static Subdivision> {
    let code = code.trim();
    if code.is_empty() || !code.is_ascii() {
        return None;
    }
    let index = SUBDIVISIONS
        .binary_search_by(|subdivision| cmp_ascii_upper(subdivision.code, code))
        .ok()?;
    SUBDIVISIONS.get(index)
}

/// Returns the subdivisions of a country, sorted by code.
pub fn by_country(country: &str) -> &'static [Subdivision] {
    let country = country.trim();
    if country.is_empty() || !country.is_ascii() {
        return &[];
    }
    let start = SUBDIVISIONS.partition_point(|s| cmp_ascii_upper(s.country, country).is_lt());
    let rest = &SUBDIVISIONS[start..];
    &rest[..rest.partition_point(|s| cmp_ascii_upper(s.country, country).is_eq())]
}

/// Finds a subdivision of a country by name, ignoring case and Latin diacritics.
///
/// Full names are tried first. After that, a name in brackets also matches, such as
/// `Cataluña` in `Catalunya [Cataluña]`, and so does the part before a bracket or a
/// comma, such as `Madrid` in `Madrid, Comunidad de`.
pub fn by_name(country: &str, name: &str) -> Option<&'static Subdivision> {
    let key = fold(name);
    if key.is_empty() {
        return None;
    }
    let subdivisions = by_country(country);
    subdivisions
        .iter()
        .find(|subdivision| fold(subdivision.name) == key)
        .or_else(|| {
            subdivisions
                .iter()
                .find(|subdivision| partial_names(subdivision.name).any(|name| fold(name) == key))
        })
}

/// Returns the subdivisions of a country that are not part of another one.
pub fn top_level(country: &str) -> impl Iterator<Item = &'static Subdivision> + use<> {
    by_country(country)
        .iter()
        .filter(|subdivision| subdivision.parent.is_none())
}

/// Returns the direct children of a subdivision, given its ISO 3166-2 code.
pub fn children(parent: &str) -> impl Iterator<Item = &'static Subdivision> + use<> {
    let (slice, code) = match by_code(parent) {
        Some(record) => (by_country(record.country), record.code),
        None => (&[][..], ""),
    };
    slice
        .iter()
        .filter(move |subdivision| subdivision.parent == Some(code))
}

/// Returns the subdivisions of a country in a category, such as `State`.
pub fn by_category(
    country: &str,
    category: &str,
) -> impl Iterator<Item = &'static Subdivision> + use<> {
    let category = category.trim().to_lowercase();
    by_country(country)
        .iter()
        .filter(move |subdivision| subdivision.category.to_lowercase() == category)
}

/// Returns the shorter names inside a name with brackets or a comma.
fn partial_names(name: &str) -> impl Iterator<Item = &str> {
    let (before, alternate) = match name.split_once('[') {
        Some((before, rest)) => (Some(before), rest.split_once(']').map(|(name, _)| name)),
        None => (None, None),
    };
    let before_comma = name.split_once(',').map(|(before, _)| before);
    [before, alternate, before_comma].into_iter().flatten()
}
