//! Localized CLDR display names for countries, regions, currencies and timezones.
//!
//! Locale tags use BCP 47 fallback, and country names also expose CLDR short forms.

use crate::generated_names::{
    ALIASES, COUNTRIES, CURRENCIES, GROUPS, LANGUAGES, LOCALES, NATIVE_COUNTRIES, NATIVE_LANGUAGES,
    PARENTS, REGIONS, SCRIPTS, SYMBOLS, TIMEZONE_CITIES,
};
use crate::locale;
use crate::timezone;

/// Localized country display name and optional CLDR short form.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Entry {
    /// Full localized CLDR display name.
    pub name: &'static str,
    /// Optional CLDR short display form (such as `"US"` or `"UK"`).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub short: Option<&'static str>,
}

pub(crate) struct NameRow {
    pub(crate) locale: &'static str,
    pub(crate) key: &'static str,
    pub(crate) name: &'static str,
    pub(crate) short: &'static str,
}
pub(crate) struct Pair {
    pub(crate) key: &'static str,
    pub(crate) value: &'static str,
}

fn pair<'a>(rows: &'a [Pair], key: &str) -> Option<&'a str> {
    rows.binary_search_by_key(&key, |row| row.key)
        .ok()
        .map(|i| rows[i].value)
}

fn find(rows: &[NameRow], locale: &str, key: &str) -> Option<Entry> {
    rows.binary_search_by(|row| (row.locale, row.key).cmp(&(locale, key)))
        .ok()
        .map(|i| {
            let row = &rows[i];
            Entry {
                name: row.name,
                short: (!row.short.is_empty()).then_some(row.short),
            }
        })
}

fn chain(tag: &str) -> Vec<String> {
    let raw = tag.trim().replace('_', "-");
    if raw.is_empty() {
        return vec![];
    }
    let mut parts = raw.split('-');
    let Some(lang_raw) = parts.next() else {
        return vec![];
    };
    if lang_raw.is_empty() || !lang_raw.bytes().all(|b| b.is_ascii_alphabetic()) {
        return vec![];
    }
    let lang = pair(ALIASES, &lang_raw.to_ascii_lowercase())
        .unwrap_or(&lang_raw.to_ascii_lowercase())
        .to_owned();
    let mut script = None;
    let mut region = None;
    for p in parts {
        if p.len() == 1 {
            break;
        }
        if script.is_none() && p.len() == 4 && p.bytes().all(|b| b.is_ascii_alphabetic()) {
            let mut s = p.to_ascii_lowercase();
            s[..1].make_ascii_uppercase();
            script = Some(s);
        } else if region.is_none()
            && ((p.len() == 2 && p.bytes().all(|b| b.is_ascii_alphabetic()))
                || (p.len() == 3 && p.bytes().all(|b| b.is_ascii_digit())))
        {
            region = Some(p.to_ascii_uppercase());
        }
    }
    let mut out = Vec::new();
    let mut add = |s: String| {
        if !out.contains(&s) {
            out.push(s);
        }
    };
    if let (Some(s), Some(r)) = (&script, &region) {
        let full = format!("{lang}-{s}-{r}");
        add(full.clone());
        if let Some(p) = pair(PARENTS, &full) {
            add(p.to_owned());
        }
    }
    if let Some(s) = &script {
        let v = format!("{lang}-{s}");
        add(v.clone());
        if let Some(p) = pair(PARENTS, &v) {
            add(p.to_owned());
        }
        if lang == "zh" && s == "Hans" {
            add(lang.clone());
        }
    }
    if let Some(r) = &region {
        let v = format!("{lang}-{r}");
        add(v.clone());
        if let Some(p) = pair(PARENTS, &v) {
            add(p.to_owned());
        }
        if lang == "zh" && script.is_none() && ["TW", "HK", "MO"].contains(&r.as_str()) {
            add("zh-Hant".into());
        }
    }
    if let Some(p) = pair(PARENTS, &lang) {
        add(p.to_owned());
    }
    add(lang);
    out
}

fn lookup(rows: &[NameRow], key: &str, locale: &str) -> Option<Entry> {
    if let Some(v) = find(rows, locale, key) {
        return Some(v);
    }
    chain(locale).iter().find_map(|loc| find(rows, loc, key))
}

fn normalize_code(s: &str) -> String {
    s.trim().to_ascii_uppercase()
}

/// Returns the supported CLDR locale tags bundled with the crate.
pub fn supported_locales() -> &'static [&'static str] {
    LOCALES
}
/// Returns a localized country name and its optional short form.
pub fn country_entry(code: &str, locale: &str) -> Option<Entry> {
    lookup(COUNTRIES, &normalize_code(code), locale)
}
/// Returns the localized country display name.
pub fn country(code: &str, locale: &str) -> Option<&'static str> {
    country_entry(code, locale).map(|e| e.name)
}
/// Returns the localized short country name, or its primary name when no short form exists.
pub fn country_short(code: &str, locale: &str) -> Option<&'static str> {
    country_entry(code, locale).map(|e| e.short.unwrap_or(e.name))
}
/// Returns a localized UN M.49 region name.
pub fn region(code: &str, locale: &str) -> Option<&'static str> {
    lookup(REGIONS, code.trim(), locale).map(|e| e.name)
}
/// Returns a localized display name for a geopolitical or economic group code.
pub fn group(code: &str, locale: &str) -> Option<&'static str> {
    lookup(GROUPS, &normalize_code(code), locale).map(|e| e.name)
}
/// Returns a localized ISO 4217 currency name.
pub fn currency(code: &str, locale: &str) -> Option<&'static str> {
    lookup(CURRENCIES, &normalize_code(code), locale).map(|e| e.name)
}
/// Returns a localized currency symbol when CLDR defines one.
pub fn currency_symbol(code: &str, locale: &str) -> Option<&'static str> {
    lookup(SYMBOLS, &normalize_code(code), locale).map(|e| e.name)
}
/// Returns a localized CLDR display name for an ISO 639 language code (resolving aliases).
pub fn language(code: &str, locale: &str) -> Option<&'static str> {
    if let Some(e) = lookup(LANGUAGES, code, locale) {
        return Some(e.name);
    }
    let lang = locale::by_language(code)?;
    if lang.code != code {
        return lookup(LANGUAGES, lang.code, locale).map(|e| e.name);
    }
    None
}
/// Returns a localized CLDR display name for an ISO 15924 script code.
pub fn script(code: &str, locale: &str) -> Option<&'static str> {
    if let Some(e) = lookup(SCRIPTS, code, locale) {
        return Some(e.name);
    }
    let trimmed = code.trim();
    if trimmed.is_empty() || !trimmed.is_ascii() {
        return None;
    }
    let mut norm = trimmed.to_ascii_lowercase();
    norm[..1].make_ascii_uppercase();
    if norm != code {
        return lookup(SCRIPTS, &norm, locale).map(|e| e.name);
    }
    None
}
/// Returns a localized timezone exemplar city, deriving it from the canonical ID when omitted by CLDR.
pub fn timezone_city(id: &str, locale: &str) -> Option<String> {
    let canonical = timezone::canonical(id)?;
    lookup(TIMEZONE_CITIES, id.trim(), locale)
        .or_else(|| lookup(TIMEZONE_CITIES, canonical, locale))
        .map(|e| e.name.to_owned())
        .or_else(|| {
            if !chain(locale)
                .iter()
                .any(|l| LOCALES.binary_search(&l.as_str()).is_ok())
            {
                return None;
            }
            let city = canonical.rsplit('/').next()?;
            Some(city.replace('_', " "))
        })
}
/// Returns the CLDR native endonym for a country.
pub fn native_country(code: &str) -> Option<&'static str> {
    let key = normalize_code(code);
    pair(NATIVE_COUNTRIES, &key).or_else(|| pair(NATIVE_COUNTRIES, &key.to_ascii_lowercase()))
}
/// Returns the CLDR native endonym for an ISO 639 language code (resolving aliases).
pub fn native_language(code: &str) -> Option<&'static str> {
    if let Some(name) = pair(NATIVE_LANGUAGES, code) {
        return Some(name);
    }
    let lang = locale::by_language(code)?;
    if lang.code != code {
        return pair(NATIVE_LANGUAGES, lang.code);
    }
    None
}
