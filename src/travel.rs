//! Country-level physical travel, infrastructure, and safety metadata:
//! emergency telephone numbers (from Google libphonenumber), road driving side,
//! mains electrical supplies, A–O power plug/socket specifications, and plug
//! usage evidence.

use crate::fold::cmp_ascii_upper;
use crate::generated_travel::{
    BY_DRIVING_SIDE, BY_PLUG_TYPE, ELECTRICAL_SUPPLIES, PLUG_USAGES, PLUGS, SOCKETS, TRAVEL,
};

/// Which side of the road traffic drives on.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum DrivingSide {
    /// Left-hand traffic.
    Left,
    /// Right-hand traffic.
    Right,
}

impl DrivingSide {
    /// Returns `"left"` or `"right"`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    /// Parses `"left"` or `"right"`, ignoring surrounding space and ASCII case.
    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if !trimmed.is_ascii() {
            return None;
        }
        if trimmed.eq_ignore_ascii_case("left") {
            Some(Self::Left)
        } else if trimmed.eq_ignore_ascii_case("right") {
            Some(Self::Right)
        } else {
            None
        }
    }
}

/// Common A–O classification for household mains plugs and sockets.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PlugType {
    A = 0,
    B = 1,
    C = 2,
    D = 3,
    E = 4,
    F = 5,
    G = 6,
    H = 7,
    I = 8,
    J = 9,
    K = 10,
    L = 11,
    M = 12,
    N = 13,
    O = 14,
}

impl PlugType {
    /// Returns the single uppercase ASCII letter (`"A"` through `"O"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
            Self::D => "D",
            Self::E => "E",
            Self::F => "F",
            Self::G => "G",
            Self::H => "H",
            Self::I => "I",
            Self::J => "J",
            Self::K => "K",
            Self::L => "L",
            Self::M => "M",
            Self::N => "N",
            Self::O => "O",
        }
    }

    /// Parses an ASCII letter `A`–`O`, ignoring surrounding space and ASCII case.
    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        let bytes = trimmed.as_bytes();
        if bytes.len() != 1 {
            return None;
        }
        match bytes[0].to_ascii_uppercase() {
            b'A' => Some(Self::A),
            b'B' => Some(Self::B),
            b'C' => Some(Self::C),
            b'D' => Some(Self::D),
            b'E' => Some(Self::E),
            b'F' => Some(Self::F),
            b'G' => Some(Self::G),
            b'H' => Some(Self::H),
            b'I' => Some(Self::I),
            b'J' => Some(Self::J),
            b'K' => Some(Self::K),
            b'L' => Some(Self::L),
            b'M' => Some(Self::M),
            b'N' => Some(Self::N),
            b'O' => Some(Self::O),
            _ => None,
        }
    }
}

/// Evidence classification for a country and plug family.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum PlugStatus {
    /// A rule requires compliance within the stated scope.
    Mandatory,
    /// Identifies a published standard without asserting a mandate.
    Standardized,
    /// An authority explicitly allows this design.
    Permitted,
    /// An authority allows existing installations to remain in service.
    Legacy,
    /// A source associates the plug with the destination without regulatory status.
    Reported,
    /// Choros has no verified classification for this pair.
    Unknown,
}

impl PlugStatus {
    /// Returns the lowercase wire name (such as `"mandatory"` or `"unknown"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Mandatory => "mandatory",
            Self::Standardized => "standardized",
            Self::Permitted => "permitted",
            Self::Legacy => "legacy",
            Self::Reported => "reported",
            Self::Unknown => "unknown",
        }
    }
}

/// Travel, emergency, and electrical standards for a country or territory.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Info {
    /// ISO 3166-1 alpha-2 country code.
    pub country: &'static str,
    /// Road driving side, when recorded.
    pub driving_side: Option<DrivingSide>,
    /// Primary nominal voltage in volts (0 when absent).
    pub voltage: u16,
    /// Primary nominal mains frequency in hertz (0 when absent).
    pub frequency: u8,
    /// Common A–O plug families in catalog order.
    pub plug_types: &'static [PlugType],
    /// Representative emergency numbers.
    pub emergency_numbers: &'static [&'static str],
    /// Full-match regular expression for recognized emergency numbers.
    pub emergency_pattern: &'static str,
}

/// Nominal household electrical supply in volts and hertz.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ElectricalSupply {
    /// Nominal voltage in volts.
    pub voltage: u16,
    /// Nominal frequency in hertz.
    pub frequency: u8,
}

/// One household plug configuration within a plug family.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlugVariant {
    /// Number of projecting pins and blades, including ground when present.
    pub pins: u8,
    /// Whether the variant provides an earthing contact.
    pub grounded: bool,
    /// Nominal current rating in amperes.
    pub rated_amps: f64,
}

/// Plug family specification and selected common household variants.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct PlugInfo {
    /// Plug family classification (`A`–`O`).
    pub plug_type: PlugType,
    /// English description.
    pub description: &'static str,
    /// Selected common household variants.
    pub variants: &'static [PlugVariant],
}

/// Common physical fits for a socket family.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct SocketInfo {
    /// Socket family classification (`A`–`O`).
    pub socket_type: PlugType,
    /// Plug families accepted across standard variants.
    pub accepts: &'static [PlugType],
    /// Plug families whose fit depends on the exact variant or grounding contacts.
    pub variant_dependent: &'static [PlugType],
}

/// Evidence entry for one plug family in a country's profile.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct PlugUsage {
    /// Plug family classification.
    pub plug_type: PlugType,
    /// Regulatory or evidence status.
    pub status: PlugStatus,
    /// National or regional specification name, when known.
    pub standard: Option<&'static str>,
    /// Applicability scope of the cited rule or report.
    pub scope: Option<&'static str>,
    /// Publishing authority or reference organization.
    pub authority: Option<&'static str>,
    /// Source URL.
    pub source: Option<&'static str>,
    /// Review date (`YYYY-MM-DD`).
    pub verified_on: Option<&'static str>,
}

/// Returns all country travel profiles, sorted by country code.
pub fn all() -> &'static [Info] {
    TRAVEL
}

fn find_country_index(country: &str) -> Option<usize> {
    let code = country.trim();
    if code.is_empty() || !code.is_ascii() {
        return None;
    }
    TRAVEL
        .binary_search_by(|info| cmp_ascii_upper(info.country, code))
        .ok()
}

/// Finds travel, emergency, and electrical standards for `country`.
pub fn by_country(country: &str) -> Option<&'static Info> {
    TRAVEL.get(find_country_index(country)?)
}

/// Returns all countries driving on `side` (`"left"` or `"right"`), sorted by code.
pub fn by_driving_side(side: &str) -> impl Iterator<Item = &'static Info> {
    let indices: &'static [usize] = match DrivingSide::parse(side) {
        Some(DrivingSide::Left) => BY_DRIVING_SIDE[0],
        Some(DrivingSide::Right) => BY_DRIVING_SIDE[1],
        None => &[],
    };
    indices.iter().map(|&idx| &TRAVEL[idx])
}

/// Returns all countries using plug classification `plug` (`"A"`–`"O"`), sorted by code.
pub fn by_plug_type(plug: &str) -> impl Iterator<Item = &'static Info> {
    let indices: &'static [usize] = match PlugType::parse(plug) {
        Some(pt) => BY_PLUG_TYPE[pt as usize],
        None => &[],
    };
    indices.iter().map(|&idx| &TRAVEL[idx])
}

/// Returns the country profile's primary electrical supply followed by any
/// documented alternatives, or an empty slice for unknown countries.
pub fn electrical_supplies(country: &str) -> &'static [ElectricalSupply] {
    match find_country_index(country) {
        Some(idx) => ELECTRICAL_SUPPLIES[idx],
        None => &[],
    }
}

/// Returns the plug specification for `plug` (`"A"`–`"O"`).
pub fn plug_details(plug: &str) -> Option<&'static PlugInfo> {
    let pt = PlugType::parse(plug)?;
    Some(&PLUGS[pt as usize].0)
}

/// Returns the plug description in English (`"en"`), Portuguese (`"pt"`), or
/// Spanish (`"es"`). Only the primary language subtag before `'-'` or `'_'` is used.
pub fn plug_description(plug: &str, locale: &str) -> Option<&'static str> {
    let pt = PlugType::parse(plug)?;
    let trimmed = locale.trim();
    let lang = trimmed.split(['-', '_']).next().unwrap_or("");
    if !lang.is_ascii() {
        return None;
    }
    let entry = &PLUGS[pt as usize];
    if lang.eq_ignore_ascii_case("en") {
        Some(entry.0.description)
    } else if lang.eq_ignore_ascii_case("pt") {
        Some(entry.1)
    } else if lang.eq_ignore_ascii_case("es") {
        Some(entry.2)
    } else {
        None
    }
}

/// Returns physical fit information for socket family `socket` (`"A"`–`"O"`).
pub fn socket_details(socket: &str) -> Option<&'static SocketInfo> {
    let pt = PlugType::parse(socket)?;
    Some(&SOCKETS[pt as usize])
}

/// Returns one [`PlugUsage`] entry per plug family in `country`'s catalog order,
/// or an empty slice for unknown countries.
pub fn plug_usages(country: &str) -> &'static [PlugUsage] {
    match find_country_index(country) {
        Some(idx) => PLUG_USAGES[idx],
        None => &[],
    }
}

/// Reports whether `number` is a recognized emergency short number in `country`.
///
/// Spaces, hyphens, and tabs are ignored. Empty inputs or any other non-digit
/// characters return `false`.
pub fn is_emergency_number(country: &str, number: &str) -> bool {
    let Some(info) = by_country(country) else {
        return false;
    };
    if info.emergency_pattern.is_empty() {
        return false;
    }
    let mut digits = [0u8; 32];
    let mut len = 0usize;
    for b in number.bytes() {
        if b.is_ascii_digit() {
            if len == digits.len() {
                return false;
            }
            digits[len] = b;
            len += 1;
        } else if !matches!(b, b' ' | b'-' | b'\t') {
            return false;
        }
    }
    if len == 0 {
        return false;
    }
    match_full_pattern(info.emergency_pattern.as_bytes(), &digits[..len])
}

// Zero-dependency, zero-allocation matcher for libphonenumber emergency patterns.
// Supported grammar (enforced by choros-gen):
//   expr := alt ('|' alt)*
//   alt  := (atom '?'?)*
//   atom := DIGIT | '\d' | '[' class_item+ ']' | '(?:' expr ')'
fn match_full_pattern(pattern: &[u8], input: &[u8]) -> bool {
    match_alts(pattern, 0, pattern.len(), &[], input, 0)
}

fn find_matching_paren(pat: &[u8], open_paren: usize, end: usize) -> usize {
    let mut depth = 0usize;
    let mut i = open_paren;
    while i < end {
        match pat[i] {
            b'\\' => i += 2,
            b'[' => {
                i += 1;
                while i < end && pat[i] != b']' {
                    i += 1;
                }
                i += 1;
            }
            b'(' => {
                depth += 1;
                i += 1;
            }
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return i;
                }
                i += 1;
            }
            _ => i += 1,
        }
    }
    end
}

fn match_alts(
    pat: &[u8],
    start: usize,
    end: usize,
    cont: &[(usize, usize)],
    input: &[u8],
    pos: usize,
) -> bool {
    let mut alt_start = start;
    let mut depth = 0usize;
    let mut i = start;
    while i <= end {
        if i == end || (pat[i] == b'|' && depth == 0) {
            if match_chain(pat, alt_start, i, cont, input, pos) {
                return true;
            }
            alt_start = i + 1;
            i += 1;
            continue;
        }
        match pat[i] {
            b'\\' => i += 2,
            b'[' => {
                i += 1;
                while i < end && pat[i] != b']' {
                    i += 1;
                }
                i += 1;
            }
            b'(' => {
                depth += 1;
                i += 1;
            }
            b')' => {
                depth -= 1;
                i += 1;
            }
            _ => i += 1,
        }
    }
    false
}

fn match_chain(
    pat: &[u8],
    start: usize,
    end: usize,
    cont: &[(usize, usize)],
    input: &[u8],
    pos: usize,
) -> bool {
    if start >= end {
        return match cont.split_first() {
            Some((&(ns, ne), rest)) => match_chain(pat, ns, ne, rest, input, pos),
            None => pos == input.len(),
        };
    }

    if pat[start] == b'(' {
        let close = find_matching_paren(pat, start, end);
        let inner_start = if start + 2 < close && pat[start + 1] == b'?' && pat[start + 2] == b':' {
            start + 3
        } else {
            start + 1
        };
        let after_atom = close + 1;
        let optional = after_atom < end && pat[after_atom] == b'?';
        let next = after_atom + usize::from(optional);
        let mut next_cont = [(0usize, 0usize); 16];
        let mut len = 0usize;
        if next < end {
            next_cont[0] = (next, end);
            len = 1;
        }
        let copy_len = cont.len().min(next_cont.len() - len);
        next_cont[len..len + copy_len].copy_from_slice(&cont[..copy_len]);
        len += copy_len;
        if match_alts(pat, inner_start, close, &next_cont[..len], input, pos) {
            return true;
        }
        return optional && match_chain(pat, next, end, cont, input, pos);
    }

    let (after_atom, atom_matches) =
        if pat[start] == b'\\' && start + 1 < end && pat[start + 1] == b'd' {
            (start + 2, pos < input.len() && input[pos].is_ascii_digit())
        } else if pat[start] == b'[' {
            let mut j = start + 1;
            let ch = input.get(pos).copied();
            let mut matched = false;
            while j < end && pat[j] != b']' {
                if j + 2 < end && pat[j + 1] == b'-' && pat[j + 2] != b']' {
                    if let Some(c) = ch
                        && c >= pat[j]
                        && c <= pat[j + 2]
                    {
                        matched = true;
                    }
                    j += 3;
                } else {
                    if ch == Some(pat[j]) {
                        matched = true;
                    }
                    j += 1;
                }
            }
            (j + 1, matched)
        } else {
            (start + 1, input.get(pos).copied() == Some(pat[start]))
        };

    let optional = after_atom < end && pat[after_atom] == b'?';
    let next = after_atom + usize::from(optional);

    if atom_matches && match_chain(pat, next, end, cont, input, pos + 1) {
        return true;
    }
    optional && match_chain(pat, next, end, cont, input, pos)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn travel_queries_and_matcher() {
        let br = by_country("br").unwrap();
        assert_eq!(br.driving_side, Some(DrivingSide::Right));
        assert_eq!(br.voltage, 127);
        assert_eq!(br.frequency, 60);
        assert!(br.plug_types.contains(&PlugType::N));
        assert!(is_emergency_number("BR", "190"));
        assert!(is_emergency_number(" us ", "9-1\t1 "));
        assert!(is_emergency_number("CZ", "158"));
        assert!(is_emergency_number("GA", "1399"));
        assert!(is_emergency_number("ET", "91"));
        assert!(is_emergency_number("ET", "911"));
        assert!(is_emergency_number("LT", "01"));
        assert!(is_emergency_number("LT", "011"));
        assert!(is_emergency_number("PK", "112"));
        assert!(is_emergency_number("PK", "1122"));
        assert!(!is_emergency_number("US", "9110"));
        assert!(!is_emergency_number("US", "+911"));

        for info in all() {
            for &num in info.emergency_numbers {
                assert!(
                    is_emergency_number(info.country, num),
                    "{}: expected emergency number {num:?} to match {:?}",
                    info.country,
                    info.emergency_pattern
                );
            }
        }

        let supplies = electrical_supplies("BR");
        assert_eq!(supplies.len(), 2);
        assert_eq!(supplies[1].voltage, 220);

        let j = socket_details(" j ").unwrap();
        assert_eq!(j.accepts, &[PlugType::C, PlugType::J]);

        assert!(plug_description("N", "pt-BR").unwrap().contains("Brasil"));
        assert!(plug_description("J", "fr").is_none());

        let usages = plug_usages("BR");
        assert_eq!(usages.len(), 2);
        assert_eq!(usages[1].status, PlugStatus::Mandatory);
    }
}
