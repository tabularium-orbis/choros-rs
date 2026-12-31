//! Zero-dependency ITU-T E.164 phone number parsing, validation, classification,
//! RFC 3966 `tel:` URI handling, and domestic/international formatting sourced
//! from Google libphonenumber's `PhoneNumberMetadata.xml`.

use std::error::Error;
use std::fmt;

use crate::fold::cmp_ascii_upper;
use crate::generated_phone::{
    BY_CALLING_CODE, FORMATS, NATIONAL_PREFIX_RULES, PHONE, SPECIFIC_PATTERNS, TYPE_PATTERNS,
};
use crate::pattern;

/// Error returned when a phone number or `tel:` URI is invalid.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InvalidNumber {
    _private: (),
}

impl fmt::Display for InvalidNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("phone: invalid phone number")
    }
}

impl Error for InvalidNumber {}

const fn invalid_number() -> InvalidNumber {
    InvalidNumber { _private: () }
}

/// Classification of a telephone number using Google libphonenumber metadata.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum Type {
    /// Unclassified or non-matching number.
    #[default]
    #[cfg_attr(feature = "serde", serde(rename = ""))]
    Unknown,
    /// Geographic fixed-line number.
    FixedLine,
    /// Mobile number.
    Mobile,
    /// Number matching both fixed-line and mobile patterns (such as US/CA).
    FixedOrMobile,
    /// Toll-free number.
    TollFree,
    /// Premium-rate number.
    PremiumRate,
    /// Shared-cost number.
    SharedCost,
    /// Voice-over-IP number.
    Voip,
    /// Personal number.
    PersonalNumber,
    /// Pager number.
    Pager,
    /// Universal Access Number.
    Uan,
    /// Voicemail access number.
    Voicemail,
}

impl Type {
    /// Returns the wire name (`""` for [`Type::Unknown`], `"mobile"`, `"fixed_line"`, etc.).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "",
            Self::FixedLine => "fixed_line",
            Self::Mobile => "mobile",
            Self::FixedOrMobile => "fixed_or_mobile",
            Self::TollFree => "toll_free",
            Self::PremiumRate => "premium_rate",
            Self::SharedCost => "shared_cost",
            Self::Voip => "voip",
            Self::PersonalNumber => "personal_number",
            Self::Pager => "pager",
            Self::Uan => "uan",
            Self::Voicemail => "voicemail",
        }
    }
}

#[cfg(feature = "serde")]
impl Type {
    fn is_unknown(&self) -> bool {
        *self == Self::Unknown
    }
}

/// Country-level dialing rules and validation metadata from `libphonenumber`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Metadata {
    /// ISO 3166-1 alpha-2 country code.
    pub country: &'static str,
    /// ITU-T E.164 calling code digits without `+`.
    pub calling_code: &'static str,
    /// Whether this territory is the main country for a shared calling code.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "std::ops::Not::not"))]
    pub main_country: bool,
    /// Preferred international dialing prefix (IDD), when numeric.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub international_prefix: Option<&'static str>,
    /// Domestic trunk prefix, when present.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub national_prefix: Option<&'static str>,
    /// Disambiguating leading-digits pattern for shared calling codes.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub leading_digits: Option<&'static str>,
    /// General national number regular expression.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "str::is_empty"))]
    pub national_pattern: &'static str,
    /// Valid national significant number digit lengths.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "<[_]>::is_empty"))]
    pub national_lengths: &'static [u8],
    /// Representative valid national number.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub example_number: Option<&'static str>,
}

/// A validated, parsed ITU-T E.164 telephone number.
#[derive(Clone, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Number {
    /// Resolved ISO 3166-1 alpha-2 country code.
    pub country: &'static str,
    /// Calling code digits without `+`.
    pub calling_code: &'static str,
    /// National significant number digits.
    pub national: String,
    /// Canonical E.164 representation (such as `"+5511961234567"`).
    pub e164: String,
    /// Classified number type.
    #[cfg_attr(
        feature = "serde",
        serde(rename = "type", skip_serializing_if = "Type::is_unknown")
    )]
    pub number_type: Type,
}

impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.e164)
    }
}

impl Number {
    /// Formats this number using its country's domestic numbering format.
    pub fn format_national(&self) -> String {
        format_national(self.country, &self.national).unwrap_or_else(|| self.national.clone())
    }

    /// Formats this number using its country's international display format.
    pub fn format_international(&self) -> String {
        format_international(self.country, &self.national).unwrap_or_else(|| self.e164.clone())
    }

    /// Formats this number as an RFC 3966 global `tel:` URI.
    pub fn rfc3966(&self, extension: &str) -> Option<String> {
        format_rfc3966(&self.e164, extension)
    }
}

pub(crate) struct NationalPrefixRule {
    pub pattern: &'static str,
    pub transform: &'static str,
}

pub(crate) struct TypePatterns {
    pub fixed_line: &'static str,
    pub mobile: &'static str,
    pub toll_free: &'static str,
    pub premium_rate: &'static str,
    pub shared_cost: &'static str,
    pub voip: &'static str,
    pub personal_number: &'static str,
    pub pager: &'static str,
    pub uan: &'static str,
    pub voicemail: &'static str,
}

pub(crate) struct FormatRule {
    pub pattern: &'static str,
    pub format: &'static str,
    pub intl_format: &'static str,
    pub leading_digits: &'static str,
    pub np_rule: &'static str,
}

const MAX_EXTENSION_DIGITS: usize = 20;
const EXTENSION_MARKERS: [&str; 5] = [";ext=", "extension", "ext.", "ext", "x"];

/// Returns all country phone metadata sorted by country code.
pub fn all() -> &'static [Metadata] {
    PHONE
}

fn find_country_index(country: &str) -> Option<usize> {
    let code = country.trim();
    if code.is_empty() || !code.is_ascii() {
        return None;
    }
    PHONE
        .binary_search_by(|m| cmp_ascii_upper(m.country, code))
        .ok()
}

/// Finds `libphonenumber` dialing metadata for `country`.
pub fn by_country(country: &str) -> Option<&'static Metadata> {
    PHONE.get(find_country_index(country)?)
}

fn countries_for_calling_code(cc: &str) -> &'static [usize] {
    match BY_CALLING_CODE.binary_search_by_key(&cc, |&(k, _)| k) {
        Ok(pos) => BY_CALLING_CODE[pos].1,
        Err(_) => &[],
    }
}

fn valid_e164_length(digits: usize) -> bool {
    (4..=15).contains(&digits)
}

fn extract_digits(s: &str) -> Option<String> {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'0'..=b'9' => out.push(b as char),
            b' ' | b'\t' | b'-' | b'.' | b'(' | b')' => {}
            _ => return None,
        }
    }
    Some(out)
}

fn match_national(meta: &Metadata, national: &str) -> bool {
    if !meta.national_lengths.is_empty()
        && (national.len() > u8::MAX as usize
            || !meta.national_lengths.contains(&(national.len() as u8)))
    {
        return false;
    }
    if meta.national_pattern.is_empty() {
        return !national.is_empty();
    }
    pattern::match_full(meta.national_pattern, national)
}

fn apply_national_prefix_rule(idx: usize, digits: &str) -> Option<String> {
    let rule = NATIONAL_PREFIX_RULES[idx].as_ref()?;
    let caps = pattern::find_prefix(rule.pattern, digits)?;
    if caps.end == 0 {
        return None;
    }
    let mut out = String::with_capacity(digits.len() + 8);
    if !rule.transform.is_empty() && caps.has_any_group() {
        out.push_str(&caps.expand(rule.transform, digits));
    }
    out.push_str(&digits[caps.end..]);
    Some(out)
}

fn normalize_national_input(idx: usize, national: &str) -> Option<String> {
    let meta = &PHONE[idx];
    let digits = extract_digits(national)?;
    if digits.is_empty() {
        return None;
    }
    if match_national(meta, &digits) {
        return Some(digits);
    }
    if let Some(normalized) = apply_national_prefix_rule(idx, &digits) {
        if match_national(meta, &normalized) {
            return Some(normalized);
        }
    }
    if let Some(np) = meta.national_prefix {
        if let Some(stripped) = digits.strip_prefix(np) {
            if match_national(meta, stripped) {
                return Some(stripped.to_owned());
            }
        }
    }
    None
}

fn classify_digits(idx: usize, digits: &str) -> Type {
    let meta = &PHONE[idx];
    if !match_national(meta, digits) {
        return Type::Unknown;
    }
    let Some(tp) = TYPE_PATTERNS[idx].as_ref() else {
        return Type::Unknown;
    };
    let checks = [
        (Type::PremiumRate, tp.premium_rate),
        (Type::TollFree, tp.toll_free),
        (Type::SharedCost, tp.shared_cost),
        (Type::Voip, tp.voip),
        (Type::PersonalNumber, tp.personal_number),
        (Type::Pager, tp.pager),
        (Type::Uan, tp.uan),
        (Type::Voicemail, tp.voicemail),
    ];
    for (kind, pat) in checks {
        if !pat.is_empty() && pattern::match_full(pat, digits) {
            return kind;
        }
    }
    let is_fixed = !tp.fixed_line.is_empty() && pattern::match_full(tp.fixed_line, digits);
    let is_mobile = !tp.mobile.is_empty() && pattern::match_full(tp.mobile, digits);
    match (is_fixed, is_mobile) {
        (true, true) => Type::FixedOrMobile,
        (true, false) => Type::FixedLine,
        (false, true) => Type::Mobile,
        (false, false) => Type::Unknown,
    }
}

fn match_format_rule(idx: usize, digits: &str) -> Option<(&'static FormatRule, pattern::Captures)> {
    let mut rules = FORMATS[idx];
    if rules.is_empty() {
        let cc_list = countries_for_calling_code(PHONE[idx].calling_code);
        if let Some(&main_idx) = cc_list.first() {
            rules = FORMATS[main_idx];
        }
    }
    for rule in rules {
        if !rule.leading_digits.is_empty() && !pattern::match_prefix(rule.leading_digits, digits) {
            continue;
        }
        if let Some(caps) = pattern::find_full(rule.pattern, digits) {
            return Some((rule, caps));
        }
    }
    None
}

fn first_group_index(tmpl: &str) -> Option<usize> {
    let bytes = tmpl.as_bytes();
    (0..bytes.len().saturating_sub(1))
        .find(|&i| bytes[i] == b'$' && bytes[i + 1].is_ascii_digit() && bytes[i + 1] != b'0')
}

/// Reports whether `national` is a valid national number for `country`,
/// accepting numbers with or without a leading trunk prefix.
pub fn validate_national(country: &str, national: &str) -> bool {
    let Some(idx) = find_country_index(country) else {
        return false;
    };
    normalize_national_input(idx, national).is_some()
}

/// Identifies the [`Type`] of `national` for `country`.
pub fn classify(country: &str, national: &str) -> Type {
    let Some(idx) = find_country_index(country) else {
        return Type::Unknown;
    };
    let Some(digits) = normalize_national_input(idx, national) else {
        return Type::Unknown;
    };
    classify_digits(idx, &digits)
}

/// Formats a valid `national` number for `country` as canonical E.164.
pub fn format_e164(country: &str, national: &str) -> Option<String> {
    let idx = find_country_index(country)?;
    let meta = &PHONE[idx];
    if meta.calling_code.is_empty() {
        return None;
    }
    let digits = normalize_national_input(idx, national)?;
    if !valid_e164_length(meta.calling_code.len() + digits.len()) {
        return None;
    }
    Some(format!("+{}{}", meta.calling_code, digits))
}

/// Formats a valid `national` number for `country` in domestic display format.
pub fn format_national(country: &str, national: &str) -> Option<String> {
    let idx = find_country_index(country)?;
    let meta = &PHONE[idx];
    let digits = normalize_national_input(idx, national)?;
    let np = meta.national_prefix.unwrap_or("");
    let Some((rule, caps)) = match_format_rule(idx, &digits) else {
        return Some(format!("{np}{digits}"));
    };
    if rule.format.is_empty() {
        return Some(format!("{np}{digits}"));
    }
    let mut tmpl = rule.format.to_owned();
    if !rule.np_rule.is_empty() {
        if let Some(pos) = first_group_index(&tmpl) {
            let group_num = &tmpl[pos + 1..pos + 2];
            let expanded = rule
                .np_rule
                .replace("$NP", np)
                .replace("$FG", &format!("${{{group_num}}}"));
            tmpl = format!("{}{}{}", &tmpl[..pos], expanded, &tmpl[pos + 2..]);
        }
    }
    Some(caps.expand(&tmpl, &digits))
}

/// Formats a valid `national` number for `country` in international display format.
pub fn format_international(country: &str, national: &str) -> Option<String> {
    let idx = find_country_index(country)?;
    let meta = &PHONE[idx];
    let digits = normalize_national_input(idx, national)?;
    if !valid_e164_length(meta.calling_code.len() + digits.len()) {
        return None;
    }
    let Some((rule, caps)) = match_format_rule(idx, &digits) else {
        return Some(format!("+{} {}", meta.calling_code, digits));
    };
    if rule.intl_format == "NA" {
        return Some(format!("+{} {}", meta.calling_code, digits));
    }
    let tmpl = if !rule.intl_format.is_empty() {
        rule.intl_format
    } else {
        rule.format
    };
    if tmpl.is_empty() {
        return Some(format!("+{} {}", meta.calling_code, digits));
    }
    Some(format!(
        "+{} {}",
        meta.calling_code,
        caps.expand(tmpl, &digits)
    ))
}

/// Formats the digits to dial from `from` country to `to` country.
pub fn format_dialing(from: &str, to: &str, national: &str) -> Option<String> {
    let from_idx = find_country_index(from)?;
    let to_idx = find_country_index(to)?;
    let from_meta = &PHONE[from_idx];
    let to_meta = &PHONE[to_idx];
    let digits = normalize_national_input(to_idx, national)?;
    if from_meta.country == to_meta.country
        || (!from_meta.calling_code.is_empty() && from_meta.calling_code == to_meta.calling_code)
    {
        return Some(format!(
            "{}{}",
            from_meta.national_prefix.unwrap_or(""),
            digits
        ));
    }
    let idd = from_meta.international_prefix?;
    if idd.is_empty()
        || to_meta.calling_code.is_empty()
        || !valid_e164_length(to_meta.calling_code.len() + digits.len())
    {
        return None;
    }
    Some(format!("{idd}{}{digits}", to_meta.calling_code))
}

/// Reports whether `raw` is a valid international E.164 phone number.
pub fn validate_e164(raw: &str) -> bool {
    parse_e164(raw).is_ok()
}

/// Parses and validates an international E.164 phone number starting with `+`.
pub fn parse_e164(raw: &str) -> Result<Number, InvalidNumber> {
    let mut matches = parse_e164_candidates(raw)?;
    Ok(matches.swap_remove(0))
}

/// Returns plausible territories for an E.164 number in preference order.
pub fn parse_e164_candidates(raw: &str) -> Result<Vec<Number>, InvalidNumber> {
    let s = raw.trim();
    let Some(rest) = s.strip_prefix('+') else {
        return Err(invalid_number());
    };
    let Some(digits) = extract_digits(rest) else {
        return Err(invalid_number());
    };
    if !valid_e164_length(digits.len()) {
        return Err(invalid_number());
    }

    let mut cc = "";
    let mut candidates: &'static [usize] = &[];
    for l in 1..=3 {
        if l >= digits.len() {
            break;
        }
        let try_cc = &digits[..l];
        let list = countries_for_calling_code(try_cc);
        if !list.is_empty() {
            cc = try_cc;
            candidates = list;
            break;
        }
    }
    if candidates.is_empty() {
        return Err(invalid_number());
    }
    let national = &digits[cc.len()..];
    let canonical = format!("+{digits}");

    let mut leading = Vec::new();
    let mut specific = Vec::new();
    let mut general = Vec::new();
    for &idx in candidates {
        let meta = &PHONE[idx];
        if !match_national(meta, national) {
            continue;
        }
        let num = Number {
            country: meta.country,
            calling_code: meta.calling_code,
            national: national.to_owned(),
            e164: canonical.clone(),
            number_type: classify_digits(idx, national),
        };
        if meta
            .leading_digits
            .is_some_and(|ld| pattern::match_prefix(ld, national))
        {
            leading.push(num);
        } else if !SPECIFIC_PATTERNS[idx].is_empty()
            && pattern::match_full(SPECIFIC_PATTERNS[idx], national)
        {
            specific.push(num);
        } else {
            general.push(num);
        }
    }
    if !leading.is_empty() {
        leading.extend(specific);
        return Ok(leading);
    }
    if !specific.is_empty() {
        return Ok(specific);
    }
    if !general.is_empty() {
        return Ok(general);
    }
    Err(invalid_number())
}

fn shared_destination(origin: &Metadata, national: &str) -> Option<Number> {
    if !valid_e164_length(origin.calling_code.len() + national.len()) {
        return None;
    }
    let e164 = format!("+{}{}", origin.calling_code, national);
    let candidates = parse_e164_candidates(&e164).ok()?;
    candidates
        .into_iter()
        .find(|n| n.country != origin.country && n.number_type != Type::Unknown)
}

/// Parses an E.164, international-prefix, or domestic number using `default_country`.
pub fn parse(raw: &str, default_country: &str) -> Result<Number, InvalidNumber> {
    let s = raw.trim();
    if s.is_empty() {
        return Err(invalid_number());
    }
    if s.starts_with('+') {
        return parse_e164(s);
    }
    let Some(idx) = find_country_index(default_country) else {
        return Err(invalid_number());
    };
    let meta = &PHONE[idx];
    if meta.calling_code.is_empty() {
        return Err(invalid_number());
    }
    let Some(digits) = extract_digits(s) else {
        return Err(invalid_number());
    };
    if digits.is_empty() {
        return Err(invalid_number());
    }
    if let Some(idd) = meta.international_prefix {
        if let Some(rest) = digits.strip_prefix(idd) {
            if !rest.is_empty() {
                if let Ok(n) = parse_e164(&format!("+{rest}")) {
                    return Ok(n);
                }
            }
        }
    }
    if let Some(nat) = normalize_national_input(idx, &digits) {
        if valid_e164_length(meta.calling_code.len() + nat.len()) {
            let e164 = format!("+{}{}", meta.calling_code, nat);
            if countries_for_calling_code(meta.calling_code).len() > 1 {
                if let Ok(mut candidates) = parse_e164_candidates(&e164) {
                    if let Some(pos) = candidates.iter().position(|c| c.country == meta.country) {
                        return Ok(candidates.swap_remove(pos));
                    }
                    return Ok(candidates.swap_remove(0));
                }
            }
            return Ok(Number {
                country: meta.country,
                calling_code: meta.calling_code,
                number_type: classify_digits(idx, &nat),
                national: nat,
                e164,
            });
        }
    }
    if countries_for_calling_code(meta.calling_code).len() > 1 {
        if let Some(np) = meta.national_prefix {
            if !np.is_empty() {
                if let Some(nat) = digits.strip_prefix(np) {
                    if let Some(n) = shared_destination(meta, nat) {
                        return Ok(n);
                    }
                }
            }
        }
        if let Some(n) = shared_destination(meta, &digits) {
            return Ok(n);
        }
    }
    Err(invalid_number())
}

fn all_ascii_digits(s: &str) -> bool {
    s.bytes().all(|b| b.is_ascii_digit())
}

/// Formats `e164` and optional `extension` as an RFC 3966 global `tel:` URI.
pub fn format_rfc3966(e164: &str, extension: &str) -> Option<String> {
    let digits = e164.strip_prefix('+')?;
    if !all_ascii_digits(digits) || !valid_e164_length(digits.len()) {
        return None;
    }
    if extension.is_empty() {
        return Some(format!("tel:{e164}"));
    }
    if !all_ascii_digits(extension) || extension.len() > MAX_EXTENSION_DIGITS {
        return None;
    }
    Some(format!("tel:{e164};ext={extension}"))
}

fn split_extension(s: &str) -> (&str, &str) {
    let head = s.trim_end_matches(|c: char| c.is_ascii_digit());
    let extension = &s[head.len()..];
    if extension.is_empty() {
        return (s, "");
    }
    let head = head.trim_end_matches([' ', '\t']);
    for marker in EXTENSION_MARKERS {
        if head.len() > marker.len() {
            let split_at = head.len() - marker.len();
            if head.is_char_boundary(split_at) && head[split_at..].eq_ignore_ascii_case(marker) {
                return (
                    head[..split_at].trim_end_matches([' ', '\t', ',']),
                    extension,
                );
            }
        }
    }
    (s, "")
}

fn parse_tel_uri(s: &str) -> Result<(Number, String), InvalidNumber> {
    let (number, mut params_opt) = match s.split_once(';') {
        Some((n, p)) => (n, Some(p)),
        None => (s, None),
    };
    if !number.starts_with('+') || number.contains([' ', '\t']) {
        return Err(invalid_number());
    }
    let mut extension = String::new();
    let mut seen: Vec<String> = Vec::new();
    let mut saw_ext = false;
    let mut saw_isub = false;
    while let Some(params) = params_opt {
        let (param, next) = match params.split_once(';') {
            Some((p, rest)) => (p, Some(rest)),
            None => (params, None),
        };
        params_opt = next;
        let (raw_name, value) = match param.split_once('=') {
            Some((k, v)) => (k, v),
            None => (param, ""),
        };
        let name = raw_name.to_lowercase();
        if name.is_empty() || seen.iter().any(|existing| existing == &name) {
            return Err(invalid_number());
        }
        seen.push(name.clone());
        if name == "ext" {
            saw_ext = true;
            if value.contains([' ', '\t']) {
                return Err(invalid_number());
            }
            let Some(digits) = extract_digits(value) else {
                return Err(invalid_number());
            };
            if digits.is_empty() || digits.len() > MAX_EXTENSION_DIGITS {
                return Err(invalid_number());
            }
            extension = digits;
        } else if name == "isub" {
            saw_isub = true;
        } else if name == "phone-context" || name.starts_with("m-") {
            return Err(invalid_number());
        }
    }
    if saw_ext && saw_isub {
        return Err(invalid_number());
    }
    let n = parse_e164(number)?;
    Ok((n, extension))
}

/// Parses `raw` like [`parse`], also accepting a trailing written extension or
/// an RFC 3966 global `tel:` URI.
pub fn parse_with_extension(
    raw: &str,
    default_country: &str,
) -> Result<(Number, String), InvalidNumber> {
    let s = raw.trim();
    if s.len() >= 4 && s.is_char_boundary(4) && s[..4].eq_ignore_ascii_case("tel:") {
        return parse_tel_uri(&s[4..]);
    }
    let (number, extension) = split_extension(s);
    if extension.len() > MAX_EXTENSION_DIGITS {
        return Err(invalid_number());
    }
    let n = parse(number, default_country)?;
    Ok((n, extension.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_example_numbers_validate_and_round_trip() {
        assert!(all().len() >= 230);
        for meta in all() {
            let Some(example) = meta.example_number else {
                continue;
            };
            assert!(
                validate_national(meta.country, example),
                "{}: example {example:?} failed validate_national",
                meta.country
            );
            let e164 = format!("+{}{}", meta.calling_code, example);
            assert!(
                validate_e164(&e164),
                "{}: example {e164:?} failed validate_e164",
                meta.country
            );
            let cands = parse_e164_candidates(&e164).unwrap();
            assert!(
                cands.iter().any(|c| c.country == meta.country),
                "{}: missing from candidates for {e164:?}",
                meta.country
            );
        }
    }

    #[test]
    fn parse_format_and_rfc3966() {
        let br = parse_e164("+55 11 96123-4567").unwrap();
        assert_eq!(br.country, "BR");
        assert_eq!(br.number_type, Type::Mobile);
        assert_eq!(br.format_national(), "(11) 96123-4567");
        assert_eq!(br.format_international(), "+55 11 96123-4567");
        assert_eq!(
            br.rfc3966("123").as_deref(),
            Some("tel:+5511961234567;ext=123")
        );

        let (us, ext) = parse_with_extension("TEL:+1(650)253.0000;EXT=1-2-3", "US").unwrap();
        assert_eq!(us.e164, "+16502530000");
        assert_eq!(ext, "123");
    }
}
