//! ISO 3166-2 country subdivisions, such as states and provinces.
//!
//! Lookups ignore surrounding space and letter case.

use crate::generated::SUBDIVISIONS;

/// An administrative subdivision from ISO 3166-2.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Subdivision {
    /// ISO 3166-2 code, such as `BR-SC`.
    pub code: &'static str,
    /// Two-letter code of the country.
    pub country: &'static str,
    /// Name from the source data.
    pub name: &'static str,
    /// Category, such as `State` or `Province`.
    pub category: &'static str,
    /// Code of the subdivision that contains this one.
    pub parent: Option<&'static str>,
}

/// Returns all subdivisions, sorted by code.
pub fn all() -> &'static [Subdivision] {
    SUBDIVISIONS
}

/// Finds a subdivision by its ISO 3166-2 code.
pub fn by_code(code: &str) -> Option<&'static Subdivision> {
    let code = code.trim().to_ascii_uppercase();
    let index = SUBDIVISIONS
        .binary_search_by(|subdivision| subdivision.code.cmp(&code))
        .ok()?;
    SUBDIVISIONS.get(index)
}

/// Returns the subdivisions of a country, sorted by code.
pub fn by_country(country: &str) -> &'static [Subdivision] {
    let country = country.trim().to_ascii_uppercase();
    let start = SUBDIVISIONS.partition_point(|s| s.country < country.as_str());
    let rest = &SUBDIVISIONS[start..];
    &rest[..rest.partition_point(|s| s.country == country)]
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
    let parent = parent.trim().to_ascii_uppercase();
    let country = parent.split('-').next().unwrap_or_default();
    by_country(country)
        .iter()
        .filter(move |subdivision| subdivision.parent == Some(parent.as_str()))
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

/// Lowercases a name and removes Latin diacritics.
fn fold(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for letter in name.trim().chars().flat_map(char::to_lowercase) {
        let plain = match letter {
            // Combining marks, as in decomposed input.
            '\u{300}'..='\u{36f}' => "",
            '\u{2018}' | '\u{2019}' | '\u{2bc}' => "'",
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' | 'ǎ' | 'ǟ' | 'ǡ' | 'ǻ' | 'ȁ'
            | 'ȃ' | 'ȧ' | 'ḁ' | 'ạ' | 'ả' | 'ấ' | 'ầ' | 'ẩ' | 'ẫ' | 'ậ' | 'ắ' | 'ằ' | 'ẳ' | 'ẵ'
            | 'ặ' => "a",
            'æ' => "ae",
            'ḃ' | 'ḅ' | 'ḇ' => "b",
            'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' | 'ḉ' => "c",
            'ð' | 'ď' | 'đ' | 'ḋ' | 'ḍ' | 'ḏ' | 'ḑ' | 'ḓ' => "d",
            'ǆ' | 'ǳ' => "dz",
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' | 'ȅ' | 'ȇ' | 'ȩ' | 'ḕ' | 'ḗ'
            | 'ḙ' | 'ḛ' | 'ḝ' | 'ẹ' | 'ẻ' | 'ẽ' | 'ế' | 'ề' | 'ể' | 'ễ' | 'ệ' => {
                "e"
            }
            'ḟ' => "f",
            'ĝ' | 'ğ' | 'ġ' | 'ģ' | 'ǧ' | 'ǵ' | 'ḡ' => "g",
            'ĥ' | 'ħ' | 'ȟ' | 'ḣ' | 'ḥ' | 'ḧ' | 'ḩ' | 'ḫ' | 'ẖ' => "h",
            'ì' | 'í' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' | 'ǐ' | 'ȉ' | 'ȋ' | 'ḭ' | 'ḯ'
            | 'ỉ' | 'ị' => "i",
            'ĳ' => "ij",
            'ĵ' | 'ǰ' => "j",
            'ķ' | 'ĸ' | 'ǩ' | 'ḱ' | 'ḳ' | 'ḵ' => "k",
            'ĺ' | 'ļ' | 'ľ' | 'ŀ' | 'ł' | 'ḷ' | 'ḹ' | 'ḻ' | 'ḽ' => "l",
            'ǉ' => "lj",
            'ḿ' | 'ṁ' | 'ṃ' => "m",
            'ñ' | 'ń' | 'ņ' | 'ň' | 'ŉ' | 'ŋ' | 'ǹ' | 'ṅ' | 'ṇ' | 'ṉ' | 'ṋ' => "n",
            'ǌ' => "nj",
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ŏ' | 'ő' | 'ơ' | 'ǒ' | 'ǫ' | 'ǭ' | 'ȍ'
            | 'ȏ' | 'ȫ' | 'ȭ' | 'ȯ' | 'ȱ' | 'ṍ' | 'ṏ' | 'ṑ' | 'ṓ' | 'ọ' | 'ỏ' | 'ố' | 'ồ' | 'ổ'
            | 'ỗ' | 'ộ' | 'ớ' | 'ờ' | 'ở' | 'ỡ' | 'ợ' => "o",
            'œ' => "oe",
            'ṕ' | 'ṗ' => "p",
            'ŕ' | 'ŗ' | 'ř' | 'ȑ' | 'ȓ' | 'ṙ' | 'ṛ' | 'ṝ' | 'ṟ' => "r",
            'ś' | 'ŝ' | 'ş' | 'š' | 'ſ' | 'ș' | 'ṡ' | 'ṣ' | 'ṥ' | 'ṧ' | 'ṩ' | 'ẛ' => {
                "s"
            }
            'ß' => "ss",
            'ţ' | 'ť' | 'ŧ' | 'ț' | 'ṫ' | 'ṭ' | 'ṯ' | 'ṱ' | 'ẗ' => "t",
            'þ' => "th",
            'ù' | 'ú' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' | 'ư' | 'ǔ' | 'ǖ' | 'ǘ'
            | 'ǚ' | 'ǜ' | 'ȕ' | 'ȗ' | 'ṳ' | 'ṵ' | 'ṷ' | 'ṹ' | 'ṻ' | 'ụ' | 'ủ' | 'ứ' | 'ừ' | 'ử'
            | 'ữ' | 'ự' => "u",
            'ṽ' | 'ṿ' => "v",
            'ŵ' | 'ẁ' | 'ẃ' | 'ẅ' | 'ẇ' | 'ẉ' | 'ẘ' => "w",
            'ẋ' | 'ẍ' => "x",
            'ý' | 'ÿ' | 'ŷ' | 'ȳ' | 'ẏ' | 'ẙ' | 'ỳ' | 'ỵ' | 'ỷ' | 'ỹ' => "y",
            'ź' | 'ż' | 'ž' | 'ẑ' | 'ẓ' | 'ẕ' => "z",
            _ => {
                out.push(letter);
                continue;
            }
        };
        out.push_str(plain);
    }
    out
}
