//! Ranked, typo-tolerant offline search across countries, currencies, and IANA timezones.
//!
//! Exact identifiers, symbols, flags, TLDs, and calling codes take precedence over text
//! queries. Text matches search English names, aliases, native endonyms, and all bundled
//! CLDR locales, ranked by exact label, prefix, word prefix, substring, and one-edit typo
//! (including adjacent transpositions for queries of at least four Unicode scalar values).

use crate::country::{self, Country};
use crate::currency::{self, Currency};
use crate::fold::{cmp_ascii_upper, rune_mask, words};
use crate::generated::{COUNTRIES, CURRENCIES, SUBDIVISIONS};
use crate::generated_groups::GROUPS;
use crate::generated_locales::{LANGUAGES, SCRIPTS};
use crate::generated_search::{
    COUNTRY_BY_CALLING_CODE, COUNTRY_BY_FIFA, COUNTRY_BY_IOC, COUNTRY_BY_TLD, COUNTRY_LABEL_RANGES,
    COUNTRY_LABELS, CURRENCY_BY_SYMBOL, CURRENCY_BY_SYMBOL_LOWER, CURRENCY_LABEL_RANGES,
    CURRENCY_LABELS, GROUP_LABEL_RANGES, GROUP_LABELS, LANGUAGE_LABEL_RANGES, LANGUAGE_LABELS,
    SCRIPT_LABEL_RANGES, SCRIPT_LABELS, SUBDIVISION_COUNTRY_RANGES, SUBDIVISION_LABEL_RANGES,
    SUBDIVISION_LABELS, TIMEZONE_COUNTRY_INDICES, TIMEZONE_LABEL_RANGES, TIMEZONE_LABELS,
};
use crate::generated_timezones::ZONES;
use crate::group::{self, Group};
use crate::locale::{self, Language, Script};
use crate::subdivision::{self, Subdivision};
use crate::timezone::{self, Zone};

const NO_MATCH: u8 = 5;

fn cmp_ascii_lower(table_lower: &str, input: &str) -> std::cmp::Ordering {
    let mut a = table_lower.bytes();
    let mut b = input.bytes();
    loop {
        match (a.next(), b.next()) {
            (Some(x), Some(y)) => {
                let ord = x.cmp(&y.to_ascii_lowercase());
                if ord != std::cmp::Ordering::Equal {
                    return ord;
                }
            }
            (None, None) => return std::cmp::Ordering::Equal,
            (None, Some(_)) => return std::cmp::Ordering::Less,
            (Some(_), None) => return std::cmp::Ordering::Greater,
        }
    }
}

fn by_ascii_upper(table: &[(&str, usize)], key: &str) -> Option<usize> {
    if key.is_empty() || !key.is_ascii() {
        return None;
    }
    let pos = table
        .binary_search_by(|(entry, _)| cmp_ascii_upper(entry, key))
        .ok()?;
    Some(table[pos].1)
}

fn by_tld(tld: &str) -> Option<&'static Country> {
    if tld.is_empty() || !tld.is_ascii() {
        return None;
    }
    let pos = COUNTRY_BY_TLD
        .binary_search_by(|(entry, _)| cmp_ascii_lower(entry, tld))
        .ok()?;
    COUNTRIES.get(COUNTRY_BY_TLD[pos].1)
}

fn exact_countries(s: &str) -> Option<Vec<&'static Country>> {
    if s.starts_with('.') {
        return by_tld(s).map(|c| vec![c]);
    }
    match s.len() {
        2 => country::by_alpha2(s).map(|c| vec![c]),
        3 => {
            if s.as_bytes()[0].is_ascii_digit() {
                return country::by_numeric(s).map(|c| vec![c]);
            }
            let mut matches: Vec<&'static Country> = Vec::new();
            let mut extras: Vec<&'static Country> = Vec::new();
            if let Some(c) = country::by_alpha3(s) {
                matches.push(c);
            }
            for table in [COUNTRY_BY_IOC, COUNTRY_BY_FIFA] {
                if let Some(idx) = by_ascii_upper(table, s) {
                    let c = &COUNTRIES[idx];
                    if matches.first().is_some_and(|m| m.alpha2 == c.alpha2) {
                        continue;
                    }
                    if extras.iter().any(|e| e.alpha2 == c.alpha2) {
                        continue;
                    }
                    extras.push(c);
                }
            }
            if extras.len() > 1 {
                extras.sort_unstable_by_key(|c| c.alpha2);
            }
            matches.extend(extras);
            if matches.is_empty() {
                None
            } else {
                Some(matches)
            }
        }
        8 => {
            let mut chars = s.chars();
            let (Some(a), Some(b), None) = (chars.next(), chars.next(), chars.next()) else {
                return None;
            };
            const REG_A: u32 = '🇦' as u32;
            let (a, b) = (a as u32, b as u32);
            if (REG_A..REG_A + 26).contains(&a) && (REG_A..REG_A + 26).contains(&b) {
                let bytes = [(b'A' + (a - REG_A) as u8), (b'A' + (b - REG_A) as u8)];
                if let Ok(code) = std::str::from_utf8(&bytes) {
                    return country::by_alpha2(code).map(|c| vec![c]);
                }
            }
            None
        }
        _ => None,
    }
}

/// Searches countries by exact identifier (ISO alpha-2/alpha-3/numeric, IOC, FIFA,
/// `.ccTLD`, flag emoji, or `+calling` code) or ranked multilingual text.
///
/// Exact identifiers take precedence over text. Ties sort by `alpha2` code.
/// Empty or unmatched queries return an empty `Vec`.
pub fn countries(query: &str) -> Vec<&'static Country> {
    let raw = query.trim();
    if raw.is_empty() {
        return Vec::new();
    }
    if let Some(code) = raw.strip_prefix('+') {
        return match COUNTRY_BY_CALLING_CODE.binary_search_by_key(&code, |(k, _)| *k) {
            Ok(pos) => COUNTRY_BY_CALLING_CODE[pos]
                .1
                .iter()
                .map(|&idx| &COUNTRIES[idx])
                .collect(),
            Err(_) => Vec::new(),
        };
    }
    if let Some(matches) = exact_countries(raw) {
        return matches;
    }
    let q = words(raw);
    if q.is_empty() {
        return Vec::new();
    }
    let matcher = Matcher::new(&q);
    let mut hits: Vec<(u8, usize)> = Vec::new();
    for (idx, &(start, end)) in COUNTRY_LABEL_RANGES.iter().enumerate() {
        let best = matcher.best(&COUNTRY_LABELS[start as usize..end as usize]);
        if best < NO_MATCH {
            hits.push((best, idx));
        }
    }
    hits.sort_unstable();
    hits.into_iter().map(|(_, idx)| &COUNTRIES[idx]).collect()
}

/// Searches ISO 4217 currencies by exact code, 3-digit numeric code, currency symbol
/// (exact case first, then Unicode lowercase, ordered by country adoption count
/// descending then code), or ranked multilingual text.
///
/// Text ties prefer active currencies (used by at least one country), then sort by code.
/// Empty or unmatched queries return an empty `Vec`.
pub fn currencies(query: &str) -> Vec<&'static Currency> {
    let raw = query.trim();
    if raw.is_empty() {
        return Vec::new();
    }
    if raw.len() == 3 {
        if raw.as_bytes()[0].is_ascii_digit() {
            if let Some(c) = currency::by_numeric(raw) {
                return vec![c];
            }
        } else if let Some(c) = currency::by_code(raw) {
            return vec![c];
        }
    }
    if let Ok(pos) = CURRENCY_BY_SYMBOL.binary_search_by_key(&raw, |(k, _)| *k) {
        return CURRENCY_BY_SYMBOL[pos]
            .1
            .iter()
            .map(|&idx| &CURRENCIES[idx])
            .collect();
    }
    let lower = raw.to_lowercase();
    if let Ok(pos) = CURRENCY_BY_SYMBOL_LOWER.binary_search_by_key(&lower.as_str(), |(k, _)| *k) {
        return CURRENCY_BY_SYMBOL_LOWER[pos]
            .1
            .iter()
            .map(|&idx| &CURRENCIES[idx])
            .collect();
    }
    let q = words(raw);
    if q.is_empty() {
        return Vec::new();
    }
    let matcher = Matcher::new(&q);
    let mut hits: Vec<(u8, bool, usize)> = Vec::new();
    for (idx, &(start, end)) in CURRENCY_LABEL_RANGES.iter().enumerate() {
        let best = matcher.best(&CURRENCY_LABELS[start as usize..end as usize]);
        if best < NO_MATCH {
            let inactive = CURRENCIES[idx].countries.is_empty();
            hits.push((best, inactive, idx));
        }
    }
    hits.sort_unstable();
    hits.into_iter()
        .map(|(_, _, idx)| &CURRENCIES[idx])
        .collect()
}

/// Searches canonical IANA timezones by exact ID or legacy alias, or ranked text across
/// zone IDs, legacy aliases, comments, localized CLDR exemplar cities, and (at secondary
/// priority) localized country names.
///
/// Ties sort by canonical timezone ID. Empty or unmatched queries return an empty `Vec`.
pub fn timezones(query: &str) -> Vec<&'static Zone> {
    let raw = query.trim();
    if raw.is_empty() {
        return Vec::new();
    }
    if let Some(z) = timezone::resolve(raw) {
        return vec![z];
    }
    let q = words(raw);
    if q.is_empty() {
        return Vec::new();
    }
    let matcher = Matcher::new(&q);
    let mut hits: Vec<(u8, &'static str, usize)> = Vec::new();
    for (idx, &(start, end)) in TIMEZONE_LABEL_RANGES.iter().enumerate() {
        let mut best = matcher.best(&TIMEZONE_LABELS[start as usize..end as usize]);
        if best == NO_MATCH {
            let mut secondary = NO_MATCH;
            for &country_idx in TIMEZONE_COUNTRY_INDICES[idx] {
                let (cs, ce) = COUNTRY_LABEL_RANGES[country_idx];
                secondary = secondary.min(matcher.best(&COUNTRY_LABELS[cs as usize..ce as usize]));
                if secondary == 0 {
                    break;
                }
            }
            best = NO_MATCH + secondary;
        }
        if best < NO_MATCH * 2 {
            hits.push((best, ZONES[idx].id, idx));
        }
    }
    hits.sort_unstable_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(b.1)));
    hits.into_iter().map(|(_, _, idx)| &ZONES[idx]).collect()
}

/// Searches ISO 639 languages by exact 2- or 3-letter code (including aliases) or ranked
/// multilingual text across English names, native endonyms, and all bundled CLDR locales.
///
/// Ties prefer shorter canonical codes, then sort by code.
pub fn languages(query: &str) -> Vec<&'static Language> {
    let raw = query.trim();
    if raw.is_empty() {
        return Vec::new();
    }
    if raw.len() == 2 || raw.len() == 3 {
        if let Some(l) = locale::by_language(raw) {
            return vec![l];
        }
    }
    let q = words(raw);
    if q.is_empty() {
        return Vec::new();
    }
    let matcher = Matcher::new(&q);
    let mut hits: Vec<(u8, usize, usize)> = Vec::new();
    for (idx, &(start, end)) in LANGUAGE_LABEL_RANGES.iter().enumerate() {
        let best = matcher.best(&LANGUAGE_LABELS[start as usize..end as usize]);
        if best < NO_MATCH {
            hits.push((best, LANGUAGES[idx].code.len(), idx));
        }
    }
    hits.sort_unstable();
    hits.into_iter()
        .map(|(_, _, idx)| &LANGUAGES[idx])
        .collect()
}

/// Searches ISO 15924 scripts by exact 4-letter code or ranked multilingual text across
/// English names and all bundled CLDR locales. Ties sort by code.
pub fn scripts(query: &str) -> Vec<&'static Script> {
    let raw = query.trim();
    if raw.is_empty() {
        return Vec::new();
    }
    if raw.len() == 4 {
        if let Some(sc) = locale::by_script(raw) {
            return vec![sc];
        }
    }
    let q = words(raw);
    if q.is_empty() {
        return Vec::new();
    }
    let matcher = Matcher::new(&q);
    let mut hits: Vec<(u8, usize)> = Vec::new();
    for (idx, &(start, end)) in SCRIPT_LABEL_RANGES.iter().enumerate() {
        let best = matcher.best(&SCRIPT_LABELS[start as usize..end as usize]);
        if best < NO_MATCH {
            hits.push((best, idx));
        }
    }
    hits.sort_unstable();
    hits.into_iter().map(|(_, idx)| &SCRIPTS[idx]).collect()
}

/// Searches geopolitical and economic groups by exact code or ranked multilingual text
/// across codes, English names, categories, and localized CLDR/Wikidata names.
/// Ties sort by code.
pub fn groups(query: &str) -> Vec<&'static Group> {
    let raw = query.trim();
    if raw.is_empty() {
        return Vec::new();
    }
    if let Some(g) = group::by_code(raw) {
        return vec![g];
    }
    let q = words(raw);
    if q.is_empty() {
        return Vec::new();
    }
    let matcher = Matcher::new(&q);
    let mut hits: Vec<(u8, usize)> = Vec::new();
    for (idx, &(start, end)) in GROUP_LABEL_RANGES.iter().enumerate() {
        let best = matcher.best(&GROUP_LABELS[start as usize..end as usize]);
        if best < NO_MATCH {
            hits.push((best, idx));
        }
    }
    hits.sort_unstable();
    hits.into_iter().map(|(_, idx)| &GROUPS[idx]).collect()
}

/// Searches ISO 3166-2 subdivisions by exact code, optional country-filtered local
/// suffix (e.g. `"CA"` with `&["US"]`), or ranked text across ISO 3166-2 names and
/// Google `libaddressinput` native/Latin subdivision names. Ties sort by code.
pub fn subdivisions(query: &str, countries: &[&str]) -> Vec<&'static Subdivision> {
    let raw = query.trim();
    if raw.is_empty() {
        return Vec::new();
    }

    let mut filter: Vec<&'static str> = Vec::new();
    if !countries.is_empty() {
        for &c in countries {
            if let Some(entry) = country::by_alpha2(c) {
                if !filter.contains(&entry.alpha2) {
                    filter.push(entry.alpha2);
                }
            }
        }
        if filter.is_empty() {
            return Vec::new();
        }
    }

    if let Some(sub) = subdivision::by_code(raw) {
        if filter.is_empty() || filter.contains(&sub.country) {
            return vec![sub];
        }
        return Vec::new();
    }

    if !filter.is_empty() && !raw.contains('-') && raw.is_ascii() {
        let upper = raw.to_ascii_uppercase();
        let mut exact: Vec<&'static Subdivision> = Vec::new();
        for &cc in &filter {
            let candidate = format!("{cc}-{upper}");
            if let Some(sub) = subdivision::by_code(&candidate) {
                exact.push(sub);
            }
        }
        if !exact.is_empty() {
            exact.sort_unstable_by(|a, b| a.code.cmp(b.code));
            return exact;
        }
    }

    let q = words(raw);
    if q.is_empty() {
        return Vec::new();
    }
    let matcher = Matcher::new(&q);
    let mut hits: Vec<(u8, usize)> = Vec::new();
    if filter.is_empty() {
        for (idx, &(start, end)) in SUBDIVISION_LABEL_RANGES.iter().enumerate() {
            let best = matcher.best(&SUBDIVISION_LABELS[start as usize..end as usize]);
            if best < NO_MATCH {
                hits.push((best, idx));
            }
        }
    } else {
        for &cc in &filter {
            if let Ok(pos) = SUBDIVISION_COUNTRY_RANGES.binary_search_by_key(&cc, |&(k, _)| k) {
                let (c_start, c_end) = SUBDIVISION_COUNTRY_RANGES[pos].1;
                for (offset, &(start, end)) in
                    SUBDIVISION_LABEL_RANGES[c_start..c_end].iter().enumerate()
                {
                    let best = matcher.best(&SUBDIVISION_LABELS[start as usize..end as usize]);
                    if best < NO_MATCH {
                        hits.push((best, c_start + offset));
                    }
                }
            }
        }
    }
    hits.sort_unstable();
    hits.into_iter()
        .map(|(_, idx)| &SUBDIVISIONS[idx])
        .collect()
}

struct Matcher<'a> {
    q: &'a str,
    word: String,
    length: usize,
    mask: u64,
}

impl<'a> Matcher<'a> {
    fn new(q: &'a str) -> Self {
        let mut word = String::with_capacity(q.len() + 1);
        word.push(' ');
        word.push_str(q);
        Self {
            q,
            word,
            length: q.chars().count(),
            mask: rune_mask(q),
        }
    }

    fn best(&self, labels: &[(u64, &str)]) -> u8 {
        let mut best = NO_MATCH;
        for &(l_mask, text) in labels {
            let missing = self.mask & !l_mask;
            if missing != 0 && (self.length < 4 || (missing & (missing - 1)) != 0) {
                continue;
            }
            best = best.min(rank(self.q, &self.word, text, self.length));
            if best == 0 {
                break;
            }
        }
        best
    }
}

fn rank(q: &str, word: &str, label: &str, length: usize) -> u8 {
    if label == q {
        0
    } else if label.starts_with(q) {
        1
    } else if length >= 2 && label.contains(word) {
        2
    } else if length >= 3 && label.contains(q) {
        3
    } else if length >= 4 && one_edit(q, label) {
        4
    } else {
        NO_MATCH
    }
}

/// Linear-time single-edit check (substitution, insertion, deletion, or adjacent
/// transposition) over Unicode scalar values, matching Go's `search.oneEdit`.
fn one_edit(mut a: &str, mut b: &str) -> bool {
    if a.len() > b.len() + 4 || b.len() > a.len() + 4 {
        return false;
    }
    while let (Some(x), Some(y)) = (a.chars().next(), b.chars().next()) {
        let i = x.len_utf8();
        let j = y.len_utf8();
        if x != y {
            let a_rest = &a[i..];
            let b_rest = &b[j..];
            if a_rest == b_rest || a_rest == b || a == b_rest {
                return true;
            }
            let (Some(u), Some(v)) = (a_rest.chars().next(), b_rest.chars().next()) else {
                return false;
            };
            let k = u.len_utf8();
            let l = v.len_utf8();
            return x == v && y == u && a_rest[k..] == b_rest[l..];
        }
        a = &a[i..];
        b = &b[j..];
    }
    a.chars().count() + b.chars().count() == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn country_search_precedence_and_ranking() {
        let brn: Vec<&str> = countries("BRN").into_iter().map(|c| c.alpha2).collect();
        assert_eq!(brn, vec!["BN", "BH"]);
        assert_eq!(countries("🇯🇵")[0].alpha2, "JP");
        assert_eq!(countries(".uk")[0].alpha2, "GB");
        assert_eq!(countries("Brazli")[0].alpha2, "BR");
        assert!(countries("+999").is_empty());
        assert!(countries("").is_empty());

        let plus1: Vec<&str> = countries("+1").into_iter().map(|c| c.alpha2).collect();
        assert_eq!(plus1.len(), 25);
        assert!(plus1.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn currency_search_symbols_and_ties() {
        assert_eq!(currencies("r$")[0].code, "BRL");
        assert_eq!(currencies("$")[0].code, "USD");
        assert_eq!(currencies("euor")[0].code, "EUR");
        let bs: Vec<&str> = currencies("Bolivar Soberano")
            .into_iter()
            .map(|c| c.code)
            .collect();
        assert_eq!(bs, vec!["VES", "VED"]);
    }

    #[test]
    fn timezone_search_primary_and_secondary() {
        assert_eq!(timezones("Asia/Calcutta")[0].id, "Asia/Kolkata");
        assert_eq!(timezones("tokoy")[0].id, "Asia/Tokyo");
        assert_eq!(timezones("サンパウロ")[0].id, "America/Sao_Paulo");
        assert!(
            timezones("Brasil")
                .iter()
                .any(|z| z.id == "America/Sao_Paulo")
        );
    }
}
