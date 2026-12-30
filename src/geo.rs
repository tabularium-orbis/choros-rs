//! Country-level geographic topology and spatial queries: land border adjacency,
//! landlocked classification, inter-country great-circle distances and bearings,
//! and nearest-country lookup.

use crate::country::{self, Coordinates, Country};
use crate::fold::cmp_ascii_upper;
use crate::generated_geo::{BORDERS, LANDLOCKED};

/// Returns the sorted ISO 3166-1 alpha-2 codes of countries and territories that
/// share a land border with `country`, or an empty slice if none or unknown.
pub fn neighbors(country: &str) -> &'static [&'static str] {
    let code = country.trim();
    if code.is_empty() || !code.is_ascii() {
        return &[];
    }
    match BORDERS.binary_search_by(|(key, _)| cmp_ascii_upper(key, code)) {
        Ok(idx) => BORDERS[idx].1,
        Err(_) => &[],
    }
}

/// Returns an iterator of full [`Country`] entries for all land-border neighbors
/// of `country`, sorted by alpha-2 code.
pub fn neighbor_countries(country: &str) -> impl Iterator<Item = &'static Country> {
    neighbors(country)
        .iter()
        .filter_map(|&code| country::by_alpha2(code))
}

/// Reports whether countries `a` and `b` share a land border.
pub fn shares_border(a: &str, b: &str) -> bool {
    let b = b.trim();
    if b.is_empty() || !b.is_ascii() {
        return false;
    }
    neighbors(a)
        .binary_search_by(|neighbor| cmp_ascii_upper(neighbor, b))
        .is_ok()
}

/// Reports whether `country` has no direct access to the open ocean.
pub fn is_landlocked(country: &str) -> bool {
    let code = country.trim();
    if code.is_empty() || !code.is_ascii() {
        return false;
    }
    LANDLOCKED
        .binary_search_by(|item| cmp_ascii_upper(item, code))
        .is_ok()
}

/// Reports whether `country` shares at least one land border with another
/// country or territory.
pub fn has_land_borders(country: &str) -> bool {
    !neighbors(country).is_empty()
}

/// Returns all landlocked country and territory codes, sorted by alpha-2 code.
pub fn landlocked() -> &'static [&'static str] {
    LANDLOCKED
}

fn endpoints(a: &str, b: &str) -> Option<(Coordinates, Coordinates)> {
    let ca = country::by_alpha2(a)?.coordinates?;
    let cb = country::by_alpha2(b)?.coordinates?;
    Some((ca, cb))
}

/// Returns the great-circle distance in kilometers between the reference
/// coordinates of countries `a` and `b`, or `None` if either country is unknown
/// or has no reference coordinates.
pub fn distance_km(a: &str, b: &str) -> Option<f64> {
    let (from, to) = endpoints(a, b)?;
    Some(from.distance_km(to))
}

/// Returns the great-circle distance in statute miles between the reference
/// coordinates of countries `a` and `b`, or `None` if either country is unknown
/// or has no reference coordinates.
pub fn distance_miles(a: &str, b: &str) -> Option<f64> {
    let (from, to) = endpoints(a, b)?;
    Some(from.distance_miles(to))
}

/// Returns the initial compass bearing in degrees `[0, 360)` from country `a`
/// to country `b`, or `None` if either country is unknown or has no reference
/// coordinates.
pub fn bearing(a: &str, b: &str) -> Option<f64> {
    let (from, to) = endpoints(a, b)?;
    Some(from.bearing(to))
}

/// Returns the country or territory whose reference coordinates are closest to
/// `coords`, along with the great-circle distance in kilometers.
///
/// Returns `None` for non-finite coordinates or values outside `±90°` latitude
/// and `±180°` longitude.
pub fn nearest(coords: Coordinates) -> Option<(&'static Country, f64)> {
    if !(coords.latitude.abs() <= 90.0 && coords.longitude.abs() <= 180.0) {
        return None;
    }
    let mut best: Option<&'static Country> = None;
    let mut best_dist = f64::MAX;
    for entry in country::all() {
        let Some(point) = entry.coordinates else {
            continue;
        };
        let d = coords.distance_km(point);
        if d < best_dist {
            best_dist = d;
            best = Some(entry);
        }
    }
    best.map(|c| (c, best_dist))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borders_and_spatial_queries() {
        assert_eq!(neighbors("br").len(), 10);
        assert!(shares_border("BR", "AR"));
        assert!(!shares_border("BR", "CL"));
        assert!(is_landlocked("XK"));
        assert!(!is_landlocked("BR"));
        assert!(!has_land_borders("JP"));
        assert!(has_land_borders("GB"));
        assert_eq!(neighbor_countries("US").count(), 2);

        let km = distance_km("GB", "FR").unwrap();
        assert!((200.0..600.0).contains(&km));
        assert!(distance_km("BV", "US").is_none());

        let (jp, dist) = nearest(Coordinates {
            latitude: 35.6762,
            longitude: 139.6503,
        })
        .unwrap();
        assert_eq!(jp.alpha2, "JP");
        assert!(dist < 50.0);
        assert!(
            nearest(Coordinates {
                latitude: f64::NAN,
                longitude: 0.0
            })
            .is_none()
        );
    }
}
