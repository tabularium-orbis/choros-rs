//! Structured postal address metadata, validation, and formatting per country
//! sourced from Google Address Data Service (`libaddressinput`, licensed under CC BY 4.0).

use crate::fold::{cmp_ascii_upper, fold};
use crate::generated_address::{FORMATS, SUBDIVISION_BY_CODE, SUBDIVISIONS_BY_COUNTRY};
use crate::pattern;
use crate::subdivision;

/// Structured address component token from `libaddressinput`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Field {
    /// Recipient name (`%N`).
    #[cfg_attr(feature = "serde", serde(rename = "N"))]
    Name,
    /// Organization (`%O`).
    #[cfg_attr(feature = "serde", serde(rename = "O"))]
    Organization,
    /// Street address lines (`%A`).
    #[cfg_attr(feature = "serde", serde(rename = "A"))]
    Street,
    /// Dependent locality / neighborhood (`%D`).
    #[cfg_attr(feature = "serde", serde(rename = "D"))]
    DependentLocality,
    /// City / locality / post town (`%C`).
    #[cfg_attr(feature = "serde", serde(rename = "C"))]
    City,
    /// Administrative area / state / province / prefecture (`%S`).
    #[cfg_attr(feature = "serde", serde(rename = "S"))]
    State,
    /// Postal code / ZIP / CEP / postcode (`%Z`).
    #[cfg_attr(feature = "serde", serde(rename = "Z"))]
    PostalCode,
    /// Sorting code / CEDEX (`%X`).
    #[cfg_attr(feature = "serde", serde(rename = "X"))]
    SortingCode,
}

impl Field {
    /// Returns the single-letter `libaddressinput` token (`"N"`, `"O"`, `"A"`, `"D"`, `"C"`, `"S"`, `"Z"`, or `"X"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Name => "N",
            Self::Organization => "O",
            Self::Street => "A",
            Self::DependentLocality => "D",
            Self::City => "C",
            Self::State => "S",
            Self::PostalCode => "Z",
            Self::SortingCode => "X",
        }
    }

    /// Parses a single-letter `libaddressinput` field token.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "N" => Some(Self::Name),
            "O" => Some(Self::Organization),
            "A" => Some(Self::Street),
            "D" => Some(Self::DependentLocality),
            "C" => Some(Self::City),
            "S" => Some(Self::State),
            "Z" => Some(Self::PostalCode),
            "X" => Some(Self::SortingCode),
            _ => None,
        }
    }
}

/// Country-level postal address rules and field metadata from `libaddressinput`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Format {
    /// ISO 3166-1 alpha-2 country code.
    pub country: &'static str,
    /// Primary address format template (e.g. `"%N%n%O%n%A%n%C, %S %Z"`).
    pub template: &'static str,
    /// Latin/romanized template (`lfmt`), when defined.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub latin_template: Option<&'static str>,
    /// Required address fields in template order.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "<[_]>::is_empty"))]
    pub required: &'static [Field],
    /// Fields formatted in uppercase when rendering.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "<[_]>::is_empty"))]
    pub uppercase: &'static [Field],
    /// Postal code full-match regular expression, when present.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub postal_code_pattern: Option<&'static str>,
    /// Representative postal code example, when present.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub postal_code_example: Option<&'static str>,
    /// Local label for postal code (e.g. `"zip"`, `"postal"`, `"eircode"`).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub postal_code_type: Option<&'static str>,
    /// Local label for administrative area (e.g. `"state"`, `"province"`, `"prefecture"`).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub state_type: Option<&'static str>,
    /// Local label for locality (e.g. `"city"`, `"post_town"`).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub locality_type: Option<&'static str>,
    /// Local label for dependent locality (e.g. `"neighborhood"`, `"suburb"`).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub sublocality_type: Option<&'static str>,
}

/// Subdivision-level postal metadata from `libaddressinput`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct SubdivisionFormat {
    /// ISO 3166-1 alpha-2 country code.
    pub country: &'static str,
    /// Administrative key in `libaddressinput`.
    pub key: &'static str,
    /// Matching ISO 3166-2 subdivision code, when available.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub code: Option<&'static str>,
    /// Localized/native subdivision name, when distinct from `key`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub name: Option<&'static str>,
    /// Latin/romanized subdivision name, when available.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub latin_name: Option<&'static str>,
    /// Postal-code prefix pattern for this subdivision, when defined.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub postal_code_pattern: Option<&'static str>,
    /// Representative postal code example, when defined.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub postal_code_example: Option<&'static str>,
}

/// Structured address fields for [`render`], [`render_latin`], and [`validate`].
#[derive(Clone, Debug, Default, Eq, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Input<'a> {
    /// Recipient name (`%N`).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "str::is_empty"))]
    pub name: &'a str,
    /// Organization (`%O`).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "str::is_empty"))]
    pub organization: &'a str,
    /// Street address lines (`%A`).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "<[_]>::is_empty"))]
    pub street_lines: &'a [&'a str],
    /// Dependent locality / neighborhood (`%D`).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "str::is_empty"))]
    pub dependent_locality: &'a str,
    /// City / locality (`%C`).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "str::is_empty"))]
    pub city: &'a str,
    /// Administrative area / state / province (`%S`).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "str::is_empty"))]
    pub state: &'a str,
    /// Postal code (`%Z`).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "str::is_empty"))]
    pub postal_code: &'a str,
    /// Sorting code (`%X`).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "str::is_empty"))]
    pub sorting_code: &'a str,
}

impl<'a> Input<'a> {
    fn field_value(&self, field: Field) -> &'a str {
        match field {
            Field::Name => self.name,
            Field::Organization => self.organization,
            Field::DependentLocality => self.dependent_locality,
            Field::City => self.city,
            Field::State => self.state,
            Field::PostalCode => self.postal_code,
            Field::SortingCode => self.sorting_code,
            Field::Street => "",
        }
    }
}

/// Validation issue classification returned by [`validate`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum IssueCode {
    /// Country code is not recognized.
    UnknownCountry,
    /// A required field is missing or blank.
    MissingRequired,
    /// Postal code does not match the country's postal code pattern.
    InvalidPostalCode,
    /// Postal code matches the country pattern but not the specified subdivision's prefix.
    PostalCodeStateMismatch,
}

impl IssueCode {
    /// Returns the wire name (`"unknown_country"`, `"missing_required"`, etc.).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UnknownCountry => "unknown_country",
            Self::MissingRequired => "missing_required",
            Self::InvalidPostalCode => "invalid_postal_code",
            Self::PostalCodeStateMismatch => "postal_code_state_mismatch",
        }
    }
}

/// A validation problem reported by [`validate`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Issue {
    /// Affected field, or `None` for [`IssueCode::UnknownCountry`].
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub field: Option<Field>,
    /// Issue classification.
    pub code: IssueCode,
}

/// Returns all country address formats, sorted by country code.
pub fn all() -> &'static [Format] {
    FORMATS
}

/// Finds the `libaddressinput` postal address format for `country`.
pub fn by_country(country: &str) -> Option<&'static Format> {
    let code = country.trim();
    if code.is_empty() || !code.is_ascii() {
        return None;
    }
    let idx = FORMATS
        .binary_search_by(|f| cmp_ascii_upper(f.country, code))
        .ok()?;
    FORMATS.get(idx)
}

/// Reports whether `field` is marked required for `country`.
pub fn requires_field(country: &str, field: Field) -> bool {
    by_country(country).is_some_and(|f| f.required.contains(&field))
}

/// Returns the `libaddressinput` subdivision postal metadata for `country`,
/// or an empty slice when none is defined.
pub fn subdivisions(country: &str) -> &'static [SubdivisionFormat] {
    let Some(fmt) = by_country(country) else {
        return &[];
    };
    match SUBDIVISIONS_BY_COUNTRY.binary_search_by_key(&fmt.country, |&(cc, _)| cc) {
        Ok(pos) => SUBDIVISIONS_BY_COUNTRY[pos].1,
        Err(_) => &[],
    }
}

/// Finds `libaddressinput` subdivision postal metadata by ISO 3166-2 code.
pub fn by_subdivision(code: &str) -> Option<&'static SubdivisionFormat> {
    let sub = subdivision::by_code(code)?;
    let pos = SUBDIVISION_BY_CODE
        .binary_search_by_key(&sub.code, |&(k, _, _)| k)
        .ok()?;
    let (_, c_idx, s_idx) = SUBDIVISION_BY_CODE[pos];
    SUBDIVISIONS_BY_COUNTRY[c_idx].1.get(s_idx)
}

fn lookup_subdivision(country: &str, state: &str) -> Option<&'static SubdivisionFormat> {
    let list = subdivisions(country);
    if list.is_empty() {
        return None;
    }
    let trimmed = state.trim();
    if trimmed.is_empty() {
        return None;
    }
    let upper = trimmed.to_uppercase();
    for s in list {
        if s.key == trimmed || s.key.to_uppercase() == upper {
            return Some(s);
        }
        if let Some(code_str) = s.code {
            if code_str == upper {
                return Some(s);
            }
            if let Some((_, suffix)) = code_str.split_once('-') {
                if suffix == upper {
                    return Some(s);
                }
            }
        }
    }
    let folded = fold(trimmed);
    if folded.is_empty() {
        return None;
    }
    for s in list {
        if s.name.is_some_and(|n| fold(n) == folded) {
            return Some(s);
        }
        if s.latin_name.is_some_and(|n| fold(n) == folded) {
            return Some(s);
        }
    }
    None
}

fn normalize_postal_code(code: &str) -> Option<String> {
    let trimmed = code.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.is_ascii() {
        Some(trimmed.to_ascii_uppercase())
    } else {
        Some(trimmed.to_owned())
    }
}

/// Validates `code` against `country`'s `libaddressinput` postal code regex,
/// ignoring ASCII case and surrounding whitespace.
pub fn validate_postal_code(country: &str, code: &str) -> bool {
    let Some(fmt) = by_country(country) else {
        return false;
    };
    let Some(pat) = fmt.postal_code_pattern else {
        return false;
    };
    let Some(norm) = normalize_postal_code(code) else {
        return false;
    };
    pattern::match_full(pat, &norm)
}

/// Reports whether `code` satisfies both `country`'s full postal code regex and
/// the matching subdivision's postal-code prefix pattern when defined.
pub fn validate_subdivision_postal_code(country: &str, state: &str, code: &str) -> bool {
    let Some(fmt) = by_country(country) else {
        return false;
    };
    let Some(pat) = fmt.postal_code_pattern else {
        return false;
    };
    let Some(norm) = normalize_postal_code(code) else {
        return false;
    };
    if !pattern::match_full(pat, &norm) {
        return false;
    }
    let Some(sub) = lookup_subdivision(fmt.country, state) else {
        return true;
    };
    let Some(sub_pat) = sub.postal_code_pattern else {
        return true;
    };
    pattern::match_prefix(sub_pat, &norm)
}

const DEFAULT_TEMPLATE: &str = "%N%n%O%n%A%n%C";

/// Formats `input` into display lines following `country`'s `libaddressinput`
/// template, applying uppercase rules and omitting empty lines.
pub fn render(country: &str, input: &Input<'_>) -> Vec<String> {
    match by_country(country) {
        Some(fmt) => render_with_template(fmt.template, fmt.uppercase, input),
        None => render_with_template(DEFAULT_TEMPLATE, &[], input),
    }
}

/// Formats `input` using `country`'s Latin/romanized `libaddressinput` template
/// (`lfmt`) when defined, falling back to [`Format::template`] otherwise.
pub fn render_latin(country: &str, input: &Input<'_>) -> Vec<String> {
    match by_country(country) {
        Some(fmt) => {
            let tmpl = fmt.latin_template.unwrap_or(fmt.template);
            render_with_template(tmpl, fmt.uppercase, input)
        }
        None => render_with_template(DEFAULT_TEMPLATE, &[], input),
    }
}

struct FormattedInput {
    name: String,
    organization: String,
    dependent_locality: String,
    city: String,
    state: String,
    postal_code: String,
    sorting_code: String,
}

impl FormattedInput {
    fn field_value(&self, field: Field) -> &str {
        match field {
            Field::Name => &self.name,
            Field::Organization => &self.organization,
            Field::DependentLocality => &self.dependent_locality,
            Field::City => &self.city,
            Field::State => &self.state,
            Field::PostalCode => &self.postal_code,
            Field::SortingCode => &self.sorting_code,
            Field::Street => "",
        }
    }
}

fn format_field(uppercase: &[Field], field: Field, raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if uppercase.contains(&field) {
        trimmed.to_uppercase()
    } else {
        trimmed.to_owned()
    }
}

fn render_with_template(tmpl: &str, uppercase: &[Field], input: &Input<'_>) -> Vec<String> {
    let street_lines: Vec<String> = input
        .street_lines
        .iter()
        .map(|line| format_field(uppercase, Field::Street, line))
        .filter(|s| !s.is_empty())
        .collect();

    let formatted = FormattedInput {
        name: format_field(uppercase, Field::Name, input.name),
        organization: format_field(uppercase, Field::Organization, input.organization),
        dependent_locality: format_field(
            uppercase,
            Field::DependentLocality,
            input.dependent_locality,
        ),
        city: format_field(uppercase, Field::City, input.city),
        state: format_field(uppercase, Field::State, input.state),
        postal_code: format_field(uppercase, Field::PostalCode, input.postal_code),
        sorting_code: format_field(uppercase, Field::SortingCode, input.sorting_code),
    };

    if street_lines.is_empty()
        && formatted.name.is_empty()
        && formatted.organization.is_empty()
        && formatted.dependent_locality.is_empty()
        && formatted.city.is_empty()
        && formatted.state.is_empty()
        && formatted.postal_code.is_empty()
        && formatted.sorting_code.is_empty()
    {
        return Vec::new();
    }

    let street_joined = street_lines.join(", ");
    let mut out = Vec::new();
    for raw_line in tmpl.split("%n") {
        if raw_line == "%A" {
            out.extend(street_lines.iter().cloned());
            continue;
        }
        let rendered = render_template_line(raw_line, &formatted, &street_joined);
        if !rendered.is_empty() {
            out.push(rendered);
        }
    }
    out
}

fn render_template_line(tmpl: &str, input: &FormattedInput, street_joined: &str) -> String {
    let bytes = tmpl.as_bytes();
    let mut out = String::new();
    let mut seg_start = 0usize;
    let mut saw_token = false;
    let mut has_value = false;
    let mut last_had_value = false;

    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 1 < bytes.len() {
            let pending = &tmpl[seg_start..i];
            saw_token = true;
            let tok_str = &tmpl[i + 1..i + 2];
            let v = match Field::parse(tok_str) {
                Some(Field::Street) => street_joined,
                Some(f) => input.field_value(f),
                None => "",
            };
            if !v.is_empty() {
                if has_value {
                    out.push_str(pending);
                } else {
                    let trimmed_lit = pending.trim_start_matches([' ', ',', '-']);
                    if !trimmed_lit.is_empty() {
                        out.push_str(trimmed_lit);
                    }
                }
                out.push_str(v);
                has_value = true;
                last_had_value = true;
            } else {
                last_had_value = false;
            }
            i += 2;
            seg_start = i;
            continue;
        }
        i += 1;
    }

    if !saw_token {
        return tmpl.trim().to_owned();
    }
    if !has_value {
        return String::new();
    }
    let trailing = &tmpl[seg_start..];
    if last_had_value && !trailing.is_empty() {
        out.push_str(trailing);
    }
    out.trim().to_owned()
}

/// Validates `input` against `country`'s required fields and postal code rules.
///
/// Returns an empty vector when valid.
pub fn validate(country: &str, input: &Input<'_>) -> Vec<Issue> {
    let Some(fmt) = by_country(country) else {
        return vec![Issue {
            field: None,
            code: IssueCode::UnknownCountry,
        }];
    };
    let mut issues = Vec::new();
    for &field in fmt.required {
        let present = if field == Field::Street {
            input
                .street_lines
                .iter()
                .any(|line| !line.trim().is_empty())
        } else {
            !input.field_value(field).trim().is_empty()
        };
        if !present {
            issues.push(Issue {
                field: Some(field),
                code: IssueCode::MissingRequired,
            });
        }
    }
    if fmt.postal_code_pattern.is_some() && !input.postal_code.trim().is_empty() {
        if !validate_postal_code(fmt.country, input.postal_code) {
            issues.push(Issue {
                field: Some(Field::PostalCode),
                code: IssueCode::InvalidPostalCode,
            });
        } else if !input.state.trim().is_empty()
            && !validate_subdivision_postal_code(fmt.country, input.state, input.postal_code)
        {
            issues.push(Issue {
                field: Some(Field::PostalCode),
                code: IssueCode::PostalCodeStateMismatch,
            });
        }
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_postal_examples_validate() {
        assert!(all().len() >= 240);
        for fmt in all() {
            if let (Some(_), Some(example)) = (fmt.postal_code_pattern, fmt.postal_code_example) {
                assert!(
                    validate_postal_code(fmt.country, example),
                    "{}: example {example:?} failed pattern {:?}",
                    fmt.country,
                    fmt.postal_code_pattern
                );
            }
        }
    }

    #[test]
    fn render_and_validate_examples() {
        let us = render(
            "US",
            &Input {
                name: "Jane Doe",
                street_lines: &["1600 Amphitheatre Pkwy"],
                city: "Mountain View",
                state: "CA",
                postal_code: "94043",
                ..Input::default()
            },
        );
        assert_eq!(
            us,
            vec![
                "Jane Doe",
                "1600 Amphitheatre Pkwy",
                "MOUNTAIN VIEW, CA 94043"
            ]
        );

        let jp_latin = render_latin(
            "JP",
            &Input {
                name: "Taro Yamada",
                street_lines: &["1-1 Wakabayashi"],
                state: "Tokyo",
                postal_code: "154-0023",
                ..Input::default()
            },
        );
        assert_eq!(
            jp_latin,
            vec!["Taro Yamada", "1-1 Wakabayashi, TOKYO", "154-0023"]
        );

        assert!(validate_postal_code("GB", " sw1a 1aa "));
        assert!(!validate_postal_code("GB", "ſw1a 1aa"));
        assert!(validate_subdivision_postal_code(
            "BR",
            "São Paulo",
            "13000-000"
        ));
        assert!(!validate_subdivision_postal_code("US", "CA", "10001"));
    }
}
