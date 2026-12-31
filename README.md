<p align="center">
  <a href="https://github.com/tabularium-orbis">
    <picture>
      <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/tabularium-orbis/.github/main/brand/banners/choros-rs-light.png">
      <img src="https://raw.githubusercontent.com/tabularium-orbis/.github/main/brand/banners/choros-rs-dark.png" width="100%" alt="Choros for Rust, by Tabularium Orbis">
    </picture>
  </a>
</p>

<h1 align="center">Choros for Rust</h1>

[![Crates.io](https://img.shields.io/crates/v/choros.svg)](https://crates.io/crates/choros)
[![docs.rs](https://docs.rs/choros/badge.svg)](https://docs.rs/choros)
[![CI](https://github.com/tabularium-orbis/choros-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/tabularium-orbis/choros-rs/actions/workflows/ci.yml)
[![MSRV](https://img.shields.io/badge/rustc-1.85%2B-orange.svg)](https://www.rust-lang.org/)
[![Zero Dependencies](https://img.shields.io/badge/dependencies-0-brightgreen.svg)](#)

A zero-dependency Rust library built from a pinned Choros data export. It
provides offline lookups across 15 catalogs — countries, currencies,
subdivisions, holidays, timezones, localized names, groups, locales, search,
geography, historic codes, regional preferences, travel, phone numbers, and
postal addresses — backed by static tables with zero initialization overhead.

## Installation

Requires Rust 1.85 or later.

```sh
cargo add choros
```

### Serde

The optional `serde` feature serializes catalog records with the field names and
values of the Choros data export. Absent values are omitted, except a missing
currency symbol, which is `""`. Countries also carry their `flag`, and holidays
their `country` and `subdivision`.

```sh
cargo add choros --features serde
```

Enums and value types such as `Date`, `Tag` and `Coordinates` also implement
`Deserialize`. Catalog records borrow static data, so they only implement
`Serialize`: store a code and look the record up again. Dates are `YYYY-MM-DD`
strings and weekdays are lowercase names, unlike the Go library's JSON encoding,
which uses timestamps and numbers.

## Example

```rust
use choros::{country, currency, subdivision};

let brazil = country::by_alpha2("br").unwrap();
assert_eq!(brazil.name, "Brazil");
assert_eq!(brazil.numeric, "076");
assert_eq!(brazil.capital, Some("Brasília"));
assert_eq!(brazil.calling_codes, ["55"]);
assert_eq!(country::by_name("Cote d'Ivoire").unwrap().alpha2, "CI");

let usd = currency::by_code("usd").unwrap();
assert_eq!(usd.name, "US Dollar");
assert_eq!(usd.minor_units, 2);

let sao_paulo = subdivision::by_name("BR", "Sao Paulo").unwrap();
assert_eq!(sao_paulo.code, "BR-SP");
```

Countries cover ISO 3166-1 plus Kosovo, under its user-assigned code `XK`. Kosovo
has no ISO numeric code, so its `numeric` is empty. `DATA_VERSION` is the Choros
release that the data comes from.

Country records also hold the region, languages, currencies, top-level domain, and
Olympic, FIFA and vehicle codes. `Currency::minor_units` follows Unicode CLDR where
available, which can differ from ISO 4217: the Hungarian forint has 0, not 2.

`Country::coordinates` is the position of the country's primary time zone city (for
Brazil it is São Paulo; for Australia, Sydney; for Russia, Moscow). It is `None` for
two uninhabited territories without a time zone, `BV` and `HM`.

The `country` module has `by_alpha2`, `by_alpha3`, `by_numeric` and `by_name`, and the
`currency` module has `by_code`, `by_numeric` and `by_name`. In every module, `all`
returns the records sorted by code. Code lookups ignore surrounding space and ASCII
letter case. Name lookups ignore case and Latin diacritics. A country matches its name,
official name and aliases.

The `subdivision` module finds ISO 3166-2 records by code, country, name, category
and parent.

The `holidays` module provides offline national and regional holiday calendars for the
countries and subdivisions in the bundled data (`supported_countries`,
`supported_subdivisions`, `for_country`, `for_subdivision`, `is_holiday`,
`holiday_on`, `next_holiday`, `between`, `is_business_day`, `add_business_days`,
`business_days_between`, `makeup_workdays`, and `is_makeup_workday`) using a
zero-dependency civil `Date`. `next_holiday`, `between` and the business-day functions
return `Err(NoCoverage)` for a year without data. Make-up workdays are weekend dates that a government turned into
working days; the business-day functions count them as working days.

The `timezone` module provides 312 canonical IANA zones (`zone1970.tab`), 237 legacy
aliases (`backward`), and 141 CLDR Windows timezone mappings (`by_id`, `canonical`,
`resolve`, `is_alias`, `aliases`, `by_country`, `countries_for`, `from_windows`,
`to_windows`, `nearest`, and `is_valid`).

The `names` module provides localized country, region, group, currency, language,
script, and timezone exemplar city names, currency symbols, and native country and
language endonyms across the bundled CLDR locales. Locale tags use BCP 47 fallback,
including script and region parents; country names also expose CLDR short forms.

The `group` module provides 24 geopolitical, economic, customs, military, and
regional country groupings (`by_code`, `members`, `member_countries`, `is_member`,
`by_country`, and `by_category`).

The `locale` module provides 7,989 ISO 639 languages, 226 ISO 15924 scripts,
CLDR speaker demographics (`by_language`, `by_script`, `likely_script`,
`by_country`, `spoken_in`, `official_in`), BCP 47 tag parsing and UTS #35
`maximize`/`minimize`, and RFC 9110 `Accept-Language` negotiation
(`parse_bcp47`, `parse_accept_language`, `match_accept_language`).

The `search` module provides ranked, typo-tolerant lookup across countries,
currencies, subdivisions, IANA timezones, languages, scripts, and groups (`countries`,
`currencies`, `subdivisions`, `timezones`, `languages`, `scripts`, and `groups`), combining exact
identifier, symbol, TLD, flag, and calling-code precedence with multilingual text
matching across all bundled CLDR locales and `libaddressinput` subdivision names.

The `geo` module provides land-border adjacency (`neighbors`, `neighbor_countries`,
`shares_border`, `has_land_borders`), landlocked classification (`is_landlocked`,
`landlocked`), great-circle distances and bearings (`distance_km`, `distance_miles`,
`bearing`), and nearest-country lookup (`nearest`).

The `historic` module provides ISO 3166-3 formerly used country codes with withdrawal
dates and successor alpha-2 codes (`all`, `by_code`, `by_former_alpha2`, `by_successor`).

The `preferences` module provides CLDR regional defaults per country (measurement,
temperature, paper size, currency/number formatting, clock, date order/format, calendar,
numbering system, week start, and weekend days) and weekend-based business-day helpers
(`is_weekend`, `is_business_day`, `next_business_day`, `add_business_days`,
`add_business_days_fn`, `business_days_between`).

The `travel` module provides driving side, electrical supplies, emergency numbers and
pattern matching, A–O plug and socket specifications (with English, Portuguese, and
Spanish descriptions), and verified plug usage citations (`by_country`, `by_driving_side`,
`by_plug_type`, `is_emergency_number`, `electrical_supplies`, `plug_details`,
`plug_description`, `socket_details`, `plug_usages`).

The `phone` module provides zero-dependency ITU-T E.164 phone parsing, validation,
number-type classification, RFC 3966 `tel:` URI handling, and domestic/international
formatting across 243 territories (`by_country`, `validate_national`, `validate_e164`,
`classify`, `format_e164`, `format_national`, `format_international`, `format_dialing`,
`parse_e164`, `parse_e164_candidates`, `parse`, `parse_with_extension`, `format_rfc3966`).

The `address` module provides Google Address Data Service (`libaddressinput`) postal
address templates, required/uppercase field rules, postal code and subdivision-prefix
validation, and line rendering (`all`, `by_country`, `requires_field`, `subdivisions`,
`by_subdivision`, `validate_postal_code`, `validate_subdivision_postal_code`, `render`,
`render_latin`, `validate`).

## Data generation

The files in `data/` come from a [Choros](https://github.com/tabularium-orbis/choros)
release. `data/choros-data.sha256` pins the release archive by checksum, and
`data/manifest.json` records the checksum of each file and the upstream sources.
To move to another release and rebuild the tables, run from the repository root:

```sh
scripts/update-data.sh v1.20261230.1
cargo run -p choros-gen
```

Without a version, `scripts/update-data.sh` downloads the pinned release again
and checks it. The generator itself works offline.

The generator in `generator/` is not published. Generated tables are checked in,
so the `choros` crate has no dependencies by default and builds without network access.
`cargo run -p choros-gen -- --check` fails if the tables are out of date.

## Licensing

Choros-authored Rust code and data are licensed under Apache-2.0. The
generated tables and export files in `data/` contain `iso-codes` data under
LGPL-2.1-or-later, Unicode CLDR data under Unicode-3.0, and Google Address Data
Service (`libaddressinput`) metadata under CC BY 4.0 (normalized and adapted by
Choros). The package metadata declares all four licenses. See `LICENSES/`,
`NOTICE`, `data/data-licenses.md` and `data/manifest.json` for license and
provenance details.
