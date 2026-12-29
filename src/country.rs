//! Countries from ISO 3166-1, plus Kosovo.
//!
//! Lookups ignore surrounding space and letter case. Name lookups also ignore Latin
//! diacritics.

use crate::fold::fold;
use crate::generated::COUNTRIES;

/// A position in decimal degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coordinates {
    /// Degrees north of the equator; negative values are south.
    pub latitude: f64,
    /// Degrees east of Greenwich; negative values are west.
    pub longitude: f64,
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
    /// A reference position: usually the city of the first IANA time zone listed for the
    /// country. It is not the country's centre and can be far from the capital: for
    /// Brazil it is the island of Fernando de Noronha. `None` for the uninhabited Bouvet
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
    COUNTRIES
        .iter()
        .find(|country| country.alpha2.eq_ignore_ascii_case(code))
}

/// Finds a country by its three-letter code.
pub fn by_alpha3(code: &str) -> Option<&'static Country> {
    let code = code.trim();
    COUNTRIES
        .iter()
        .find(|country| country.alpha3.eq_ignore_ascii_case(code))
}

/// Finds a country by its three-digit numeric code, including leading zeroes.
pub fn by_numeric(code: &str) -> Option<&'static Country> {
    let code = code.trim();
    COUNTRIES
        .iter()
        .find(|country| !code.is_empty() && country.numeric == code)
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
    COUNTRIES.iter().find(|country| {
        [country.name]
            .into_iter()
            .chain(country.official_name)
            .chain(country.aliases.iter().copied())
            .any(|name| fold(name) == key)
    })
}
