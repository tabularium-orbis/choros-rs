//! Countries from ISO 3166-1, plus Kosovo.
//!
//! Lookups ignore surrounding space and letter case. Name lookups also ignore Latin
//! diacritics.

use crate::fold::{cmp_ascii_upper, fold};
use crate::generated::{COUNTRIES, COUNTRY_BY_ALPHA3, COUNTRY_BY_NAME, COUNTRY_BY_NUMERIC};

/// A position in decimal degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coordinates {
    /// Degrees north of the equator; negative values are south.
    pub latitude: f64,
    /// Degrees east of Greenwich; negative values are west.
    pub longitude: f64,
}

impl Coordinates {
    /// Great-circle distance in kilometers to `other` using the WGS-84 Haversine formula
    /// (mean Earth radius `6371.0088` km).
    pub fn distance_km(self, other: Coordinates) -> f64 {
        const EARTH_RADIUS_KM: f64 = 6371.0088;
        let lat1 = self.latitude.to_radians();
        let lat2 = other.latitude.to_radians();
        let dlat = (other.latitude - self.latitude).to_radians();
        let dlon = (other.longitude - self.longitude).to_radians();
        let sin_dlat = (dlat / 2.0).sin();
        let sin_dlon = (dlon / 2.0).sin();
        let a = (sin_dlat * sin_dlat + lat1.cos() * lat2.cos() * sin_dlon * sin_dlon).min(1.0);
        2.0 * EARTH_RADIUS_KM * a.sqrt().asin()
    }

    /// Great-circle distance in statute miles to `other`.
    pub fn distance_miles(self, other: Coordinates) -> f64 {
        self.distance_km(other) * 0.621371192237334
    }

    /// Initial compass bearing in degrees `[0, 360)` from `self` to `other`.
    pub fn bearing(self, other: Coordinates) -> f64 {
        let lat1 = self.latitude.to_radians();
        let lat2 = other.latitude.to_radians();
        let dlon = (other.longitude - self.longitude).to_radians();
        let y = dlon.sin() * lat2.cos();
        let x = lat1.cos() * lat2.sin() - lat1.sin() * lat2.cos() * dlon.cos();
        (y.atan2(x).to_degrees() + 360.0) % 360.0
    }
}

/// Country data from ISO 3166-1, plus Kosovo under its user-assigned code `XK`.
#[derive(Clone, Copy, Debug, PartialEq)]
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
    /// Position of the country's primary time zone city (for Brazil it is São Paulo;
    /// for Australia, Sydney; for Russia, Moscow). `None` for the uninhabited Bouvet
    /// Island and Heard Island and McDonald Islands, which have no time zone.
    pub coordinates: Option<Coordinates>,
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

/// Returns all countries, sorted by two-letter code.
pub fn all() -> &'static [Country] {
    COUNTRIES
}

/// Finds a country by its two-letter code.
pub fn by_alpha2(code: &str) -> Option<&'static Country> {
    let code = code.trim();
    if code.is_empty() || !code.is_ascii() {
        return None;
    }
    let index = COUNTRIES
        .binary_search_by(|country| cmp_ascii_upper(country.alpha2, code))
        .ok()?;
    COUNTRIES.get(index)
}

/// Finds a country by its three-letter code.
pub fn by_alpha3(code: &str) -> Option<&'static Country> {
    let code = code.trim();
    if code.is_empty() || !code.is_ascii() {
        return None;
    }
    let pos = COUNTRY_BY_ALPHA3
        .binary_search_by(|(key, _)| cmp_ascii_upper(key, code))
        .ok()?;
    COUNTRIES.get(COUNTRY_BY_ALPHA3[pos].1)
}

/// Finds a country by its three-digit numeric code, including leading zeroes.
pub fn by_numeric(code: &str) -> Option<&'static Country> {
    let code = code.trim();
    if code.is_empty() {
        return None;
    }
    let pos = COUNTRY_BY_NUMERIC
        .binary_search_by(|(key, _)| (*key).cmp(code))
        .ok()?;
    COUNTRIES.get(COUNTRY_BY_NUMERIC[pos].1)
}

/// Finds a country by its name, official name or an alias, ignoring case and Latin
/// diacritics.
///
/// ```
/// use choros::country;
///
/// assert_eq!(country::by_name("cote d'ivoire").unwrap().alpha2, "CI");
/// assert_eq!(country::by_name("Czech Republic").unwrap().alpha2, "CZ");
/// ```
pub fn by_name(name: &str) -> Option<&'static Country> {
    let key = fold(name);
    if key.is_empty() {
        return None;
    }
    let pos = COUNTRY_BY_NAME
        .binary_search_by(|(entry, _)| (*entry).cmp(key.as_str()))
        .ok()?;
    COUNTRIES.get(COUNTRY_BY_NAME[pos].1)
}
