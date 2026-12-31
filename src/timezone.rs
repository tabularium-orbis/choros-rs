//! Offline IANA Time Zone Database catalog, legacy aliases, and CLDR Windows mappings.
//!
//! Lookups ignore surrounding space and ASCII letter case. [`by_id`] matches only
//! canonical geographic zones from `zone1970.tab`; [`canonical`] and [`resolve`] also
//! accept legacy aliases from IANA `backward`.

use crate::country::Coordinates;
use crate::fold::cmp_ascii_upper;
use crate::generated_timezones::{
    WINDOWS_ZONES, ZONE_BY_ALIAS, ZONE_BY_ID, ZONES, ZONES_BY_COUNTRY,
};

/// A canonical IANA Time Zone Database entry from `zone1970.tab`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Zone {
    /// Canonical IANA timezone identifier, such as `America/Sao_Paulo`.
    pub id: &'static str,
    /// Two-letter ISO 3166-1 country codes overlapping this zone (in `zone1970.tab` order).
    pub countries: &'static [&'static str],
    /// Reference coordinates of the zone's principal city.
    pub coordinates: Coordinates,
    /// Optional zone description from `zone1970.tab`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub comment: Option<&'static str>,
    /// Legacy IANA `backward` aliases that map to this canonical zone.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "<[_]>::is_empty"))]
    pub aliases: &'static [&'static str],
    /// Primary Windows timezone name from CLDR `windowsZones.json`, if mapped.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub windows: Option<&'static str>,
}

/// Internal CLDR Windows-to-IANA mapping record.
#[derive(Clone, Copy)]
pub(crate) struct WindowsMapping {
    pub(crate) name_upper: &'static str,
    pub(crate) default: &'static str,
    pub(crate) territories: &'static [(&'static str, &'static str)],
}

/// Returns all canonical IANA timezones in `zone1970.tab` order.
pub fn all() -> &'static [Zone] {
    ZONES
}

/// Reports whether `id` is an exact canonical IANA timezone ID or one of the
/// supported UTC identifiers (`UTC`, `Etc/UTC`).
pub fn is_valid(id: &str) -> bool {
    if id == "UTC" || id == "Etc/UTC" {
        return true;
    }
    match by_id(id) {
        Some(zone) => zone.id == id,
        None => false,
    }
}

/// Finds a canonical IANA timezone by ID, ignoring surrounding space and ASCII case.
///
/// Legacy aliases and non-geographic UTC identifiers (`UTC`, `Etc/UTC`) return `None`;
/// use [`resolve`] to accept legacy aliases.
pub fn by_id(id: &str) -> Option<&'static Zone> {
    let id = id.trim();
    if id.is_empty() || !id.is_ascii() {
        return None;
    }
    let pos = ZONE_BY_ID
        .binary_search_by(|(key, _)| cmp_ascii_upper(key, id))
        .ok()?;
    ZONES.get(ZONE_BY_ID[pos].1)
}

/// Resolves a canonical IANA ID or legacy IANA `backward` alias to its canonical ID,
/// ignoring surrounding space and ASCII case.
pub fn canonical(id: &str) -> Option<&'static str> {
    resolve(id).map(|zone| zone.id)
}

/// Finds a timezone by either its canonical IANA ID or a legacy IANA `backward` alias,
/// ignoring surrounding space and ASCII case.
pub fn resolve(id: &str) -> Option<&'static Zone> {
    let id = id.trim();
    if id.is_empty() || !id.is_ascii() {
        return None;
    }
    if let Ok(pos) = ZONE_BY_ID.binary_search_by(|(key, _)| cmp_ascii_upper(key, id)) {
        return ZONES.get(ZONE_BY_ID[pos].1);
    }
    let pos = ZONE_BY_ALIAS
        .binary_search_by(|(key, _)| cmp_ascii_upper(key, id))
        .ok()?;
    ZONES.get(ZONE_BY_ALIAS[pos].1)
}

/// Reports whether `id` is a legacy IANA `backward` alias (and not a canonical ID),
/// ignoring surrounding space and ASCII case.
pub fn is_alias(id: &str) -> bool {
    let id = id.trim();
    if id.is_empty() || !id.is_ascii() {
        return false;
    }
    ZONE_BY_ALIAS
        .binary_search_by(|(key, _)| cmp_ascii_upper(key, id))
        .is_ok()
}

/// Returns all legacy IANA `backward` aliases that map to the given canonical zone ID.
pub fn aliases(id: &str) -> &'static [&'static str] {
    match by_id(id) {
        Some(zone) => zone.aliases,
        None => &[],
    }
}

/// Returns the ISO 3166-1 alpha-2 country codes overlapping the given canonical zone ID.
pub fn countries_for(id: &str) -> &'static [&'static str] {
    match by_id(id) {
        Some(zone) => zone.countries,
        None => &[],
    }
}

/// Returns all canonical IANA timezones overlapping `country`, preserving `zone1970.tab`
/// order (primary zones first).
pub fn by_country(country: &str) -> impl Iterator<Item = &'static Zone> {
    let country = country.trim();
    let indices: &'static [usize] = if country.is_empty() || !country.is_ascii() {
        &[]
    } else {
        match ZONES_BY_COUNTRY.binary_search_by(|(key, _)| cmp_ascii_upper(key, country)) {
            Ok(pos) => ZONES_BY_COUNTRY[pos].1,
            Err(_) => &[],
        }
    };
    indices.iter().map(|&idx| &ZONES[idx])
}

/// Maps a Windows timezone name (such as `"Eastern Standard Time"` or `"UTC"`) to its
/// canonical IANA timezone ID using CLDR `windowsZones.json`.
///
/// When `territory` is `Some`, a territory-specific mapping is preferred before falling
/// back to the global default. `"UTC"` maps to `"Etc/UTC"`.
pub fn from_windows(name: &str, territory: Option<&str>) -> Option<&'static str> {
    let name = name.trim();
    if name.is_empty() || !name.is_ascii() {
        return None;
    }
    let pos = WINDOWS_ZONES
        .binary_search_by(|entry| cmp_ascii_upper(entry.name_upper, name))
        .ok()?;
    let entry = &WINDOWS_ZONES[pos];
    if let Some(cc) = territory {
        let cc = cc.trim();
        if !cc.is_empty() && cc.is_ascii() {
            if let Ok(tpos) = entry
                .territories
                .binary_search_by(|(key, _)| cmp_ascii_upper(key, cc))
            {
                return Some(entry.territories[tpos].1);
            }
        }
    }
    Some(entry.default)
}

/// Maps an IANA timezone ID (canonical or legacy alias, plus `"UTC"` and `"Etc/UTC"`)
/// to its primary Windows timezone name from CLDR `windowsZones.json`.
pub fn to_windows(id: &str) -> Option<&'static str> {
    let id = id.trim();
    if id.is_empty() || !id.is_ascii() {
        return None;
    }
    if id.eq_ignore_ascii_case("UTC") || id.eq_ignore_ascii_case("Etc/UTC") {
        return Some("UTC");
    }
    resolve(id).and_then(|zone| zone.windows)
}

/// Returns the canonical IANA timezone whose reference coordinates are closest to
/// `coords`, along with the WGS-84 Haversine distance in kilometers.
///
/// Returns `None` for non-finite coordinates or values outside `±90°` latitude and
/// `±180°` longitude.
pub fn nearest(coords: Coordinates) -> Option<(&'static Zone, f64)> {
    if !coords.latitude.is_finite()
        || !coords.longitude.is_finite()
        || coords.latitude.abs() > 90.0
        || coords.longitude.abs() > 180.0
    {
        return None;
    }
    let mut best: Option<(&'static Zone, f64)> = None;
    for zone in ZONES {
        let dist = coords.distance_km(zone.coordinates);
        match best {
            None => best = Some((zone, dist)),
            Some((_, best_dist)) if dist < best_dist => best = Some((zone, dist)),
            _ => {}
        }
    }
    best
}
