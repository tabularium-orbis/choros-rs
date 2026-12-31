//! Offline holiday calendars and business-day calculations across supported countries
//! and subdivisions.
//!
//! Use [`for_country`] or [`for_subdivision`] to obtain a [`Calendar`]. Check
//! [`Calendar::has_coverage`] before interpreting a `false` result from
//! [`Calendar::is_holiday`]. Business-day calculations and [`Calendar::next_holiday`]
//! return [`Err`]`(`[`NoCoverage`]`)` whenever a required calendar or year has no data.
//! They count the weekend dates listed by [`Calendar::makeup_workdays`] as working days.

use std::error::Error;
use std::fmt;
use std::str::FromStr;

use crate::fold::cmp_ascii_upper;
use crate::generated_holidays::{CALENDARS, SUPPORTED_COUNTRIES, SUPPORTED_SUBDIVISIONS};

/// Day of the week.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum Weekday {
    /// Monday.
    Monday = 0,
    /// Tuesday.
    Tuesday = 1,
    /// Wednesday.
    Wednesday = 2,
    /// Thursday.
    Thursday = 3,
    /// Friday.
    Friday = 4,
    /// Saturday.
    Saturday = 5,
    /// Sunday.
    Sunday = 6,
}

impl Weekday {
    pub(crate) const fn bit(self) -> u8 {
        1u8 << (self as u8)
    }

    pub(crate) const fn from_index(index: u8) -> Self {
        match index {
            0 => Self::Monday,
            1 => Self::Tuesday,
            2 => Self::Wednesday,
            3 => Self::Thursday,
            4 => Self::Friday,
            5 => Self::Saturday,
            _ => Self::Sunday,
        }
    }
}

/// A proleptic Gregorian civil calendar date (without a time zone).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
}

/// Error returned when parsing a [`Date`] from `YYYY-MM-DD` fails.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParseDateError {
    _private: (),
}

impl fmt::Display for ParseDateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid date; expected YYYY-MM-DD")
    }
}

impl Error for ParseDateError {}

impl Date {
    /// Creates a validated civil date, returning `None` for out-of-range dates.
    pub const fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        if month < 1 || month > 12 || day < 1 || day > days_in_month(year, month) {
            return None;
        }
        Some(Self { year, month, day })
    }

    pub(crate) const fn new_unchecked(year: i32, month: u8, day: u8) -> Self {
        Self { year, month, day }
    }

    /// Four-digit calendar year.
    pub const fn year(self) -> i32 {
        self.year
    }

    /// Calendar month in `1..=12`.
    pub const fn month(self) -> u8 {
        self.month
    }

    /// Day of month in `1..=31`.
    pub const fn day(self) -> u8 {
        self.day
    }

    /// Day of the week for this civil date.
    pub const fn weekday(self) -> Weekday {
        let days = self.days_since_epoch();
        Weekday::from_index((days + 3).rem_euclid(7) as u8)
    }

    /// Returns the civil date offset by `days` calendar days.
    pub const fn add_days(self, days: i32) -> Self {
        Self::from_days_since_epoch(self.days_since_epoch() + days as i64)
    }

    /// Returns the signed number of calendar days from `other` to `self`.
    pub const fn days_since(self, other: Self) -> i64 {
        self.days_since_epoch() - other.days_since_epoch()
    }

    // Howard Hinnant's civil-date algorithms (days since 1970-01-01).
    const fn days_since_epoch(self) -> i64 {
        let y = self.year as i64 - if self.month <= 2 { 1 } else { 0 };
        let era = y.div_euclid(400);
        let yoe = (y - era * 400) as u64;
        let m = self.month as u64;
        let d = self.day as u64;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe as i64 - 719_468
    }

    const fn from_days_since_epoch(z: i64) -> Self {
        let z = z + 719_468;
        let era = z.div_euclid(146_097);
        let doe = (z - era * 146_097) as u64;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe as i64 + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let month = (if mp < 10 { mp + 3 } else { mp - 9 }) as u8;
        let year = (y + if month <= 2 { 1 } else { 0 }) as i32;
        Self { year, month, day }
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl FromStr for Date {
    type Err = ParseDateError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let err = ParseDateError { _private: () };
        let b = s.as_bytes();
        if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
            return Err(err);
        }
        if !b[0..4].iter().all(u8::is_ascii_digit)
            || !b[5..7].iter().all(u8::is_ascii_digit)
            || !b[8..10].iter().all(u8::is_ascii_digit)
        {
            return Err(err);
        }
        let year = s[0..4].parse::<i32>().map_err(|_| err.clone())?;
        let month = s[5..7].parse::<u8>().map_err(|_| err.clone())?;
        let day = s[8..10].parse::<u8>().map_err(|_| err.clone())?;
        Self::new(year, month, day).ok_or(err)
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Date {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Date {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = <String as serde::Deserialize>::deserialize(deserializer)?;
        text.parse().map_err(serde::de::Error::custom)
    }
}

const fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

const fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Scope of a published holiday.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum HolidayType {
    /// Statutory national holiday.
    National,
    /// Regional or sub-national holiday.
    Regional,
    /// Bank holiday.
    Bank,
    /// Government/public-sector holiday.
    Government,
    /// Optional day (working day for business-day calculations).
    Optional,
}

/// Provenance status of a holiday date.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum HolidayStatus {
    /// Published directly by an official schedule.
    Confirmed,
    /// Computed from statutory rules.
    Calculated,
    /// Subject to confirmation (e.g. moon sighting or pending gazette).
    Provisional,
}

/// Official source document referenced by a holiday calendar.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Source {
    /// Two-letter country code of the publisher.
    pub country: &'static str,
    /// Official source URL.
    pub url: &'static str,
    /// Publication date (`YYYY-MM-DD`) when supplied by the publisher.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub published: Option<&'static str>,
}

/// A holiday entry on a civil date.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Holiday {
    /// Civil date of the holiday.
    pub date: Date,
    /// Local-language holiday name.
    pub name: &'static str,
    /// English holiday name.
    pub english_name: &'static str,
    /// Two-letter country code.
    pub country: &'static str,
    /// Subdivision code for regional calendars.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub subdivision: Option<&'static str>,
    /// Scope of the holiday (`Optional` days are working days).
    #[cfg_attr(feature = "serde", serde(rename = "type"))]
    pub kind: HolidayType,
    /// Whether this date is a substitute/observed day.
    pub observed: bool,
    /// Additional qualification in the source language, if any.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub note: Option<&'static str>,
    /// Official source URL.
    pub source: &'static str,
    /// Whether the date is confirmed, calculated, or provisional.
    pub status: HolidayStatus,
}

/// A weekend date that the publisher turned into a working day, usually in exchange
/// for a day off next to a holiday.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct MakeupWorkday {
    /// Civil date of the working day.
    pub date: Date,
    /// Two-letter country code.
    pub country: &'static str,
    /// Subdivision code for regional calendars.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub subdivision: Option<&'static str>,
    /// The publisher's wording in the source language, such as the day off it makes up for.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub note: Option<&'static str>,
    /// Official source URL.
    pub source: &'static str,
    /// Whether the date is confirmed, calculated, or provisional.
    pub status: HolidayStatus,
}

/// Error returned when a calendar or required year has no bundled holiday data.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NoCoverage {
    code: &'static str,
    year: i32,
}

impl NoCoverage {
    /// Calendar identifier when known, or `""` for an unrecognized calendar.
    pub const fn code(&self) -> &'static str {
        self.code
    }

    /// Calendar year that lacked holiday data.
    pub const fn year(&self) -> i32 {
        self.year
    }
}

impl fmt::Display for NoCoverage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.code.is_empty() {
            write!(f, "holidays: no calendar coverage in {}", self.year)
        } else {
            write!(
                f,
                "holidays: no calendar coverage for {} in {}",
                self.code, self.year
            )
        }
    }
}

impl Error for NoCoverage {}

pub(crate) struct YearData {
    pub(crate) year: i32,
    pub(crate) holidays: &'static [Holiday],
}

pub(crate) struct CalendarData {
    pub(crate) code: &'static str,
    pub(crate) country: &'static str,
    pub(crate) subdivision: Option<&'static str>,
    pub(crate) weekend_mask: u8,
    pub(crate) coverage: &'static [i32],
    pub(crate) sources: &'static [Source],
    pub(crate) years: &'static [YearData],
    /// Sorted by date.
    pub(crate) makeup_workdays: &'static [MakeupWorkday],
}

/// A national (ISO 3166-1) or regional (ISO 3166-2) holiday calendar handle.
///
/// An unrecognized country or subdivision produces an empty calendar whose
/// [`coverage`](Calendar::coverage) is empty and whose business-day methods return
/// [`Err`]`(`[`NoCoverage`]`)`.
#[derive(Clone, Copy)]
pub struct Calendar {
    data: Option<&'static CalendarData>,
}

impl fmt::Debug for Calendar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Calendar").field(&self.code()).finish()
    }
}

impl PartialEq for Calendar {
    fn eq(&self, other: &Self) -> bool {
        self.code() == other.code()
    }
}

impl Eq for Calendar {}

fn find_calendar(code: &str) -> Option<&'static CalendarData> {
    let code = code.trim();
    if code.is_empty() || !code.is_ascii() {
        return None;
    }
    let idx = CALENDARS
        .binary_search_by(|cal| cmp_ascii_upper(cal.code, code))
        .ok()?;
    CALENDARS.get(idx)
}

/// Returns the national holiday calendar for an ISO 3166-1 alpha-2 country code.
pub fn for_country(country: &str) -> Calendar {
    let code = country.trim();
    if code.contains('-') {
        return Calendar { data: None };
    }
    Calendar {
        data: find_calendar(code),
    }
}

/// Returns the regional holiday calendar for an ISO 3166-2 subdivision code.
///
/// A subdivision calendar already includes the national holidays that apply there.
pub fn for_subdivision(code: &str) -> Calendar {
    let trimmed = code.trim();
    if !trimmed.contains('-') {
        return Calendar { data: None };
    }
    Calendar {
        data: find_calendar(trimmed),
    }
}

/// Returns the calendar for either a country (`"BR"`) or subdivision (`"DE-BY"`) code.
pub fn calendar(code: &str) -> Calendar {
    Calendar {
        data: find_calendar(code),
    }
}

/// Returns all ISO 3166-1 alpha-2 country codes with national holiday coverage, sorted.
pub fn supported_countries() -> &'static [&'static str] {
    SUPPORTED_COUNTRIES
}

/// Returns all ISO 3166-2 subdivision codes with regional holiday coverage, sorted.
pub fn supported_subdivisions() -> &'static [&'static str] {
    SUPPORTED_SUBDIVISIONS
}

impl Calendar {
    /// Canonical ISO 3166-1 or ISO 3166-2 identifier, or `""` when unrecognized.
    pub const fn code(self) -> &'static str {
        match self.data {
            Some(data) => data.code,
            None => "",
        }
    }

    /// Parent ISO 3166-1 alpha-2 country code, or `""` when unrecognized.
    pub const fn country(self) -> &'static str {
        match self.data {
            Some(data) => data.country,
            None => "",
        }
    }

    /// ISO 3166-2 subdivision code for a regional calendar, or `None`.
    pub const fn subdivision(self) -> Option<&'static str> {
        match self.data {
            Some(data) => data.subdivision,
            None => None,
        }
    }

    /// Covered calendar years in ascending order.
    pub const fn coverage(self) -> &'static [i32] {
        match self.data {
            Some(data) => data.coverage,
            None => &[],
        }
    }

    /// Reports whether this calendar has data for `year`.
    pub fn has_coverage(self, year: i32) -> bool {
        self.year_holidays(year).is_some()
    }

    /// Official sources referenced across all covered years, sorted by URL.
    pub const fn sources(self) -> &'static [Source] {
        match self.data {
            Some(data) => data.sources,
            None => &[],
        }
    }

    /// Returns all entries for `year` in date order, including `Optional` days.
    /// Returns an empty slice outside coverage.
    pub fn holidays(self, year: i32) -> &'static [Holiday] {
        self.year_holidays(year).unwrap_or(&[])
    }

    /// Returns the entry on `date` (including `Optional` days), or `None`.
    pub fn holiday_on(self, date: Date) -> Option<&'static Holiday> {
        let list = self.year_holidays(date.year)?;
        let idx = list.binary_search_by_key(&date, |h| h.date).ok()?;
        list.get(idx)
    }

    /// Reports whether `date` is a non-optional holiday in this calendar.
    /// Returns `false` outside coverage and does not count weekends.
    pub fn is_holiday(self, date: Date) -> bool {
        let Some(list) = self.year_holidays(date.year) else {
            return false;
        };
        let mut idx = list.partition_point(|h| h.date < date);
        while let Some(h) = list.get(idx) {
            if h.date != date {
                break;
            }
            if h.kind != HolidayType::Optional {
                return true;
            }
            idx += 1;
        }
        false
    }

    /// Returns the published make-up workdays of `year` in date order: weekend dates
    /// that count as working days. Returns an empty slice outside coverage and when
    /// there are none. A later year can lack them because its schedule is not
    /// published yet.
    pub fn makeup_workdays(self, year: i32) -> &'static [MakeupWorkday] {
        let list = self.all_makeup_workdays();
        let start = list.partition_point(|m| m.date.year < year);
        let end = list.partition_point(|m| m.date.year <= year);
        &list[start..end]
    }

    /// Reports whether `date` is a published make-up workday in this calendar.
    /// Returns `false` outside coverage.
    pub fn is_makeup_workday(self, date: Date) -> bool {
        self.all_makeup_workdays()
            .binary_search_by_key(&date, |m| m.date)
            .is_ok()
    }

    /// Returns the first non-optional holiday strictly after `date`.
    /// Returns [`Err`]`(`[`NoCoverage`]`)` when it reaches a year without data.
    pub fn next_holiday(self, date: Date) -> Result<&'static Holiday, NoCoverage> {
        let mut year = date.year;
        loop {
            let list = self.require_year(year)?;
            let start = if year == date.year {
                list.partition_point(|h| h.date <= date)
            } else {
                0
            };
            if let Some(found) = list[start..]
                .iter()
                .find(|h| h.kind != HolidayType::Optional)
            {
                return Ok(found);
            }
            year += 1;
        }
    }

    /// Returns all entries in `[start, end)` in ascending date order, including
    /// `Optional` days. Reversed dates cover `[end, start)`.
    pub fn between(self, start: Date, end: Date) -> Result<Vec<&'static Holiday>, NoCoverage> {
        let (a, b) = if end < start {
            (end, start)
        } else {
            (start, end)
        };
        let last_year = if a == b { a.year } else { b.add_days(-1).year };
        for year in a.year..=last_year {
            self.require_year(year)?;
        }
        if a == b {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for year in a.year..=last_year {
            let list = self.require_year(year)?;
            for h in list {
                if h.date >= a && h.date < b {
                    out.push(h);
                }
            }
        }
        Ok(out)
    }

    /// Reports whether `date` is a working day: not a non-optional holiday, and either
    /// outside the country's weekend or a make-up workday.
    pub fn is_business_day(self, date: Date) -> Result<bool, NoCoverage> {
        let data = self.require_data(date.year)?;
        let _ = self.require_year(date.year)?;
        Ok(self.is_open(data, date) && !self.is_holiday(date))
    }

    /// Returns the first working day strictly after `date`.
    pub fn next_business_day(self, date: Date) -> Result<Date, NoCoverage> {
        self.add_business_days(date, 1)
    }

    /// Moves `days` working days from `date`, excluding `date`.
    /// Every visited year (including `date.year()`) must have coverage.
    pub fn add_business_days(self, mut date: Date, mut days: i32) -> Result<Date, NoCoverage> {
        let data = self.require_data(date.year)?;
        let _ = self.require_year(date.year)?;
        let step = if days < 0 { -1 } else { 1 };
        while days != 0 {
            loop {
                date = date.add_days(step);
                if self.is_open(data, date) {
                    break;
                }
            }
            let _ = self.require_year(date.year)?;
            if !self.is_holiday(date) {
                days -= step;
            }
        }
        Ok(date)
    }

    /// Counts working days in `[start, end)`. Reversing the dates negates the count.
    /// Every year intersecting the half-open range (or `start.year()` when equal)
    /// must have coverage.
    pub fn business_days_between(self, start: Date, end: Date) -> Result<i32, NoCoverage> {
        let data = self.require_data(start.year)?;
        if start == end {
            let _ = self.require_year(start.year)?;
            return Ok(0);
        }
        let (a, b, sign) = if end < start {
            (end, start, -1)
        } else {
            (start, end, 1)
        };
        let last_year = b.add_days(-1).year;
        let mut excluded: i64 = 0;
        for year in a.year..=last_year {
            let list = self.require_year(year)?;
            let mut prev: Option<Date> = None;
            for h in list {
                if h.kind == HolidayType::Optional || prev == Some(h.date) {
                    continue;
                }
                prev = Some(h.date);
                if h.date >= a && h.date < b && !is_weekend(data.weekend_mask, h.date) {
                    excluded += 1;
                }
            }
        }
        let weekdays = count_non_weekend_days(data.weekend_mask, a, b);
        let makeup = data
            .makeup_workdays
            .iter()
            .filter(|m| m.date >= a && m.date < b)
            .count() as i64;
        Ok((sign * (weekdays - excluded + makeup)) as i32)
    }

    fn all_makeup_workdays(self) -> &'static [MakeupWorkday] {
        self.data.map_or(&[], |data| data.makeup_workdays)
    }

    /// Reports whether `date` is outside the weekend or a make-up workday.
    fn is_open(self, data: &CalendarData, date: Date) -> bool {
        !is_weekend(data.weekend_mask, date) || self.is_makeup_workday(date)
    }

    fn require_data(self, year: i32) -> Result<&'static CalendarData, NoCoverage> {
        self.data.ok_or(NoCoverage { code: "", year })
    }

    fn year_holidays(self, year: i32) -> Option<&'static [Holiday]> {
        let data = self.data?;
        let idx = data.years.binary_search_by_key(&year, |y| y.year).ok()?;
        Some(data.years[idx].holidays)
    }

    fn require_year(self, year: i32) -> Result<&'static [Holiday], NoCoverage> {
        let data = self.require_data(year)?;
        self.year_holidays(year).ok_or(NoCoverage {
            code: data.code,
            year,
        })
    }
}

const fn is_weekend(weekend_mask: u8, date: Date) -> bool {
    (weekend_mask & date.weekday().bit()) != 0
}

fn count_non_weekend_days(weekend_mask: u8, start: Date, end: Date) -> i64 {
    let total = end.days_since(start);
    let full_weeks = total / 7;
    let rem = (total % 7) as u8;
    let workdays_per_week = i64::from(7 - (weekend_mask & 0x7f).count_ones());
    let mut count = full_weeks * workdays_per_week;
    let start_wd = start.weekday() as u8;
    for offset in 0..rem {
        let wd = (start_wd + offset) % 7;
        if (weekend_mask & (1u8 << wd)) == 0 {
            count += 1;
        }
    }
    count
}

/// Returns covered years for a country's national calendar.
pub fn coverage(country: &str) -> &'static [i32] {
    for_country(country).coverage()
}

/// Reports whether a country's national calendar covers `year`.
pub fn has_coverage(country: &str, year: i32) -> bool {
    for_country(country).has_coverage(year)
}

/// Returns all entries for a country's national calendar in `year`.
pub fn by_country(country: &str, year: i32) -> &'static [Holiday] {
    for_country(country).holidays(year)
}

/// Returns the national holiday entry on `date`, including `Optional` days.
pub fn holiday_on(country: &str, date: Date) -> Option<&'static Holiday> {
    for_country(country).holiday_on(date)
}

/// Reports whether `date` is a non-optional national holiday in `country`.
pub fn is_holiday(country: &str, date: Date) -> bool {
    for_country(country).is_holiday(date)
}

/// Returns the published make-up workdays of `country`'s national calendar in `year`.
pub fn makeup_workdays(country: &str, year: i32) -> &'static [MakeupWorkday] {
    for_country(country).makeup_workdays(year)
}

/// Reports whether `date` is a published make-up workday in `country`'s national calendar.
pub fn is_makeup_workday(country: &str, date: Date) -> bool {
    for_country(country).is_makeup_workday(date)
}

/// Returns the first non-optional national holiday strictly after `date`.
pub fn next_holiday(country: &str, date: Date) -> Result<&'static Holiday, NoCoverage> {
    for_country(country).next_holiday(date)
}

/// Returns national holiday entries in `[start, end)` for `country`.
pub fn between(country: &str, start: Date, end: Date) -> Result<Vec<&'static Holiday>, NoCoverage> {
    for_country(country).between(start, end)
}

/// Reports whether `date` is a working day under `country`'s national calendar.
pub fn is_business_day(country: &str, date: Date) -> Result<bool, NoCoverage> {
    for_country(country).is_business_day(date)
}

/// Returns the first working day strictly after `date` under `country`'s national calendar.
pub fn next_business_day(country: &str, date: Date) -> Result<Date, NoCoverage> {
    for_country(country).next_business_day(date)
}

/// Moves `days` working days from `date` under `country`'s national calendar.
pub fn add_business_days(country: &str, date: Date, days: i32) -> Result<Date, NoCoverage> {
    for_country(country).add_business_days(date, days)
}

/// Counts working days in `[start, end)` under `country`'s national calendar.
pub fn business_days_between(country: &str, start: Date, end: Date) -> Result<i32, NoCoverage> {
    for_country(country).business_days_between(start, end)
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn day(day: u8) -> Date {
        Date::new_unchecked(2026, 1, day)
    }

    static MAKEUP: MakeupWorkday = MakeupWorkday {
        date: day(10),
        country: "HU",
        subdivision: None,
        note: None,
        source: "https://example.org",
        status: HolidayStatus::Confirmed,
    };

    // January 2026 with Saturday 10 as a working day, independent of the bundled data.
    static DATA: CalendarData = CalendarData {
        code: "HU",
        country: "HU",
        subdivision: None,
        weekend_mask: 0x60,
        coverage: &[2026],
        sources: &[],
        years: &[YearData {
            year: 2026,
            holidays: &[],
        }],
        makeup_workdays: &[MAKEUP],
    };

    #[test]
    fn makeup_workdays_are_working_days() {
        let cal = Calendar { data: Some(&DATA) };
        let (friday, saturday, sunday, monday) = (day(9), day(10), day(11), day(12));

        assert_eq!(cal.makeup_workdays(2026), [MAKEUP]);
        assert!(cal.makeup_workdays(2025).is_empty());
        assert!(cal.makeup_workdays(2027).is_empty());
        assert!(cal.is_makeup_workday(saturday));
        assert!(!cal.is_makeup_workday(sunday));
        assert!(!cal.is_holiday(saturday));

        assert_eq!(cal.is_business_day(saturday), Ok(true));
        assert_eq!(cal.is_business_day(sunday), Ok(false));
        assert_eq!(cal.next_business_day(friday), Ok(saturday));
        assert_eq!(cal.next_business_day(saturday), Ok(monday));
        assert_eq!(cal.add_business_days(monday, -1), Ok(saturday));
        assert_eq!(cal.add_business_days(monday, -2), Ok(friday));
        assert_eq!(cal.business_days_between(friday, monday), Ok(2));
        assert_eq!(cal.business_days_between(monday, friday), Ok(-2));
        assert_eq!(cal.business_days_between(friday, saturday), Ok(1));
    }

    #[test]
    fn unknown_calendars_have_no_makeup_workdays() {
        assert!(makeup_workdays("ZZ", 2026).is_empty());
        assert!(!is_makeup_workday("ZZ", day(10)));
    }
}
