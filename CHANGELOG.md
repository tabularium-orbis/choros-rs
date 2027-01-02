# Changelog

All notable changes to this crate are documented in this file. Versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [1.7.0] - 2027-01-02

### Added

- Greece (`GR`): Clean Monday, Good Friday, Holy Saturday and Whit Monday for 2026–2030, with kind `HolidayType::Government` because only public services must close.
- Mexico (`MX`): Maundy Thursday, Good Friday, November 2 and December 12 for 2026–2030, with kind `HolidayType::Bank` because only financial institutions must close. Dates for 2026–2027 have status `HolidayStatus::Confirmed` from the yearly CNBV orders and later years have status `HolidayStatus::Calculated`.

### Changed

- Updated bundled data export to `v1.20270102.0`.
- `is_holiday` now returns `true` on the added `GR` and `MX` dates, and business-day functions skip them. Filter by `kind` to keep only `HolidayType::National` holidays.

## [1.6.0] - 2027-01-01

### Added

- France: 11 regional calendars (`FR-*`) for 2026–2031. Alsace-Moselle adds Good Friday and December 26, and Guadeloupe, Martinique, French Guiana, Réunion, Mayotte, Saint-Barthélemy and Saint-Martin add their abolition of slavery day.
- New Zealand: calendars for all 17 regions (`NZ-*`) for 2026–2030 with provincial anniversary days. Days observed in only part of a region have type `HolidayType::Optional`.
- The holiday catalog now covers 141 subdivisions.

### Changed

- Updated bundled data export to `v1.20270101.1`.

### Fixed

- `US`, `GB`, `GB-*` and `NZ` calendars now list a holiday's own date when it falls on a weekend, as well as its substitute day. `is_holiday` returned false for Christmas Day 2027 and New Year's Day 2028 in these calendars. The added dates have status `HolidayStatus::Calculated` and are not `observed`. Business-day results do not change, but `holidays`, `between` and `next_holiday` now include these dates.

## [1.5.0] - 2027-01-01

### Added

- Saudi Arabia (`SA`) private and non-profit sector holidays for 2026–2027 under Article 24 of the Labor Law implementing regulations. Eid al-Adha 2027 is marked `Calculated` pending official moon sighting.
- Philippines (`PH`) nationwide regular and special non-working holidays for 2026–2027 under Proclamations 1006, 1189, 1264, and 1427. The 2027 Eid dates are `Provisional` estimates. Local holidays are excluded.
- Thailand (`TH`) national and government holidays for 2026–2027, including Bank of Thailand substitute dates and provisional 2027 government-only dates.
- The holiday catalog now covers 57 countries.

### Changed

- The generator accepts data exports that list iso-codes by commit only, without a release number.
- Updated bundled data export to `v1.20270101.0`.

## [1.4.0] - 2026-12-31

### Added

- China (`CN`) national holidays for 2026–2027 from State Council General Office notices (`国办发明电〔2025〕7号` and `国办发明电〔2026〕10号`), including 6 make-up workdays in 2026 and 5 in 2027.
- Russia (`RU`) statutory non-working holidays under Labor Code Art. 112 with transferred rest days for 2026 (Decree No. 1466) and 2027 (Decree No. 1187), including the Saturday `2027-02-20` make-up workday.
- Iran (`IR`) public holidays for 2026–2027 from the University of Tehran Institute of Geophysics official calendar (1405/1406 SH), with fixed solar dates and 2026 lunar dates marked `Confirmed` and 2027 lunar dates marked `Calculated` pending official moon sighting.
- The holiday catalog now covers 54 countries.

### Changed

- Updated bundled data export to `v1.20261231.4`.

## [1.3.1] - 2026-12-31

### Changed

- Updated bundled data export to `v1.20261231.3`, adding Hungary (`HU`) 2026 rest days (January 2 and August 21) and Saturday make-up workdays (January 10 and August 8) from 10/2025. (IV. 30.) NGM rendelet, along with conformance cases for `holidays.makeup_workdays` and `holidays.is_makeup_workday`.

## [1.3.0] - 2026-12-31

### Added

- Make-up workdays: weekend dates that a government turns into working days. `Calendar::makeup_workdays` and `Calendar::is_makeup_workday`, with matching functions in `holidays`, list and check them as `MakeupWorkday` records. The bundled data has none yet.
- Paraguay (`PY`) and Bolivia (`BO`) national holidays for 2026–2030, calculated from statute, with the 2026 transfers and extra holidays set by decree. The holiday catalog now covers 51 countries.

### Changed

- `is_business_day`, `next_business_day`, `add_business_days` and `business_days_between` count make-up workdays as working days.
- The generator reads data exports with `schema_version` 1 or 2.
- Updated bundled data export to `v1.20261231.2`.

## [1.2.0] - 2026-12-31

### Added

- Hong Kong (`HK`) general holidays for 2025–2027 from the government's 1823 calendar feed.
- Uruguay (`UY`) national holidays for 2026–2030. Paid holidays close business days; other national holidays, including Carnival and Tourism Week, are optional. The holiday catalog now covers 49 countries.

### Changed

- Updated bundled data export to `v1.20261231.1`.

## [1.1.0] - 2026-12-31

### Added

- Optional `serde` feature. Catalog records, `AddressInput` and `PhoneNumber` implement `Serialize`; enums, `Date`, `Tag`, `WeightedTag`, `Coordinates`, `ElectricalSupply`, `PlugVariant` and `AddressIssue` also implement `Deserialize`. Field names and values follow the Choros data export. Default builds still have no dependencies.

## [1.0.1] - 2026-12-31

### Changed

- Updated bundled data export to `v1.20261231.0`, confirming Brazil's 2027 national holiday calendar from Portaria MGI nº 10.334/2026 (all 20 Art. 1º entries, including `Dia do Servidor Público federal` observed on `2027-11-01` and the two Brasília-scoped Presidential Inauguration optional days on `2027-01-04` and `2027-01-05`).

## [1.0.0] - 2026-12-30

### Changed

- First stable `1.0.0` release with full 15-catalog parity against Choros `v1.20261230.1` (4,823 conformance vectors across 112 functions), zero runtime dependencies, Rust 1.85 MSRV, and static `.rodata` tables.
- Enabled `#![warn(missing_docs)]` and documented all public types, fields, and enum variants across every module.
- Marked catalog-backed structs and enums `#[non_exhaustive]` (`group::Category`, `locale::{LanguageStatus, LanguageScope, LanguageType}`, `names::Entry`, `travel::PlugType`) and re-exported `HolidaySource`, `ParseDateError`, and `NameEntry` at the crate root.
- Updated `Cargo.toml` description and `README.md` for full 15-catalog parity.

## [0.9.0] - 2026-12-30

### Added

- The `address` module (`all`, `by_country`, `requires_field`, `subdivisions`, `by_subdivision`, `validate_postal_code`, `validate_subdivision_postal_code`, `render`, `render_latin`, and `validate`) backed by static `.rodata` tables from Google Address Data Service (`libaddressinput`, CC BY 4.0) and the shared zero-dependency pattern matcher.
- `search::subdivisions(query, countries)` for ranked, typo-tolerant ISO 3166-2 and `libaddressinput` subdivision lookup with optional country filtering and local-suffix matching.
- Updated bundled data export to `v1.20261230.1`, completing 15/15 catalog parity with the Go library (4,823 conformance cases across 112 functions).
- Declared `CC-BY-4.0` in SPDX package license metadata alongside `LICENSES/CC-BY-4.0.txt` and `NOTICE` attribution.

## [0.8.0] - 2026-12-30

### Added

- The `phone` module (`all`, `by_country`, `validate_national`, `validate_e164`, `classify`, `format_e164`, `format_national`, `format_international`, `format_dialing`, `parse_e164`, `parse_e164_candidates`, `parse`, `parse_with_extension`, and `format_rfc3966`) backed by static `.rodata` tables across 243 territories and a shared zero-dependency, zero-allocation pattern matcher.
- Updated bundled data export to `v1.20261230.0`, including 329 `phone.*` conformance cases (4,669 total across 102 functions).

## [0.7.0] - 2026-12-29

### Added

- The `geo` module (`neighbors`, `neighbor_countries`, `shares_border`, `has_land_borders`, `is_landlocked`, `landlocked`, `distance_km`, `distance_miles`, `bearing`, and `nearest`), plus `Coordinates::distance_miles` and `Coordinates::bearing`.
- The `historic` module (`all`, `by_code`, `by_former_alpha2`, and `by_successor`) covering ISO 3166-3 formerly used country codes.
- The `preferences` module (`all`, `by_country`, `is_weekend`, `is_business_day`, `next_business_day`, `add_business_days`, `add_business_days_fn`, and `business_days_between`) covering CLDR regional defaults.
- The `travel` module (`all`, `by_country`, `by_driving_side`, `by_plug_type`, `is_emergency_number`, `electrical_supplies`, `plug_details`, `plug_description`, `socket_details`, and `plug_usages`) with a zero-dependency, zero-allocation emergency-number matcher.
- Updated bundled data export to `v1.20261229.5`, including 603 new conformance cases (4,340 total across 89 functions).

## [0.6.0] - 2026-12-29

### Added

- The `group` module (`all`, `by_code`, `members`, `member_countries`, `is_member`, `by_country`, and `by_category`) covering 24 geopolitical, economic, customs, military, and regional groupings.
- The `locale` module (`all_languages`, `all_scripts`, `by_language`, `by_script`, `likely_script`, `by_country`, `spoken_in`, `official_in`, `parse_bcp47`, `parse_accept_language`, `match_accept_language`, and `Tag` UTS #35 `maximize`/`minimize`/direction) covering 7,989 ISO 639 languages and 226 ISO 15924 scripts.
- Extended `names` with `group`, `language`, `script`, and `native_language`, and extended `search` with `languages`, `scripts`, and `groups`.
- Updated bundled data export to `v1.20261229.4`, including 390 new conformance cases (3,737 total across 62 functions).

## [0.5.0] - 2026-12-29

### Added

- The `search` module (`countries`, `currencies`, and `timezones`) for ranked, typo-tolerant multilingual lookup backed by static pre-folded `.rodata` tables with exact identifier, symbol, TLD, flag, and calling-code precedence.
- Updated bundled data export to `v1.20261229.3`, including 136 ranked search conformance cases.

## [0.4.0] - 2026-12-29

### Added

- The `names` module for localized country names, short forms, endonyms, region names, currency names and symbols, and timezone cities. Use `supported_locales()` to list available locales and `country_entry()` to access alternate forms.
- Updated bundled data export to `v1.20261229.2`, including 89 localized name conformance cases.

## [0.3.0] - 2026-12-29


### Added
- The `timezone` module (`Zone`, `all`, `is_valid`, `by_id`, `canonical`, `resolve`, `is_alias`, `aliases`, `countries_for`, `by_country`, `from_windows`, `to_windows`, `nearest`) covering 312 canonical IANA zones, 237 legacy aliases, and 141 CLDR Windows timezone mappings, plus `Coordinates::distance_km`.
- Updated bundled data export to `v1.20261229.1`.

## [0.2.0] - 2026-12-29

### Added
- The `holidays` module, with zero-dependency civil `Date`, `Weekday`, `Calendar`, `Holiday`, `HolidayType`, `HolidayStatus`, `Source`, and `NoCoverage` across 47 countries and 113 subdivisions, verified against the Go conformance suite.

## [0.1.0] - 2026-12-29

### Added
- The `country` and `currency` modules, with ISO 3166-1 and ISO 4217 lookups by code.
- `country::by_name` and `currency::by_name`, ignoring case and Latin diacritics. A country matches its name, official name and aliases.
- `DATA_VERSION`, the Choros release that the bundled data comes from.
- Kosovo, under its user-assigned code `XK`. It has no ISO numeric code, so its `numeric` is empty.
- Full country records: aliases, demonym, capital, region, currencies, languages, calling codes, top-level domain, IOC, FIFA and vehicle codes, and whether the country is independent.
- Country `coordinates`: position of the country's primary time zone city (such as São Paulo for Brazil, Sydney for Australia, Moscow for Russia). Bouvet Island and Heard Island and McDonald Islands have none.
- Currency symbols, decimal places and the countries that use each currency.
- The `subdivision` module, with ISO 3166-2 lookups by code, country, name, category and parent.

### Changed
- Country and currency lookups moved from the crate root into the `country` and `currency` modules: `by_alpha2` is `country::by_alpha2`, `by_country_numeric` is `country::by_numeric`, `by_currency_code` is `currency::by_code`, `by_currency_numeric` is `currency::by_numeric`, and `countries` and `currencies` are `country::all` and `currency::all`.
- Country and currency code lookups ignore surrounding space, as subdivision lookups do.
- Data comes from the Choros data export `v1.20261229.0` instead of separate ISO snapshots. Countries are now sorted by two-letter code, and lookups use generated static sorted index tables with zero-allocation ASCII code comparisons.
- Choros-authored code is licensed under Apache-2.0 instead of MIT. Bundled ISO data stays under LGPL-2.1-or-later, and the bundled Unicode CLDR data is under Unicode-3.0.
- `Country` implements `PartialEq` but no longer `Eq`, because its coordinates are floating-point numbers.
- `Country` and `Currency` are `#[non_exhaustive]`, so new fields are not a breaking change.
- The minimum supported Rust version is declared as 1.85.
