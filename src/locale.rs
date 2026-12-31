//! ISO 639-1/2/3 languages, ISO 15924 scripts, CLDR speaker demographics,
//! BCP 47 tag parsing and UTS #35 likely-subtags maximize/minimize, and
//! RFC 9110 `Accept-Language` negotiation.

use std::cmp::Ordering;
use std::error::Error;
use std::fmt;

use crate::country;
use crate::fold::cmp_ascii_upper;
use crate::generated_locales::{
    LANGUAGE_ALIASES, LANGUAGES, LANGUAGES_BY_COUNTRY, LIKELY_SUBTAGS, REGIONS, SCRIPTS,
    SPOKEN_BY_COUNTRY,
};

/// Error returned when a BCP 47 language tag is syntactically invalid or contains
/// an unrecognized language, script, or region subtag.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidTag;

impl fmt::Display for InvalidTag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("locale: invalid BCP 47 tag")
    }
}

impl Error for InvalidTag {}

/// Official status of a language within a country from Unicode CLDR `territoryInfo`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum LanguageStatus {
    /// Nationwide de jure official language.
    Official,
    /// Nationwide de facto official language.
    DeFactoOfficial,
    /// Official language in a specific region or subdivision.
    OfficialRegional,
    /// Spoken language without official status in CLDR.
    #[cfg_attr(feature = "serde", serde(rename = ""))]
    Unofficial,
}

#[cfg(feature = "serde")]
impl LanguageStatus {
    fn is_unofficial(&self) -> bool {
        *self == Self::Unofficial
    }
}

/// Speaker share and official status of a language within a country.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct CountryLanguage {
    /// Canonical ISO 639 language code.
    pub language: &'static str,
    /// Estimated speaker share percentage (0..=100).
    pub population_percent: f64,
    /// Official status within the country.
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "LanguageStatus::is_unofficial")
    )]
    pub status: LanguageStatus,
}

/// ISO 639-3 scope classification.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LanguageScope {
    /// Single individual language.
    #[cfg_attr(feature = "serde", serde(rename = "I"))]
    Individual,
    /// Macrolanguage encompassing multiple closely related individual languages.
    #[cfg_attr(feature = "serde", serde(rename = "M"))]
    Macrolanguage,
    /// Special ISO 639-3 code (such as `und` or `mul`).
    #[cfg_attr(feature = "serde", serde(rename = "S"))]
    Special,
}

/// ISO 639-3 language type classification.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LanguageType {
    /// Living language with native speakers.
    #[cfg_attr(feature = "serde", serde(rename = "L"))]
    Living,
    /// Extinct language in recent times.
    #[cfg_attr(feature = "serde", serde(rename = "E"))]
    Extinct,
    /// Historical language distinct from any modern descendant.
    #[cfg_attr(feature = "serde", serde(rename = "H"))]
    Historical,
    /// Constructed language (such as Esperanto).
    #[cfg_attr(feature = "serde", serde(rename = "C"))]
    Constructed,
    /// Special ISO 639-3 classification.
    #[cfg_attr(feature = "serde", serde(rename = "S"))]
    Special,
}

/// An ISO 639-1/2/3 language record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Language {
    /// Canonical code (ISO 639-1 alpha-2 when available, otherwise ISO 639-2/3 alpha-3).
    pub code: &'static str,
    /// ISO 639-1 two-letter code, if one exists.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub alpha2: Option<&'static str>,
    /// ISO 639-2/3 three-letter code, if one exists.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub alpha3: Option<&'static str>,
    /// English language name.
    pub name: &'static str,
    /// ISO 639-3 scope classification, when present.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub scope: Option<LanguageScope>,
    /// ISO 639-3 type classification, when present.
    #[cfg_attr(
        feature = "serde",
        serde(rename = "type", skip_serializing_if = "Option::is_none")
    )]
    pub lang_type: Option<LanguageType>,
    /// ISO 3166-1 alpha-2 codes of countries where the language is nationwide official.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "<[_]>::is_empty"))]
    pub countries: &'static [&'static str],
}

/// Primary text layout direction of a writing script.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "UPPERCASE"))]
pub enum Direction {
    /// Left-to-right text direction.
    Ltr,
    /// Right-to-left text direction.
    Rtl,
}

impl Direction {
    /// Returns `"LTR"` or `"RTL"`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ltr => "LTR",
            Self::Rtl => "RTL",
        }
    }
}

/// An ISO 15924 writing script record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Script {
    /// Four-letter ISO 15924 script code in Title Case (such as `"Latn"` or `"Arab"`).
    pub code: &'static str,
    /// Three-digit ISO 15924 numeric code.
    pub numeric: &'static str,
    /// English script name.
    pub name: &'static str,
    /// Primary text direction (`Ltr` or `Rtl`).
    pub direction: Direction,
}

impl Script {
    /// Reports whether the script is written right-to-left.
    pub const fn is_rtl(self) -> bool {
        matches!(self.direction, Direction::Rtl)
    }
}

/// A parsed BCP 47 language tag (such as `"pt-Latn-BR"` or `"es-419"`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Tag {
    /// Primary ISO 639 language subtag (lowercase).
    pub language: String,
    /// Optional ISO 15924 script subtag (Title Case, e.g. `"Latn"`).
    pub script: Option<String>,
    /// Optional ISO 3166-1 alpha-2 region subtag (uppercase, e.g. `"BR"`).
    pub region: Option<String>,
    /// Optional UN M49 three-digit region subtag (e.g. `"419"`).
    pub region_m49: Option<String>,
    /// Registered BCP 47 variant subtags.
    pub variants: Vec<String>,
}

/// A weighted entry parsed from an HTTP `Accept-Language` header.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct WeightedTag {
    /// Parsed BCP 47 tag, or `None` when [`Self::wildcard`] is `true`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub tag: Option<Tag>,
    /// Quality weight (`q` parameter) in `[0.0, 1.0]`.
    pub quality: f64,
    /// Whether this entry represents the `*` wildcard range.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "std::ops::Not::not")
    )]
    pub wildcard: bool,
}

fn title_case_ascii(s: &str) -> String {
    if s.is_empty() || !s.is_ascii() {
        return s.to_owned();
    }
    let mut out = s.to_ascii_lowercase();
    out[..1].make_ascii_uppercase();
    out
}

fn is_ascii_alpha(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphabetic())
}

fn is_ascii_digit(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn is_valid_variant(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.len() == 4 {
        if !bytes[0].is_ascii_digit() {
            return false;
        }
    } else if !(5..=8).contains(&bytes.len()) {
        return false;
    }
    bytes.iter().all(|b| b.is_ascii_alphanumeric())
}

fn unique_variants(variants: &[String]) -> bool {
    if variants.len() < 2 {
        return true;
    }
    for i in 0..variants.len() {
        if variants[i + 1..].contains(&variants[i]) {
            return false;
        }
    }
    true
}

fn is_valid_region_m49(code: &str) -> bool {
    REGIONS.binary_search(&code).is_ok()
}

pub(crate) fn canonical_language(code: &str) -> &str {
    match LANGUAGE_ALIASES.binary_search_by_key(&code, |(k, _)| *k) {
        Ok(pos) => LANGUAGE_ALIASES[pos].1,
        Err(_) => code,
    }
}

/// Returns all ISO 639 languages sorted by canonical code.
pub fn all_languages() -> &'static [Language] {
    LANGUAGES
}

/// Returns all ISO 15924 scripts sorted by code.
pub fn all_scripts() -> &'static [Script] {
    SCRIPTS
}

/// Reports whether `code` is a recognized canonical lowercase ISO 639 language code
/// or ISO 639-2/3 alias.
pub fn is_valid_language(code: &str) -> bool {
    LANGUAGES.binary_search_by_key(&code, |l| l.code).is_ok()
        || LANGUAGE_ALIASES
            .binary_search_by_key(&code, |(k, _)| *k)
            .is_ok()
}

/// Reports whether `code` is a recognized canonical Title Case ISO 15924 script code.
pub fn is_valid_script(code: &str) -> bool {
    SCRIPTS.binary_search_by_key(&code, |s| s.code).is_ok()
}

/// Finds a language by ISO 639-1, 639-2, or 639-3 code (including bibliographic aliases),
/// ignoring surrounding space and ASCII case.
pub fn by_language(code: &str) -> Option<&'static Language> {
    if let Ok(idx) = LANGUAGES.binary_search_by_key(&code, |l| l.code) {
        return LANGUAGES.get(idx);
    }
    let trimmed = code.trim();
    if trimmed.is_empty() || !trimmed.is_ascii() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if let Ok(idx) = LANGUAGES.binary_search_by_key(&lower.as_str(), |l| l.code) {
        return LANGUAGES.get(idx);
    }
    let pos = LANGUAGE_ALIASES
        .binary_search_by_key(&lower.as_str(), |(k, _)| *k)
        .ok()?;
    let canon = LANGUAGE_ALIASES[pos].1;
    let idx = LANGUAGES.binary_search_by_key(&canon, |l| l.code).ok()?;
    LANGUAGES.get(idx)
}

/// Finds a script by 4-letter ISO 15924 code, ignoring surrounding space and ASCII case.
pub fn by_script(code: &str) -> Option<&'static Script> {
    if let Ok(idx) = SCRIPTS.binary_search_by_key(&code, |s| s.code) {
        return SCRIPTS.get(idx);
    }
    let trimmed = code.trim();
    if trimmed.is_empty() || !trimmed.is_ascii() {
        return None;
    }
    let norm = title_case_ascii(trimmed);
    let idx = SCRIPTS
        .binary_search_by_key(&norm.as_str(), |s| s.code)
        .ok()?;
    SCRIPTS.get(idx)
}

/// Returns the default ISO 15924 script for a language code using CLDR `likelySubtags`.
pub fn likely_script(code: &str) -> Option<&'static Script> {
    let lang = by_language(code)?;
    let max = Tag {
        language: lang.code.to_owned(),
        ..Tag::default()
    }
    .maximize();
    by_script(max.script.as_deref()?)
}

/// Returns nationwide official and de facto official languages for `country`.
pub fn by_country(country: &str) -> impl Iterator<Item = &'static Language> {
    let cc = country.trim();
    let indices: &'static [usize] = if cc.is_empty() || !cc.is_ascii() {
        &[]
    } else {
        match LANGUAGES_BY_COUNTRY.binary_search_by(|(key, _)| cmp_ascii_upper(key, cc)) {
            Ok(pos) => LANGUAGES_BY_COUNTRY[pos].1,
            Err(_) => &[],
        }
    };
    indices.iter().map(|&idx| &LANGUAGES[idx])
}

/// Returns CLDR `territoryInfo` speaker demographics for `country`, sorted by descending share.
pub fn spoken_in(country: &str) -> &'static [CountryLanguage] {
    let cc = country.trim();
    if cc.is_empty() || !cc.is_ascii() {
        return &[];
    }
    match SPOKEN_BY_COUNTRY.binary_search_by(|(key, _)| cmp_ascii_upper(key, cc)) {
        Ok(pos) => SPOKEN_BY_COUNTRY[pos].1,
        Err(_) => &[],
    }
}

/// Returns languages with official, de facto official, or official regional status in `country`,
/// ordered by descending speaker share.
pub fn official_in(country: &str) -> Vec<&'static Language> {
    spoken_in(country)
        .iter()
        .filter(|e| e.status != LanguageStatus::Unofficial)
        .filter_map(|e| by_language(e.language))
        .collect()
}

/// Parses and validates a BCP 47 language tag (supporting `-` and `_` separators).
///
/// Extensions and private-use subtags are rejected with [`InvalidTag`].
pub fn parse_bcp47(tag: &str) -> Result<Tag, InvalidTag> {
    let raw = tag.trim();
    if raw.is_empty() {
        return Err(InvalidTag);
    }
    let normalized = raw.replace('_', "-");
    let mut out = Tag::default();
    let mut stage = 0u8; // 0=lang, 1=script/region/variant, 2=region/variant, 3=variant

    for part in normalized.split('-') {
        if part.is_empty() {
            return Err(InvalidTag);
        }
        match stage {
            0 => {
                if !is_ascii_alpha(part) || !(2..=3).contains(&part.len()) {
                    return Err(InvalidTag);
                }
                let lang = part.to_ascii_lowercase();
                if !is_valid_language(&lang) {
                    return Err(InvalidTag);
                }
                out.language = lang;
                stage = 1;
            }
            1 | 2 => {
                if stage == 1 && part.len() == 4 && is_ascii_alpha(part) {
                    let sc = title_case_ascii(part);
                    if !is_valid_script(&sc) {
                        return Err(InvalidTag);
                    }
                    out.script = Some(sc);
                    stage = 2;
                    continue;
                }
                if part.len() == 2 && is_ascii_alpha(part) {
                    let a2 = part.to_ascii_uppercase();
                    if country::by_alpha2(&a2).is_none() {
                        return Err(InvalidTag);
                    }
                    out.region = Some(a2);
                } else if part.len() == 3 && is_ascii_digit(part) {
                    if !is_valid_region_m49(part) {
                        return Err(InvalidTag);
                    }
                    out.region_m49 = Some(part.to_owned());
                } else {
                    if !is_valid_variant(part) {
                        return Err(InvalidTag);
                    }
                    out.variants.push(part.to_ascii_lowercase());
                }
                stage = 3;
            }
            _ => {
                if !is_valid_variant(part) {
                    return Err(InvalidTag);
                }
                out.variants.push(part.to_ascii_lowercase());
            }
        }
    }

    if !unique_variants(&out.variants) {
        return Err(InvalidTag);
    }
    Ok(out)
}

fn parse_likely_target(s: &str) -> (String, Option<String>, Option<String>, Option<String>) {
    let mut lang = String::new();
    let mut script = None;
    let mut region = None;
    let mut m49 = None;
    for part in s.split('-') {
        if lang.is_empty() {
            lang = part.to_ascii_lowercase();
        } else if script.is_none() && part.len() == 4 && is_ascii_alpha(part) {
            script = Some(title_case_ascii(part));
        } else if region.is_none() && part.len() == 2 && is_ascii_alpha(part) {
            region = Some(part.to_ascii_uppercase());
        } else if m49.is_none() && part.len() == 3 && is_ascii_digit(part) {
            m49 = Some(part.to_owned());
        }
    }
    (lang, script, region, m49)
}

impl Tag {
    fn region_str(&self) -> Option<String> {
        if let Some(r) = &self.region {
            Some(if r.is_ascii() {
                r.to_ascii_uppercase()
            } else {
                r.clone()
            })
        } else {
            self.region_m49.clone()
        }
    }

    fn same_core(&self, other: &Self) -> bool {
        self.language == other.language
            && self.script == other.script
            && self.region == other.region
            && self.region_m49 == other.region_m49
    }

    /// Reports whether all subtags exist in the catalogs and variants are valid and unique.
    pub fn is_valid(&self) -> bool {
        if !is_valid_language(&self.language) {
            return false;
        }
        if let Some(s) = &self.script {
            if !is_valid_script(s) {
                return false;
            }
        }
        if self.region.is_some() && self.region_m49.is_some() {
            return false;
        }
        if let Some(r) = &self.region {
            if country::by_alpha2(r).is_none_or(|c| c.alpha2 != r) {
                return false;
            }
        }
        if let Some(r) = &self.region_m49 {
            if !is_valid_region_m49(r) {
                return false;
            }
        }
        for v in &self.variants {
            if !is_valid_variant(v) || *v != v.to_ascii_lowercase() {
                return false;
            }
        }
        unique_variants(&self.variants)
    }

    /// Adds likely script and region subtags per UTS #35 using CLDR `likelySubtags`.
    pub fn maximize(&self) -> Self {
        let lang = if self.language.is_ascii() {
            self.language.to_ascii_lowercase()
        } else {
            self.language.clone()
        };
        let script = self.script.as_deref().map(|s| {
            if s.len() == 4 {
                title_case_ascii(s)
            } else {
                s.to_owned()
            }
        });
        let region = self.region_str();
        let lookup_lang = if lang.is_empty() {
            "und"
        } else {
            canonical_language(&lang)
        };

        let find_likely = |k: &str| -> Option<&'static str> {
            LIKELY_SUBTAGS
                .binary_search_by_key(&k, |(key, _)| *key)
                .ok()
                .map(|pos| LIKELY_SUBTAGS[pos].1)
        };

        let mut matched: Option<&'static str> = None;
        if let (Some(sc), Some(rg)) = (&script, &region) {
            matched = find_likely(&format!("{lookup_lang}-{sc}-{rg}"));
        }
        if matched.is_none() {
            if let Some(sc) = &script {
                matched = find_likely(&format!("{lookup_lang}-{sc}"));
            }
        }
        if matched.is_none() {
            if let Some(rg) = &region {
                matched = find_likely(&format!("{lookup_lang}-{rg}"));
            }
        }
        if matched.is_none() {
            matched = find_likely(lookup_lang);
        }
        if matched.is_none() {
            if let Some(sc) = &script {
                matched = find_likely(&format!("und-{sc}"));
            }
        }
        if matched.is_none() {
            if let Some(rg) = &region {
                matched = find_likely(&format!("und-{rg}"));
            }
        }
        if matched.is_none() {
            matched = find_likely("und");
        }

        let mut out = Self {
            language: lang,
            script,
            region: self.region.as_deref().map(|r| {
                if r.is_ascii() {
                    r.to_ascii_uppercase()
                } else {
                    r.to_owned()
                }
            }),
            region_m49: self.region_m49.clone(),
            variants: self.variants.clone(),
        };
        if let Some(target) = matched {
            let (m_lang, m_script, m_region, m_m49) = parse_likely_target(target);
            if out.language.is_empty() || out.language == "und" {
                out.language = m_lang;
            }
            if out.script.is_none() {
                out.script = m_script;
            }
            if out.region.is_none() && out.region_m49.is_none() {
                out.region = m_region;
                out.region_m49 = m_m49;
            }
        }
        out
    }

    /// Removes redundant likely script and region subtags per UTS #35.
    pub fn minimize(&self) -> Self {
        let max = self.maximize();
        let candidates = [
            Self {
                language: max.language.clone(),
                ..Self::default()
            },
            Self {
                language: max.language.clone(),
                region: max.region.clone(),
                region_m49: max.region_m49.clone(),
                ..Self::default()
            },
            Self {
                language: max.language.clone(),
                script: max.script.clone(),
                ..Self::default()
            },
        ];
        for mut cand in candidates {
            if cand.maximize().same_core(&max) {
                cand.variants = self.variants.clone();
                return cand;
            }
        }
        let mut out = max;
        out.variants = self.variants.clone();
        out
    }

    /// Returns the layout direction of `self` using its explicit or CLDR likely script.
    pub fn script_direction(&self) -> Direction {
        let sc = self.script.clone().or_else(|| self.maximize().script);
        sc.as_deref()
            .and_then(by_script)
            .map_or(Direction::Ltr, |s| s.direction)
    }

    /// Reports whether `self` is written right-to-left.
    pub fn is_rtl(&self) -> bool {
        self.script_direction() == Direction::Rtl
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Tag {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Tag {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = <String as serde::Deserialize>::deserialize(deserializer)?;
        parse_bcp47(&text).map_err(serde::de::Error::custom)
    }
}

impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut wrote = false;
        let mut write_part = |s: &str| -> fmt::Result {
            if wrote {
                f.write_str("-")?;
            }
            f.write_str(s)?;
            wrote = true;
            Ok(())
        };
        if !self.language.is_empty() {
            let lang = if self.language.is_ascii() {
                self.language.to_ascii_lowercase()
            } else {
                self.language.clone()
            };
            write_part(&lang)?;
        }
        if let Some(sc) = &self.script {
            if sc.len() == 4 {
                write_part(&title_case_ascii(sc))?;
            } else {
                write_part(sc)?;
            }
        }
        if let Some(r) = &self.region {
            let rg = if r.is_ascii() {
                r.to_ascii_uppercase()
            } else {
                r.clone()
            };
            write_part(&rg)?;
        } else if let Some(m49) = &self.region_m49 {
            write_part(m49)?;
        }
        for v in &self.variants {
            if !v.is_empty() {
                let lv = if v.is_ascii() {
                    v.to_ascii_lowercase()
                } else {
                    v.clone()
                };
                write_part(&lv)?;
            }
        }
        Ok(())
    }
}

fn parse_weight(param: &str) -> Option<f64> {
    let (key, raw) = param.trim().split_once('=')?;
    if !key.eq_ignore_ascii_case("q") {
        return None;
    }
    let (whole, fraction) = match raw.split_once('.') {
        Some((w, f)) => (w, f),
        None => (raw, ""),
    };
    if (whole != "0" && whole != "1") || fraction.len() > 3 {
        return None;
    }
    for b in fraction.bytes() {
        if !b.is_ascii_digit() || (whole == "1" && b != b'0') {
            return None;
        }
    }
    raw.parse::<f64>().ok()
}

/// Parses an HTTP `Accept-Language` header (RFC 9110) into weighted entries sorted by
/// descending quality, preserving header order on ties.
pub fn parse_accept_language(header: &str) -> Vec<WeightedTag> {
    if header.trim().is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for item in header.split(',') {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        let (tag_part, quality) = match item.split_once(';') {
            Some((left, right)) => {
                let Some(q) = parse_weight(right) else {
                    continue;
                };
                (left.trim(), q)
            }
            None => (item, 1.0),
        };
        if tag_part.is_empty() {
            continue;
        }
        if tag_part == "*" {
            out.push(WeightedTag {
                tag: None,
                quality,
                wildcard: true,
            });
            continue;
        }
        if let Ok(parsed) = parse_bcp47(tag_part) {
            out.push(WeightedTag {
                tag: Some(parsed),
                quality,
                wildcard: false,
            });
        }
    }
    out.sort_by(|a, b| b.quality.partial_cmp(&a.quality).unwrap_or(Ordering::Equal));
    out
}

fn range_specificity(p: &WeightedTag, supported: &Tag) -> i32 {
    if p.wildcard {
        return 0;
    }
    let Some(t) = &p.tag else {
        return -1;
    };
    if t.language != supported.language
        || t.script
            .as_ref()
            .is_some_and(|s| supported.script.as_ref() != Some(s))
        || t.region
            .as_ref()
            .is_some_and(|r| supported.region.as_ref() != Some(r))
        || t.region_m49
            .as_ref()
            .is_some_and(|m| supported.region_m49.as_ref() != Some(m))
        || t.variants.len() > supported.variants.len()
        || t.variants != supported.variants[..t.variants.len()]
    {
        return -1;
    }
    let mut n = 1 + t.variants.len() as i32;
    if t.script.is_some() {
        n += 1;
    }
    if t.region.is_some() || t.region_m49.is_some() {
        n += 1;
    }
    n
}

/// Negotiates the best matching [`Tag`] from `supported` against an HTTP `Accept-Language`
/// header using BCP 47 + CLDR likely-subtags matching.
pub fn match_accept_language(header: &str, supported: &[Tag]) -> Option<Tag> {
    if supported.is_empty() {
        return None;
    }
    let mut prefs = parse_accept_language(header);
    if prefs.is_empty() {
        return None;
    }
    for p in &mut prefs {
        if let Some(t) = &mut p.tag {
            t.language = canonical_language(&t.language).to_owned();
        }
    }

    struct SupEntry<'a> {
        raw: &'a Tag,
        canon: String,
        max: Tag,
    }

    let has_exclusions = prefs.last().is_some_and(|p| p.quality == 0.0);
    let mut sups: Vec<SupEntry<'_>> = Vec::with_capacity(supported.len());
    for s in supported {
        let mut normalized = s.clone();
        let lower_lang = if s.language.is_ascii() {
            s.language.to_ascii_lowercase()
        } else {
            s.language.clone()
        };
        normalized.language = canonical_language(&lower_lang).to_owned();
        let maximized = normalized.maximize();
        if has_exclusions {
            let mut m = maximized.clone();
            if normalized.language == "und" {
                m.language = normalized.language.clone();
            }
            let (mut allow, mut deny) = (-1, -1);
            for p in &prefs {
                let spec = range_specificity(p, &m);
                if p.quality == 0.0 {
                    deny = deny.max(spec);
                } else {
                    allow = allow.max(spec);
                }
            }
            if deny >= 0 && deny >= allow {
                continue;
            }
        }
        sups.push(SupEntry {
            raw: s,
            canon: normalized.to_string(),
            max: maximized,
        });
    }
    if sups.is_empty() {
        return None;
    }

    for p in &prefs {
        if p.quality <= 0.0 {
            continue;
        }
        if p.wildcard {
            return Some(sups[0].raw.clone());
        }
        let Some(p_tag) = &p.tag else {
            continue;
        };
        let p_canon = p_tag.to_string();
        let p_max = p_tag.maximize();

        if let Some(s) = sups.iter().find(|s| s.canon == p_canon) {
            return Some(s.raw.clone());
        }
        if let Some(s) = sups.iter().find(|s| s.max.same_core(&p_max)) {
            return Some(s.raw.clone());
        }
        if let Some(s) = sups
            .iter()
            .find(|s| s.max.language == p_max.language && s.max.script == p_max.script)
        {
            return Some(s.raw.clone());
        }
        if let Some(s) = sups.iter().find(|s| s.max.language == p_max.language) {
            return Some(s.raw.clone());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_helpers_and_tags() {
        assert_eq!(all_languages().len(), 7989);
        assert_eq!(all_scripts().len(), 226);
        assert!(by_script("Arab").unwrap().is_rtl());
        assert!(!by_script("Latn").unwrap().is_rtl());
        let tag = parse_bcp47("PT_br").unwrap();
        assert!(tag.is_valid());
        assert!(!tag.is_rtl());
        assert!(parse_bcp47("ar").unwrap().is_rtl());
        assert!(!parse_bcp47("ar-Latn").unwrap().is_rtl());
        let weighted = parse_accept_language("pt-BR;q=0.9, en;q=1, invalid");
        assert_eq!(weighted.len(), 2);
        assert_eq!(weighted[0].tag.as_ref().unwrap().to_string(), "en");
        assert_eq!(weighted[1].tag.as_ref().unwrap().to_string(), "pt-BR");
    }
}
