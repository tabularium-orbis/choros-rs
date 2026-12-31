//! Unicode CLDR regional defaults per country (measurement, temperature, paper,
//! currency/number formatting, clock, date order/format, calendar, numbering
//! system, week start, and weekend days) plus weekend-based business-day math.
//!
//! Business-day helpers here skip only the country's CLDR weekend. Use
//! [`add_business_days_fn`] for custom closures or [`crate::holidays`] for
//! bundled holiday calendars.

use crate::fold::cmp_ascii_upper;
use crate::generated_preferences::PREFERENCES;
use crate::holidays::{Date, Weekday};

/// Default measurement system for a country.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MeasurementSystem {
    /// Metric (SI).
    #[cfg_attr(feature = "serde", serde(rename = "metric"))]
    Metric,
    /// US customary units.
    #[cfg_attr(feature = "serde", serde(rename = "US"))]
    Us,
    /// UK imperial/mixed units.
    #[cfg_attr(feature = "serde", serde(rename = "UK"))]
    Uk,
}

impl MeasurementSystem {
    /// Returns the wire name (`"metric"`, `"US"`, or `"UK"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Metric => "metric",
            Self::Us => "US",
            Self::Uk => "UK",
        }
    }
}

/// Default temperature scale for a country.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum TemperatureUnit {
    /// Degrees Celsius.
    Celsius,
    /// Degrees Fahrenheit.
    Fahrenheit,
}

impl TemperatureUnit {
    /// Returns `"celsius"` or `"fahrenheit"`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Celsius => "celsius",
            Self::Fahrenheit => "fahrenheit",
        }
    }
}

/// Default paper size for a country.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PaperSize {
    /// ISO 216 A4.
    A4,
    /// North American US Letter.
    #[cfg_attr(feature = "serde", serde(rename = "US-Letter"))]
    UsLetter,
}

impl PaperSize {
    /// Returns `"A4"` or `"US-Letter"`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::A4 => "A4",
            Self::UsLetter => "US-Letter",
        }
    }
}

/// Preferred clock format (12-hour vs 24-hour).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HourCycle {
    /// 12-hour clock.
    #[cfg_attr(feature = "serde", serde(rename = "12h"))]
    H12,
    /// 24-hour clock.
    #[cfg_attr(feature = "serde", serde(rename = "24h"))]
    H24,
}

impl HourCycle {
    /// Returns `"12h"` or `"24h"`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::H12 => "12h",
            Self::H24 => "24h",
        }
    }
}

/// Component ordering in short numeric dates.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "UPPERCASE"))]
pub enum DateOrder {
    /// Day-Month-Year.
    Dmy,
    /// Month-Day-Year.
    Mdy,
    /// Year-Month-Day.
    Ymd,
}

impl DateOrder {
    /// Returns `"DMY"`, `"MDY"`, or `"YMD"`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dmy => "DMY",
            Self::Mdy => "MDY",
            Self::Ymd => "YMD",
        }
    }
}

/// CLDR default calendar system for a country.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum CalendarSystem {
    /// Gregorian calendar.
    Gregorian,
    /// Thai Buddhist calendar.
    Buddhist,
    /// Persian (Solar Hijri) calendar.
    Persian,
}

impl CalendarSystem {
    /// Returns `"gregorian"`, `"buddhist"`, or `"persian"`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Gregorian => "gregorian",
            Self::Buddhist => "buddhist",
            Self::Persian => "persian",
        }
    }
}

/// CLDR default decimal numbering system for a country.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum NumberingSystem {
    /// Western Arabic / Latin digits (`latn`).
    #[cfg_attr(feature = "serde", serde(rename = "latn"))]
    Latin,
    /// Eastern Arabic-Indic digits (`arab`).
    #[cfg_attr(feature = "serde", serde(rename = "arab"))]
    Arabic,
    /// Extended Arabic-Indic digits (`arabext`).
    #[cfg_attr(feature = "serde", serde(rename = "arabext"))]
    ArabicExt,
    /// Bengali digits (`beng`).
    #[cfg_attr(feature = "serde", serde(rename = "beng"))]
    Bengali,
    /// Devanagari digits (`deva`).
    #[cfg_attr(feature = "serde", serde(rename = "deva"))]
    Devanagari,
    /// Myanmar digits (`mymr`).
    #[cfg_attr(feature = "serde", serde(rename = "mymr"))]
    Myanmar,
}

impl NumberingSystem {
    /// Returns the CLDR numbering system identifier (such as `"latn"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Latin => "latn",
            Self::Arabic => "arab",
            Self::ArabicExt => "arabext",
            Self::Bengali => "beng",
            Self::Devanagari => "deva",
            Self::Myanmar => "mymr",
        }
    }
}

/// CLDR regional defaults for a country or territory.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Preferences {
    /// ISO 3166-1 alpha-2 country code.
    pub country: &'static str,
    /// CLDR preferred primary language code, when present.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub preferred_language: Option<&'static str>,
    /// Default measurement system.
    pub measurement_system: MeasurementSystem,
    /// Default temperature unit.
    pub temperature_unit: TemperatureUnit,
    /// Default paper size.
    pub paper_size: PaperSize,
    /// CLDR standard currency pattern for Latin digits.
    pub currency_pattern: &'static str,
    /// Decimal separator character(s).
    pub decimal_separator: &'static str,
    /// Grouping (thousands) separator character(s).
    pub group_separator: &'static str,
    /// Preferred clock hour cycle.
    pub hour_cycle: HourCycle,
    /// Short numeric date component ordering.
    pub date_order: DateOrder,
    /// CLDR short date pattern.
    pub date_format: &'static str,
    /// Default calendar system.
    pub calendar: CalendarSystem,
    /// Default numbering system.
    pub numbering_system: NumberingSystem,
    /// First day of the week.
    pub first_day_of_week: Weekday,
    /// First day of the weekend.
    pub weekend_start: Weekday,
    /// Last day of the weekend (inclusive).
    pub weekend_end: Weekday,
}

/// Returns all country regional preferences, sorted by country code.
pub fn all() -> &'static [Preferences] {
    PREFERENCES
}

/// Finds the CLDR regional preferences for `country`, ignoring surrounding
/// space and ASCII case.
pub fn by_country(country: &str) -> Option<&'static Preferences> {
    let code = country.trim();
    if code.is_empty() || !code.is_ascii() {
        return None;
    }
    let idx = PREFERENCES
        .binary_search_by(|p| cmp_ascii_upper(p.country, code))
        .ok()?;
    PREFERENCES.get(idx)
}

#[derive(Clone, Copy)]
struct Weekend {
    start: u8,
    length: u8,
}

impl Weekend {
    fn for_country(country: &str) -> Self {
        if let Some(p) = by_country(country) {
            let start = p.weekend_start as u8;
            let end = p.weekend_end as u8;
            let length = (end + 7 - start) % 7 + 1;
            Self { start, length }
        } else {
            Self {
                start: Weekday::Saturday as u8,
                length: 2,
            }
        }
    }

    const fn includes(self, day: Weekday) -> bool {
        (day as u8 + 7 - self.start) % 7 < self.length
    }

    const fn workdays_per_week(self) -> i64 {
        (7 - self.length) as i64
    }
}

/// Reports whether `date` falls on a CLDR weekend in `country`.
/// Unknown countries fall back to Saturday and Sunday.
pub fn is_weekend(country: &str, date: Date) -> bool {
    Weekend::for_country(country).includes(date.weekday())
}

/// Reports whether `date` falls outside `country`'s CLDR weekend.
pub fn is_business_day(country: &str, date: Date) -> bool {
    !is_weekend(country, date)
}

/// Returns the first business day strictly after `date`.
pub fn next_business_day(country: &str, date: Date) -> Date {
    add_business_days(country, date, 1)
}

/// Moves `n` working days forward or backward from `date`, excluding `date`.
/// Zero leaves `date` unchanged.
pub fn add_business_days(country: &str, date: Date, n: i32) -> Date {
    if n == 0 {
        return date;
    }
    let w = Weekend::for_country(country);
    let step: i64 = if n > 0 { 1 } else { -1 };
    let work = w.workdays_per_week();
    let n64 = n as i64;
    let weeks = (n64 - step) / work;
    let mut remaining = n64 - weeks * work;
    let mut days = weeks * 7;
    let mut day = date.weekday() as i64;
    while remaining != 0 {
        days += step;
        day = (day + step).rem_euclid(7);
        if !w.includes(Weekday::from_index(day as u8)) {
            remaining -= step;
        }
    }
    date.add_days(days as i32)
}

/// Moves `n` working days forward or backward from `date`, skipping both
/// weekends and dates for which `is_holiday` returns `true`.
///
/// Returns `None` after 3,660 consecutive rejected working days.
pub fn add_business_days_fn<F>(
    country: &str,
    mut date: Date,
    mut n: i32,
    mut is_holiday: F,
) -> Option<Date>
where
    F: FnMut(Date) -> bool,
{
    if n == 0 {
        return Some(date);
    }
    let step = if n > 0 { 1 } else { -1 };
    let mut rejected = 0u32;
    while n != 0 {
        date = add_business_days(country, date, step);
        if is_holiday(date) {
            rejected += 1;
            if rejected == 3_660 {
                return None;
            }
            continue;
        }
        rejected = 0;
        n -= step;
    }
    Some(date)
}

/// Counts non-weekend dates from `start` (inclusive) to `end` (exclusive).
/// Reversing the dates negates the result.
pub fn business_days_between(country: &str, start: Date, end: Date) -> i64 {
    let (a, b, sign) = if end < start {
        (end, start, -1i64)
    } else {
        (start, end, 1i64)
    };
    let days = b.days_since(a);
    let w = Weekend::for_country(country);
    let mut total = (days / 7) * w.workdays_per_week();
    let start_wd = a.weekday() as u8;
    for i in 0..(days % 7) as u8 {
        if !w.includes(Weekday::from_index((start_wd + i) % 7)) {
            total += 1;
        }
    }
    sign * total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferences_and_business_days() {
        let br = by_country("br").unwrap();
        assert_eq!(br.measurement_system, MeasurementSystem::Metric);
        assert_eq!(br.first_day_of_week, Weekday::Sunday);
        assert_eq!(br.weekend_start, Weekday::Saturday);
        assert_eq!(br.weekend_end, Weekday::Sunday);

        let fri = Date::new(2024, 3, 1).unwrap();
        assert!(is_weekend("SA", fri));
        assert!(!is_weekend("US", fri));
        assert_eq!(next_business_day("US", fri), Date::new(2024, 3, 4).unwrap());

        let mon = Date::new(2025, 1, 6).unwrap();
        let prev = add_business_days_fn("US", mon, -2, |d| d.day() == 3).unwrap();
        assert_eq!(prev, Date::new(2025, 1, 1).unwrap());
        assert!(add_business_days_fn("US", mon, 1, |_| true).is_none());
    }
}
