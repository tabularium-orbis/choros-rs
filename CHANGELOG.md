# Changelog

All notable changes to this crate are documented in this file. Versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- Offline lookups for ISO 3166-1 countries and ISO 4217 currencies.
- `DATA_VERSION`, the Choros release that the bundled data comes from.
- Kosovo, under its user-assigned code `XK`. It has no ISO numeric code, so its `numeric` is empty.
- Full country records: aliases, demonym, capital, region, currencies, languages, calling codes, top-level domain, IOC, FIFA and vehicle codes, and whether the country is independent.
- Currency symbols, decimal places and the countries that use each currency.
- The `subdivision` module, with ISO 3166-2 lookups by code, country, name, category and parent.

### Changed
- Data comes from the Choros data export `v1.20261228.2` instead of separate ISO snapshots. Countries are now sorted by two-letter code.
- Choros-authored code is licensed under Apache-2.0 instead of MIT. Bundled ISO data stays under LGPL-2.1-or-later, and the bundled Unicode CLDR data is under Unicode-3.0.
- `Country` and `Currency` are `#[non_exhaustive]`, so new fields are not a breaking change.
- The minimum supported Rust version is declared as 1.85.
