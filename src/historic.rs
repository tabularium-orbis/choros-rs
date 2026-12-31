//! ISO 3166-3 formerly used country codes (such as `"SUHH"` and `"YUCS"`), with
//! withdrawal dates and successor ISO 3166-1 alpha-2 codes.

use crate::fold::cmp_ascii_upper;
use crate::generated_historic::{BY_FORMER_ALPHA2, BY_SUCCESSOR, HISTORIC_COUNTRIES};

/// An ISO 3166-3 formerly used country entry.
///
/// `alpha2`, `alpha3`, and `numeric` store the withdrawn ISO 3166-1 codes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Country {
    /// Four-letter ISO 3166-3 code, such as `"SUHH"`.
    pub code: &'static str,
    /// Withdrawn ISO 3166-1 alpha-2 code.
    pub alpha2: &'static str,
    /// Withdrawn ISO 3166-1 alpha-3 code.
    pub alpha3: &'static str,
    /// Withdrawn ISO 3166-1 numeric code, or empty when none was assigned.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "str::is_empty"))]
    pub numeric: &'static str,
    /// Former country name.
    pub name: &'static str,
    /// Withdrawal date (`YYYY` or `YYYY-MM-DD`) when recorded.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub withdrawn: Option<&'static str>,
    /// Successor ISO 3166-1 alpha-2 codes.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "<[_]>::is_empty"))]
    pub successors: &'static [&'static str],
}

/// Returns all ISO 3166-3 historic countries, sorted by code.
pub fn all() -> &'static [Country] {
    HISTORIC_COUNTRIES
}

/// Finds a historic country by its 4-letter ISO 3166-3 code, ignoring
/// surrounding space and ASCII case.
pub fn by_code(code: &str) -> Option<&'static Country> {
    let code = code.trim();
    if code.is_empty() || !code.is_ascii() {
        return None;
    }
    let idx = HISTORIC_COUNTRIES
        .binary_search_by(|entry| cmp_ascii_upper(entry.code, code))
        .ok()?;
    HISTORIC_COUNTRIES.get(idx)
}

/// Returns all historic countries that formerly held `alpha2`, sorted by code
/// (for example, `"CS"` returns both `"CSHH"` and `"CSXX"`).
pub fn by_former_alpha2(alpha2: &str) -> impl Iterator<Item = &'static Country> {
    let code = alpha2.trim();
    let indices: &'static [usize] = if code.is_empty() || !code.is_ascii() {
        &[]
    } else {
        match BY_FORMER_ALPHA2.binary_search_by(|(key, _)| cmp_ascii_upper(key, code)) {
            Ok(pos) => BY_FORMER_ALPHA2[pos].1,
            Err(_) => &[],
        }
    };
    indices.iter().map(|&idx| &HISTORIC_COUNTRIES[idx])
}

/// Returns all historic countries that transitioned into successor `alpha2`,
/// sorted by code.
pub fn by_successor(alpha2: &str) -> impl Iterator<Item = &'static Country> {
    let code = alpha2.trim();
    let indices: &'static [usize] = if code.is_empty() || !code.is_ascii() {
        &[]
    } else {
        match BY_SUCCESSOR.binary_search_by(|(key, _)| cmp_ascii_upper(key, code)) {
            Ok(pos) => BY_SUCCESSOR[pos].1,
            Err(_) => &[],
        }
    };
    indices.iter().map(|&idx| &HISTORIC_COUNTRIES[idx])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn historic_lookups() {
        assert_eq!(by_code("suhh").unwrap().code, "SUHH");
        assert!(by_code("ß").is_none());
        let cs: Vec<_> = by_former_alpha2("cs").map(|h| h.code).collect();
        assert_eq!(cs, ["CSHH", "CSXX"]);
        let rs: Vec<_> = by_successor("rs").map(|h| h.code).collect();
        assert_eq!(rs, ["CSXX", "YUCS"]);
    }
}
