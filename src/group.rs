//! Geopolitical, economic, customs, military, and regional country groupings
//! (such as EU, EZ, UN, EEA, Schengen, SEPA, MERCOSUR, ASEAN, G7, G20, OECD,
//! NATO, BRICS, and Commonwealth).

use crate::country::{self, Country};
use crate::fold::cmp_ascii_upper;
use crate::generated_groups::{GROUPS, GROUPS_BY_COUNTRY};

/// Broad purpose category for a geopolitical or economic grouping.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum Category {
    /// Customs union or free-movement border area (e.g. Schengen, SACU).
    Customs,
    /// Economic, monetary, or trade bloc (e.g. Eurozone, OECD, SEPA, MERCOSUR).
    Economic,
    /// Mutual-defense or military alliance (e.g. NATO).
    Military,
    /// Political intergovernmental organization (e.g. UN, EU, Commonwealth).
    Political,
    /// Regional geographic or cooperation grouping (e.g. Nordic, LATAM, Benelux).
    Regional,
}

impl Category {
    /// Returns the lowercase wire name of the category (such as `"economic"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Customs => "customs",
            Self::Economic => "economic",
            Self::Military => "military",
            Self::Political => "political",
            Self::Regional => "regional",
        }
    }

    pub(crate) fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if !trimmed.is_ascii() {
            return None;
        }
        if trimmed.eq_ignore_ascii_case("customs") {
            Some(Self::Customs)
        } else if trimmed.eq_ignore_ascii_case("economic") {
            Some(Self::Economic)
        } else if trimmed.eq_ignore_ascii_case("military") {
            Some(Self::Military)
        } else if trimmed.eq_ignore_ascii_case("political") {
            Some(Self::Political)
        } else if trimmed.eq_ignore_ascii_case("regional") {
            Some(Self::Regional)
        } else {
            None
        }
    }
}

/// A geopolitical, economic, customs, military, or regional country grouping.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Group {
    /// Canonical uppercase grouping code, such as `"EU"` or `"MERCOSUR"`.
    pub code: &'static str,
    /// English name of the grouping.
    pub name: &'static str,
    /// Broad purpose category.
    pub category: Category,
    /// Member ISO 3166-1 alpha-2 country codes, sorted lexicographically.
    pub members: &'static [&'static str],
}

/// Returns all country groupings, sorted by code.
pub fn all() -> &'static [Group] {
    GROUPS
}

/// Finds a grouping by code, ignoring surrounding space and ASCII case.
pub fn by_code(code: &str) -> Option<&'static Group> {
    let code = code.trim();
    if code.is_empty() || !code.is_ascii() {
        return None;
    }
    let idx = GROUPS
        .binary_search_by(|g| cmp_ascii_upper(g.code, code))
        .ok()?;
    GROUPS.get(idx)
}

/// Returns the sorted ISO 3166-1 alpha-2 member codes of a grouping, or an empty slice.
pub fn members(code: &str) -> &'static [&'static str] {
    by_code(code).map_or(&[], |g| g.members)
}

/// Returns full [`Country`] records for all members of a grouping.
pub fn member_countries(code: &str) -> Vec<&'static Country> {
    members(code)
        .iter()
        .filter_map(|&cc| country::by_alpha2(cc))
        .collect()
}

/// Reports whether `country` belongs to the grouping `code`.
pub fn is_member(country: &str, code: &str) -> bool {
    let Some(group) = by_code(code) else {
        return false;
    };
    let cc = country.trim();
    if cc.is_empty() || !cc.is_ascii() {
        return false;
    }
    group
        .members
        .binary_search_by(|member| cmp_ascii_upper(member, cc))
        .is_ok()
}

/// Returns all groupings to which `country` belongs, sorted by group code.
pub fn by_country(country: &str) -> impl Iterator<Item = &'static Group> {
    let cc = country.trim();
    let indices: &'static [usize] = if cc.is_empty() || !cc.is_ascii() {
        &[]
    } else {
        match GROUPS_BY_COUNTRY.binary_search_by(|(key, _)| cmp_ascii_upper(key, cc)) {
            Ok(pos) => GROUPS_BY_COUNTRY[pos].1,
            Err(_) => &[],
        }
    };
    indices.iter().map(|&idx| &GROUPS[idx])
}

/// Returns all groupings matching `category` (case-insensitive), sorted by code.
pub fn by_category(category: &str) -> impl Iterator<Item = &'static Group> {
    let want = Category::parse(category);
    GROUPS
        .iter()
        .filter(move |g| want.is_some_and(|cat| g.category == cat))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn group_helpers_and_categories() {
        assert_eq!(all().len(), 24);
        assert_eq!(by_code("eu").unwrap().category, Category::Economic);
        assert_eq!(Category::Economic.as_str(), "economic");
        assert!(is_member("de", "eu"));
        assert!(!is_member("br", "eu"));
        assert_eq!(
            member_countries("MERCOSUR").len(),
            members("MERCOSUR").len()
        );
        assert!(by_country("BR").any(|g| g.code == "MERCOSUR"));
        assert!(by_category("military").any(|g| g.code == "NATO"));
    }
}
