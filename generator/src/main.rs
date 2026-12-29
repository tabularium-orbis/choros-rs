//! Generates `src/generated.rs` from the Choros data export in `data/`.
//!
//! Run `cargo run -p choros-gen` to write the file, or add `-- --check` to fail
//! when it is out of date.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde::de::DeserializeOwned;
use serde_json::Value;
use sha2::{Digest, Sha256};

#[allow(dead_code)]
#[path = "../../src/fold.rs"]
mod fold;

const OUTPUT: &str = "src/generated.rs";
const HOLIDAYS_OUTPUT: &str = "src/generated_holidays.rs";
const TIMEZONES_OUTPUT: &str = "src/generated_timezones.rs";
const GROUPS_OUTPUT: &str = "src/generated_groups.rs";
const LOCALES_OUTPUT: &str = "src/generated_locales.rs";
const NAMES_OUTPUT: &str = "src/generated_names.rs";
const SEARCH_OUTPUT: &str = "src/generated_search.rs";

/// The export layout that this generator reads.
const SCHEMA_VERSION: u64 = 1;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("choros-gen: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let check = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => false,
        ["--check"] => true,
        _ => return Err("usage: cargo run -p choros-gen [-- --check]".into()),
    };

    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("the generator has no parent directory")?;
    let export = Export::open(root.join("data"))?;
    let outputs = [
        (OUTPUT, generate(&export)?),
        (HOLIDAYS_OUTPUT, generate_holidays(&export)?),
        (TIMEZONES_OUTPUT, generate_timezones(&export)?),
        (GROUPS_OUTPUT, generate_groups(&export)?),
        (LOCALES_OUTPUT, generate_locales(&export)?),
        (NAMES_OUTPUT, generate_names(&export.names)?),
        (SEARCH_OUTPUT, generate_search(&export)?),
    ];

    for (rel, expected) in outputs {
        let output = root.join(rel);
        if check {
            let current = fs::read_to_string(&output).map_err(|e| format!("{rel}: {e}"))?;
            if current != expected {
                return Err(format!("{rel} is out of date; run cargo run -p choros-gen").into());
            }
        } else {
            fs::write(&output, expected).map_err(|e| format!("{rel}: {e}"))?;
            println!("wrote {rel}");
        }
    }
    Ok(())
}

/// The files of a Choros data export, checked against its manifest.
struct Export {
    data_version: String,
    iso_codes: String,
    iso_codes_ref: String,
    countries: Vec<Value>,
    currencies: Vec<Value>,
    subdivisions: Vec<Value>,
    holidays: Vec<Value>,
    timezones: Value,
    groups: Vec<Value>,
    locales: Value,
    names: Value,
}

impl Export {
    fn open(dir: PathBuf) -> Result<Self> {
        let manifest: Value = parse("manifest.json", &read(&dir, "manifest.json")?)?;
        let schema = &manifest["schema_version"];
        if schema.as_u64() != Some(SCHEMA_VERSION) {
            return Err(format!("manifest.json: unsupported schema_version {schema}").into());
        }
        let upstream = &manifest["upstream"];
        Ok(Self {
            data_version: required(&manifest, "data_version")?.to_owned(),
            iso_codes: required(&upstream["source_releases"], "iso-codes")?.to_owned(),
            iso_codes_ref: required(upstream, "iso_codes_ref")?.to_owned(),
            countries: records(&dir, &manifest, "countries.json")?,
            currencies: records(&dir, &manifest, "currencies.json")?,
            subdivisions: records(&dir, &manifest, "subdivisions.json")?,
            holidays: records(&dir, &manifest, "holidays.json")?,
            timezones: json_file(&dir, &manifest, "timezones.json")?,
            groups: records(&dir, &manifest, "groups.json")?,
            locales: json_file(&dir, &manifest, "locales.json")?,
            names: json_file(&dir, &manifest, "names.json")?,
        })
    }
}

fn json_file(dir: &Path, manifest: &Value, name: &str) -> Result<Value> {
    let bytes = read(dir, name)?;
    verify(manifest, name, &bytes)?;
    parse(name, &bytes)
}

fn read(dir: &Path, name: &str) -> Result<Vec<u8>> {
    fs::read(dir.join(name)).map_err(|e| format!("{name}: {e}").into())
}

fn parse<T: DeserializeOwned>(name: &str, bytes: &[u8]) -> Result<T> {
    serde_json::from_slice(bytes).map_err(|e| format!("{name}: {e}").into())
}

/// Reads an array of records after checking the file against the manifest.
fn records(dir: &Path, manifest: &Value, name: &str) -> Result<Vec<Value>> {
    let bytes = read(dir, name)?;
    verify(manifest, name, &bytes)?;
    parse(name, &bytes)
}

fn verify(manifest: &Value, name: &str, bytes: &[u8]) -> Result<()> {
    let expected = required(&manifest["files"][name], "sha256")?;
    let actual = format!("{:x}", Sha256::digest(bytes));
    if actual != expected {
        return Err(format!("{name}: checksum {actual} does not match manifest.json").into());
    }
    Ok(())
}

fn generate(export: &Export) -> Result<String> {
    let mut out = format!(
        "\
// @generated by cargo run -p choros-gen; do not edit.
// Source data: Choros data export {}, with iso-codes {} at commit {}.
// License: LGPL-2.1-or-later for iso-codes data, copyright (C) 2016 Dr. Tobias Quathamer;
// Unicode-3.0 for Unicode CLDR data; Apache-2.0 for the rest.

use super::{{Coordinates, Country, Currency, Subdivision}};

pub(crate) const DATA_VERSION: &str = {};
",
        export.data_version,
        export.iso_codes,
        export.iso_codes_ref,
        literal(&export.data_version),
    );

    table(&mut out, "COUNTRIES", "Country", &export.countries, country)?;
    country_indexes(&mut out, &export.countries)?;
    table(
        &mut out,
        "CURRENCIES",
        "Currency",
        &export.currencies,
        currency,
    )?;
    currency_indexes(&mut out, &export.currencies)?;
    table(
        &mut out,
        "SUBDIVISIONS",
        "Subdivision",
        &export.subdivisions,
        subdivision,
    )?;
    Ok(out)
}

/// Writes a sorted static lookup index mapping key strings to record indices.
fn index_table(out: &mut String, name: &str, entries: &BTreeMap<String, usize>) -> Result<()> {
    writeln!(out, "\npub(crate) static {name}: &[(&str, usize)] = &[")?;
    for (key, index) in entries {
        writeln!(out, "    ({}, {index}),", literal(key))?;
    }
    out.push_str("];\n");
    Ok(())
}

fn country_indexes(out: &mut String, records: &[Value]) -> Result<()> {
    let mut by_alpha3 = BTreeMap::new();
    let mut by_numeric = BTreeMap::new();
    let mut by_name = BTreeMap::new();

    for (index, record) in records.iter().enumerate() {
        let alpha3 = required(record, "alpha3")?;
        by_alpha3.entry(alpha3.to_owned()).or_insert(index);
        if let Some(numeric) = optional(record, "numeric")? {
            if !numeric.is_empty() {
                by_numeric.entry(numeric.to_owned()).or_insert(index);
            }
        }
        let mut add_name = |raw: &str| {
            let key = fold::fold(raw);
            if !key.is_empty() {
                by_name.entry(key).or_insert(index);
            }
        };
        add_name(required(record, "name")?);
        if let Some(official) = optional(record, "official_name")? {
            add_name(official);
        }
        if let Some(Value::Array(aliases)) = record.get("aliases") {
            for alias in aliases {
                if let Some(text) = alias.as_str() {
                    add_name(text);
                }
            }
        }
    }

    index_table(out, "COUNTRY_BY_ALPHA3", &by_alpha3)?;
    index_table(out, "COUNTRY_BY_NUMERIC", &by_numeric)?;
    index_table(out, "COUNTRY_BY_NAME", &by_name)
}

fn currency_indexes(out: &mut String, records: &[Value]) -> Result<()> {
    let mut by_numeric = BTreeMap::new();
    let mut by_name: BTreeMap<String, (usize, bool)> = BTreeMap::new();

    for (index, record) in records.iter().enumerate() {
        let numeric = required(record, "numeric")?;
        by_numeric.entry(numeric.to_owned()).or_insert(index);
        let key = fold::fold(required(record, "name")?);
        if !key.is_empty() {
            let used =
                matches!(record.get("countries"), Some(Value::Array(items)) if !items.is_empty());
            by_name
                .entry(key)
                .and_modify(|existing| {
                    if !existing.1 && used {
                        *existing = (index, true);
                    }
                })
                .or_insert((index, used));
        }
    }

    let names: BTreeMap<String, usize> = by_name
        .into_iter()
        .map(|(key, (index, _))| (key, index))
        .collect();
    index_table(out, "CURRENCY_BY_NUMERIC", &by_numeric)?;
    index_table(out, "CURRENCY_BY_NAME", &names)
}

fn generate_holidays(export: &Export) -> Result<String> {
    let mut out = format!(
        "\
// @generated by cargo run -p choros-gen; do not edit.
// Source data: Choros data export {}.
// License: Apache-2.0 for Choros holiday tables; Unicode-3.0 for CLDR weekend data.

use crate::holidays::{{CalendarData, Date, Holiday, HolidayStatus, HolidayType, Source, YearData}};
",
        export.data_version
    );

    let mut countries = Vec::new();
    let mut subdivisions = Vec::new();
    let mut sorted: Vec<&Value> = export.holidays.iter().collect();
    sorted.sort_by_key(|cal| cal["code"].as_str().unwrap_or_default());

    for cal in &sorted {
        let code = required(cal, "code")?;
        if code.contains('-') {
            subdivisions.push(literal(code));
        } else {
            countries.push(literal(code));
        }
    }

    writeln!(
        out,
        "\npub(crate) static SUPPORTED_COUNTRIES: &[&str] = &[{}];",
        countries.join(", ")
    )?;
    writeln!(
        out,
        "pub(crate) static SUPPORTED_SUBDIVISIONS: &[&str] = &[{}];",
        subdivisions.join(", ")
    )?;

    out.push_str("\npub(crate) static CALENDARS: &[CalendarData] = &[\n");
    for cal in &sorted {
        let code = required(cal, "code")?;
        let country = required(cal, "country")?;
        let subdivision = option(cal, "subdivision")?;
        let mask = weekend_mask(cal)?;

        let mut sources = Vec::new();
        let src_items = cal["sources"]
            .as_array()
            .ok_or_else(|| format!("holidays {code}: missing sources array"))?;
        for src in src_items {
            sources.push(format!(
                "Source {{ country: {}, url: {}, published: {} }}",
                literal(required(src, "country")?),
                literal(required(src, "url")?),
                option(src, "published")?,
            ));
        }

        let year_items = cal["years"]
            .as_array()
            .ok_or_else(|| format!("holidays {code}: missing years array"))?;
        let mut coverage = Vec::with_capacity(year_items.len());
        let mut year_blocks = Vec::with_capacity(year_items.len());
        for y in year_items {
            let year = y["year"]
                .as_i64()
                .ok_or_else(|| format!("holidays {code}: invalid year in {y}"))?;
            coverage.push(year.to_string());

            let h_items = y["holidays"]
                .as_array()
                .ok_or_else(|| format!("holidays {code} {year}: missing holidays array"))?;
            let mut entries = Vec::with_capacity(h_items.len());
            for h in h_items {
                let (hy, hm, hd) = parse_ymd(required(h, "date")?)?;
                entries.push(format!(
                    "Holiday {{ date: Date::new_unchecked({hy}, {hm}, {hd}), name: {}, english_name: {}, country: {}, subdivision: {subdivision}, kind: {}, observed: {}, note: {}, source: {}, status: {} }}",
                    literal(required(h, "name")?),
                    literal(required(h, "english_name")?),
                    literal(country),
                    holiday_type(required(h, "type")?)?,
                    flagged(h, "observed")?,
                    option(h, "note")?,
                    literal(required(h, "source")?),
                    holiday_status(required(h, "status")?)?,
                ));
            }
            year_blocks.push(format!(
                "            YearData {{ year: {year}, holidays: &[\n                {},\n            ] }},",
                entries.join(",\n                ")
            ));
        }

        writeln!(
            out,
            "    CalendarData {{\n        code: {},\n        country: {},\n        subdivision: {subdivision},\n        weekend_mask: {mask:#04x},\n        coverage: &[{}],\n        sources: &[{}],\n        years: &[\n{}\n        ],\n    }},",
            literal(code),
            literal(country),
            coverage.join(", "),
            sources.join(", "),
            year_blocks.join("\n"),
        )?;
    }
    out.push_str("];\n");
    Ok(out)
}

fn weekend_mask(cal: &Value) -> Result<u8> {
    let items = cal["weekend"]
        .as_array()
        .ok_or_else(|| format!("holidays: missing weekend array in {cal}"))?;
    let mut mask = 0u8;
    for item in items {
        let day = item
            .as_str()
            .ok_or_else(|| format!("holidays: non-string weekday in {cal}"))?;
        let bit = match day {
            "monday" => 0,
            "tuesday" => 1,
            "wednesday" => 2,
            "thursday" => 3,
            "friday" => 4,
            "saturday" => 5,
            "sunday" => 6,
            _ => return Err(format!("holidays: unknown weekday {day:?}").into()),
        };
        mask |= 1u8 << bit;
    }
    Ok(mask)
}

fn parse_ymd(raw: &str) -> Result<(i32, u8, u8)> {
    let parts: Vec<&str> = raw.split('-').collect();
    if parts.len() != 3 {
        return Err(format!("invalid date {raw:?}").into());
    }
    let y: i32 = parts[0].parse()?;
    let m: u8 = parts[1].parse()?;
    let d: u8 = parts[2].parse()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return Err(format!("out-of-range date {raw:?}").into());
    }
    Ok((y, m, d))
}

fn holiday_type(raw: &str) -> Result<&'static str> {
    match raw {
        "national" => Ok("HolidayType::National"),
        "regional" => Ok("HolidayType::Regional"),
        "bank" => Ok("HolidayType::Bank"),
        "government" => Ok("HolidayType::Government"),
        "optional" => Ok("HolidayType::Optional"),
        _ => Err(format!("unknown holiday type {raw:?}").into()),
    }
}

fn holiday_status(raw: &str) -> Result<&'static str> {
    match raw {
        "confirmed" => Ok("HolidayStatus::Confirmed"),
        "calculated" => Ok("HolidayStatus::Calculated"),
        "provisional" => Ok("HolidayStatus::Provisional"),
        _ => Err(format!("unknown holiday status {raw:?}").into()),
    }
}

type Fields = Vec<(&'static str, String)>;

/// Writes a static table with one record per line.
fn table(
    out: &mut String,
    name: &str,
    kind: &str,
    records: &[Value],
    fields: fn(&Value) -> Result<Fields>,
) -> Result<()> {
    writeln!(out, "\npub(crate) static {name}: &[{kind}] = &[")?;
    for record in records {
        let fields: Vec<String> = fields(record)?
            .into_iter()
            .map(|(name, value)| format!("{name}: {value}"))
            .collect();
        writeln!(out, "    {kind} {{ {} }},", fields.join(", "))?;
    }
    out.push_str("];\n");
    Ok(())
}

fn country(record: &Value) -> Result<Fields> {
    let text = |name| required(record, name).map(literal);
    let maybe = |name| option(record, name);
    let alpha2 = required(record, "alpha2")?;
    Ok(vec![
        ("alpha2", literal(alpha2)),
        ("alpha3", text("alpha3")?),
        // User-assigned codes such as XK have no ISO numeric code.
        (
            "numeric",
            literal(optional(record, "numeric")?.unwrap_or_default()),
        ),
        ("name", text("name")?),
        ("official_name", maybe("official_name")?),
        ("flag", literal(&flag(alpha2)?)),
        ("aliases", list(record, "aliases")?),
        ("demonym", maybe("demonym")?),
        ("capital", maybe("capital")?),
        ("coordinates", coordinates(record.get("coordinates"))?),
        ("region", text("region")?),
        ("region_name", text("region_name")?),
        ("subregion", text("subregion")?),
        ("subregion_name", text("subregion_name")?),
        ("currencies", list(record, "currencies")?),
        ("languages", list(record, "languages")?),
        ("calling_codes", list(record, "calling_codes")?),
        ("tld", maybe("tld")?),
        ("ioc", maybe("ioc")?),
        ("fifa", maybe("fifa")?),
        ("vehicle_code", maybe("vehicle_code")?),
        ("independent", flagged(record, "independent")?),
        ("user_assigned", flagged(record, "user_assigned")?),
    ])
}

fn coordinates(value: Option<&Value>) -> Result<String> {
    let Some(value) = value else {
        return Ok("None".into());
    };
    let degrees = |name: &str, limit: f64| {
        value[name]
            .as_f64()
            .filter(|degrees| degrees.abs() <= limit)
            .ok_or_else(|| format!("coordinates: missing or invalid {name:?} in {value}"))
    };
    let (latitude, longitude) = (degrees("latitude", 90.0)?, degrees("longitude", 180.0)?);
    if latitude == 0.0 && longitude == 0.0 {
        return Ok("None".into());
    }
    // Debug keeps the decimal point that a Rust float literal needs.
    Ok(format!(
        "Some(Coordinates {{ latitude: {latitude:?}, longitude: {longitude:?} }})"
    ))
}

fn currency(record: &Value) -> Result<Fields> {
    let text = |name| required(record, name).map(literal);
    let symbol = match required(record, "symbol")? {
        "" => "None".to_owned(),
        symbol => format!("Some({})", literal(symbol)),
    };
    let minor_units = record["minor_units"]
        .as_u64()
        .and_then(|units| u8::try_from(units).ok())
        .ok_or_else(|| format!("bad \"minor_units\" in {record}"))?;
    Ok(vec![
        ("code", text("code")?),
        ("numeric", text("numeric")?),
        ("name", text("name")?),
        ("symbol", symbol),
        ("minor_units", minor_units.to_string()),
        ("countries", list(record, "countries")?),
    ])
}

fn subdivision(record: &Value) -> Result<Fields> {
    let text = |name| required(record, name).map(literal);
    Ok(vec![
        ("code", text("code")?),
        ("country", text("country")?),
        ("name", text("name")?),
        ("category", text("category")?),
        ("parent", option(record, "parent")?),
    ])
}

/// Builds a flag emoji from the regional indicators for a two-letter code.
fn flag(alpha2: &str) -> Result<String> {
    if alpha2.len() != 2 || !alpha2.bytes().all(|b| b.is_ascii_uppercase()) {
        return Err(format!("{alpha2:?} is not a two-letter code").into());
    }
    Ok(alpha2
        .bytes()
        .filter_map(|b| char::from_u32(0x1F1E6 + u32::from(b - b'A')))
        .collect())
}

/// Renders an optional string field.
fn option(record: &Value, name: &str) -> Result<String> {
    Ok(match optional(record, name)? {
        Some(value) => format!("Some({})", literal(value)),
        None => "None".to_owned(),
    })
}

fn generate_timezones(export: &Export) -> Result<String> {
    let zones = export.timezones["zones"]
        .as_array()
        .ok_or("timezones.json: missing \"zones\" array")?;
    let windows = export.timezones["windows"]
        .as_array()
        .ok_or("timezones.json: missing \"windows\" array")?;

    let mut out = String::new();
    writeln!(
        out,
        "// @generated by cargo run -p choros-gen; do not edit."
    )?;
    writeln!(
        out,
        "// Source data: Choros data export {}.",
        export.data_version
    )?;
    writeln!(
        out,
        "// License: Public domain for IANA Time Zone Database; Unicode-3.0 for CLDR windowsZones.json; Apache-2.0 for the rest."
    )?;
    writeln!(out)?;
    writeln!(out, "use crate::country::Coordinates;")?;
    writeln!(out, "use crate::timezone::{{WindowsMapping, Zone}};")?;
    writeln!(out)?;

    let mut by_id: Vec<(String, usize)> = Vec::with_capacity(zones.len());
    let mut by_alias: Vec<(String, usize)> = Vec::new();
    let mut by_country: BTreeMap<String, Vec<usize>> = BTreeMap::new();

    writeln!(out, "pub(crate) const ZONES: &[Zone] = &[")?;
    for (idx, zone) in zones.iter().enumerate() {
        let id = required(zone, "id")?;
        by_id.push((id.to_ascii_uppercase(), idx));
        let coords = &zone["coordinates"];
        let lat = coords["latitude"]
            .as_f64()
            .filter(|v| v.abs() <= 90.0)
            .ok_or_else(|| format!("timezones.json: bad latitude in {zone}"))?;
        let lon = coords["longitude"]
            .as_f64()
            .filter(|v| v.abs() <= 180.0)
            .ok_or_else(|| format!("timezones.json: bad longitude in {zone}"))?;
        if let Some(arr) = zone.get("countries").and_then(Value::as_array) {
            for cc in arr {
                let code = cc
                    .as_str()
                    .ok_or_else(|| format!("timezones.json: non-string country in {zone}"))?;
                by_country
                    .entry(code.to_ascii_uppercase())
                    .or_default()
                    .push(idx);
            }
        }
        if let Some(arr) = zone.get("aliases").and_then(Value::as_array) {
            for alias in arr {
                let alias = alias
                    .as_str()
                    .ok_or_else(|| format!("timezones.json: non-string alias in {zone}"))?;
                by_alias.push((alias.to_ascii_uppercase(), idx));
            }
        }
        writeln!(
            out,
            "    Zone {{ id: {}, countries: {}, coordinates: Coordinates {{ latitude: {:?}, longitude: {:?} }}, comment: {}, aliases: {}, windows: {} }},",
            literal(id),
            list(zone, "countries")?,
            lat,
            lon,
            option(zone, "comment")?,
            list(zone, "aliases")?,
            option(zone, "windows")?,
        )?;
    }
    writeln!(out, "];")?;
    writeln!(out)?;

    by_id.sort_by(|a, b| a.0.cmp(&b.0));
    writeln!(out, "pub(crate) const ZONE_BY_ID: &[(&str, usize)] = &[")?;
    for (key, idx) in &by_id {
        writeln!(out, "    ({}, {idx}),", literal(key))?;
    }
    writeln!(out, "];")?;
    writeln!(out)?;

    by_alias.sort_by(|a, b| a.0.cmp(&b.0));
    writeln!(out, "pub(crate) const ZONE_BY_ALIAS: &[(&str, usize)] = &[")?;
    for (key, idx) in &by_alias {
        writeln!(out, "    ({}, {idx}),", literal(key))?;
    }
    writeln!(out, "];")?;
    writeln!(out)?;

    writeln!(
        out,
        "pub(crate) const ZONES_BY_COUNTRY: &[(&str, &[usize])] = &["
    )?;
    for (cc, indices) in &by_country {
        let joined = indices
            .iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        writeln!(out, "    ({}, &[{joined}]),", literal(cc))?;
    }
    writeln!(out, "];")?;
    writeln!(out)?;

    struct WinEntry {
        name_upper: String,
        default: String,
        territories: Vec<(String, String)>,
    }

    let mut win_entries: Vec<WinEntry> = Vec::with_capacity(windows.len());
    for entry in windows {
        let name = required(entry, "name")?;
        let default = required(entry, "default")?;
        let mut terrs: Vec<(String, String)> = Vec::new();
        if let Some(map) = entry.get("territories").and_then(Value::as_object) {
            for (cc, val) in map {
                let target = val.as_str().ok_or_else(|| {
                    format!("timezones.json: non-string territory target in {entry}")
                })?;
                terrs.push((cc.to_ascii_uppercase(), target.to_owned()));
            }
            terrs.sort_by(|a, b| a.0.cmp(&b.0));
        }
        win_entries.push(WinEntry {
            name_upper: name.to_ascii_uppercase(),
            default: default.to_owned(),
            territories: terrs,
        });
    }
    win_entries.sort_by(|a, b| a.name_upper.cmp(&b.name_upper));

    writeln!(
        out,
        "pub(crate) const WINDOWS_ZONES: &[WindowsMapping] = &["
    )?;
    for entry in &win_entries {
        let terrs_str = entry
            .territories
            .iter()
            .map(|(cc, target)| format!("({}, {})", literal(cc), literal(target)))
            .collect::<Vec<_>>()
            .join(", ");
        writeln!(
            out,
            "    WindowsMapping {{ name_upper: {}, default: {}, territories: &[{terrs_str}] }},",
            literal(&entry.name_upper),
            literal(&entry.default),
        )?;
    }
    writeln!(out, "];")?;

    Ok(out)
}

fn generate_names(names: &Value) -> Result<String> {
    let mut out = String::from(
        "// @generated by cargo run -p choros-gen; do not edit.\n\nuse crate::names::{NameRow, Pair};\n\n",
    );
    let locales = names["locales"]
        .as_array()
        .ok_or("names.json: missing locales")?;
    out.push_str("pub(crate) static LOCALES: &[&str] = &[\n");
    for locale in locales {
        writeln!(
            out,
            "    {},",
            literal(
                locale
                    .as_str()
                    .ok_or("names.json: locale is not a string")?
            )
        )?;
    }
    out.push_str("];\n");
    for (key, table) in [
        ("countries", "COUNTRIES"),
        ("regions", "REGIONS"),
        ("groups", "GROUPS"),
        ("currencies", "CURRENCIES"),
        ("symbols", "SYMBOLS"),
        ("languages", "LANGUAGES"),
        ("scripts", "SCRIPTS"),
        ("timezone_cities", "TIMEZONE_CITIES"),
    ] {
        let rows = names[key]
            .as_array()
            .ok_or_else(|| format!("names.json: missing {key}"))?;
        writeln!(out, "\npub(crate) static {table}: &[NameRow] = &[")?;
        for group in rows {
            let locale = required(group, "Locale")?;
            for row in group["Rows"]
                .as_array()
                .ok_or("names.json: Rows is not an array")?
            {
                let key = required(row, "Key")?;
                let value = &row["Value"];
                let (name, short) = if table == "COUNTRIES" {
                    let alt = value.get("Alt").filter(|v| !v.is_null());
                    (
                        required(value, "Name")?,
                        alt.and_then(|v| v.get("Short"))
                            .and_then(Value::as_str)
                            .unwrap_or(""),
                    )
                } else {
                    (
                        value.as_str().ok_or("names.json: value is not a string")?,
                        "",
                    )
                };
                writeln!(
                    out,
                    "    NameRow {{ locale: {}, key: {}, name: {}, short: {} }},",
                    literal(locale),
                    literal(key),
                    literal(name),
                    literal(short)
                )?;
            }
        }
        out.push_str("];\n");
    }
    for (key, table) in [
        ("aliases", "ALIASES"),
        ("parents", "PARENTS"),
        ("native_countries", "NATIVE_COUNTRIES"),
        ("native_languages", "NATIVE_LANGUAGES"),
    ] {
        let rows = names[key]
            .as_array()
            .ok_or_else(|| format!("names.json: missing {key}"))?;
        writeln!(out, "\npub(crate) static {table}: &[Pair] = &[")?;
        for row in rows {
            writeln!(
                out,
                "    Pair {{ key: {}, value: {} }},",
                literal(required(row, "Key")?),
                literal(required(row, "Value")?)
            )?;
        }
        out.push_str("];\n");
    }
    Ok(out)
}

fn generate_search(export: &Export) -> Result<String> {
    let mut out = format!(
        "\
// @generated by cargo run -p choros-gen; do not edit.
// Source data: Choros data export {}.
// License: LGPL-2.1-or-later for iso-codes data, copyright (C) 2016 Dr. Tobias Quathamer;
// Unicode-3.0 for Unicode CLDR data; Public domain for IANA tzdb; Apache-2.0 for the rest.
",
        export.data_version,
    );

    let mut country_index_by_alpha2: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_ioc: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_fifa: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_tld: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_calling: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut country_labels: Vec<BTreeSet<String>> = vec![BTreeSet::new(); export.countries.len()];

    let add_word = |set: &mut BTreeSet<String>, raw: &str| {
        if !raw.is_empty() {
            let w = fold::words(raw);
            if !w.is_empty() {
                set.insert(w);
            }
        }
    };

    for (idx, record) in export.countries.iter().enumerate() {
        let a2 = required(record, "alpha2")?;
        country_index_by_alpha2.insert(a2.to_owned(), idx);
        if let Some(ioc) = optional(record, "ioc")? {
            if !ioc.is_empty() {
                by_ioc.entry(ioc.to_owned()).or_insert(idx);
            }
        }
        if let Some(fifa) = optional(record, "fifa")? {
            if !fifa.is_empty() {
                by_fifa.entry(fifa.to_owned()).or_insert(idx);
            }
        }
        if let Some(tld) = optional(record, "tld")? {
            if !tld.is_empty() {
                by_tld.entry(tld.to_ascii_lowercase()).or_insert(idx);
            }
        }
        if let Some(Value::Array(codes)) = record.get("calling_codes") {
            for cc in codes {
                if let Some(text) = cc.as_str() {
                    if !text.is_empty() {
                        by_calling.entry(text.to_owned()).or_default().push(idx);
                    }
                }
            }
        }
        let labels = &mut country_labels[idx];
        add_word(labels, required(record, "name")?);
        if let Some(official) = optional(record, "official_name")? {
            add_word(labels, official);
        }
        if let Some(demonym) = optional(record, "demonym")? {
            add_word(labels, demonym);
        }
        if let Some(Value::Array(aliases)) = record.get("aliases") {
            for alias in aliases {
                if let Some(text) = alias.as_str() {
                    add_word(labels, text);
                }
            }
        }
    }

    if let Some(rows) = export.names["native_countries"].as_array() {
        for row in rows {
            let key = required(row, "Key")?;
            if let Some(&idx) = country_index_by_alpha2.get(key) {
                add_word(&mut country_labels[idx], required(row, "Value")?);
            }
        }
    }
    if let Some(locales) = export.names["countries"].as_array() {
        for loc in locales {
            if let Some(rows) = loc["Rows"].as_array() {
                for row in rows {
                    let key = required(row, "Key")?;
                    if let Some(&idx) = country_index_by_alpha2.get(key) {
                        let val = &row["Value"];
                        if let Some(name) = val["Name"].as_str() {
                            add_word(&mut country_labels[idx], name);
                        }
                        if let Some(alt) = val.get("Alt").and_then(Value::as_object) {
                            if let Some(short) = alt.get("Short").and_then(Value::as_str) {
                                add_word(&mut country_labels[idx], short);
                            }
                            if let Some(variant) = alt.get("Variant").and_then(Value::as_str) {
                                add_word(&mut country_labels[idx], variant);
                            }
                        }
                    }
                }
            }
        }
    }

    index_table(&mut out, "COUNTRY_BY_IOC", &by_ioc)?;
    index_table(&mut out, "COUNTRY_BY_FIFA", &by_fifa)?;
    index_table(&mut out, "COUNTRY_BY_TLD", &by_tld)?;
    writeln!(
        out,
        "\npub(crate) static COUNTRY_BY_CALLING_CODE: &[(&str, &[usize])] = &["
    )?;
    for (cc, indices) in &mut by_calling {
        indices.sort_unstable();
        indices.dedup();
        let nums: Vec<String> = indices.iter().map(usize::to_string).collect();
        writeln!(out, "    ({}, &[{}]),", literal(cc), nums.join(", "))?;
    }
    out.push_str("];\n");
    write_label_slab(
        &mut out,
        "COUNTRY_LABELS",
        "COUNTRY_LABEL_RANGES",
        &country_labels,
    )?;

    let mut currency_index_by_code: BTreeMap<String, usize> = BTreeMap::new();
    let mut currency_adoption: Vec<usize> = Vec::with_capacity(export.currencies.len());
    let mut currency_labels: Vec<BTreeSet<String>> = vec![BTreeSet::new(); export.currencies.len()];
    let mut by_symbol: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut by_symbol_lower: BTreeMap<String, Vec<usize>> = BTreeMap::new();

    let mut add_symbol = |sym: &str, idx: usize| {
        if sym.is_empty() {
            return;
        }
        let exact = by_symbol.entry(sym.to_owned()).or_default();
        if !exact.contains(&idx) {
            exact.push(idx);
        }
        let lower = by_symbol_lower.entry(sym.to_lowercase()).or_default();
        if !lower.contains(&idx) {
            lower.push(idx);
        }
    };

    for (idx, record) in export.currencies.iter().enumerate() {
        let code = required(record, "code")?;
        currency_index_by_code.insert(code.to_owned(), idx);
        let countries_len = record
            .get("countries")
            .and_then(Value::as_array)
            .map_or(0, Vec::len);
        currency_adoption.push(countries_len);
        add_word(&mut currency_labels[idx], required(record, "name")?);
        if let Some(sym) = optional(record, "symbol")? {
            add_symbol(sym, idx);
        }
    }

    if let Some(locales) = export.names["currencies"].as_array() {
        for loc in locales {
            if let Some(rows) = loc["Rows"].as_array() {
                for row in rows {
                    let key = required(row, "Key")?;
                    if let Some(&idx) = currency_index_by_code.get(key) {
                        add_word(&mut currency_labels[idx], required(row, "Value")?);
                    }
                }
            }
        }
    }
    if let Some(locales) = export.names["symbols"].as_array() {
        for loc in locales {
            if let Some(rows) = loc["Rows"].as_array() {
                for row in rows {
                    let key = required(row, "Key")?;
                    if let Some(&idx) = currency_index_by_code.get(key) {
                        add_symbol(required(row, "Value")?, idx);
                    }
                }
            }
        }
    }

    for (table_name, map) in [
        ("CURRENCY_BY_SYMBOL", &mut by_symbol),
        ("CURRENCY_BY_SYMBOL_LOWER", &mut by_symbol_lower),
    ] {
        writeln!(
            out,
            "\npub(crate) static {table_name}: &[(&str, &[usize])] = &["
        )?;
        for (sym, indices) in map.iter_mut() {
            indices.sort_unstable_by(|&a, &b| {
                currency_adoption[b]
                    .cmp(&currency_adoption[a])
                    .then_with(|| a.cmp(&b))
            });
            let nums: Vec<String> = indices.iter().map(usize::to_string).collect();
            writeln!(out, "    ({}, &[{}]),", literal(sym), nums.join(", "))?;
        }
        out.push_str("];\n");
    }
    write_label_slab(
        &mut out,
        "CURRENCY_LABELS",
        "CURRENCY_LABEL_RANGES",
        &currency_labels,
    )?;

    let zones = export.timezones["zones"]
        .as_array()
        .ok_or("timezones.json: missing zones array")?;
    let mut tz_index_by_id: BTreeMap<String, usize> = BTreeMap::new();
    let mut tz_labels: Vec<BTreeSet<String>> = vec![BTreeSet::new(); zones.len()];
    let mut tz_country_indices: Vec<Vec<usize>> = Vec::with_capacity(zones.len());

    let add_zone_labels = |set: &mut BTreeSet<String>, id: &str| {
        let mut add = |raw: &str| {
            let replaced = raw.replace('_', " ");
            add_word(set, &replaced);
        };
        add(id);
        let parts: Vec<&str> = id.split('/').collect();
        if parts.len() >= 2 {
            add(parts[parts.len() - 1]);
        }
        if parts.len() >= 3 {
            let combined = format!("{} {}", parts[parts.len() - 2], parts[parts.len() - 1]);
            add(&combined);
        }
    };

    for (idx, zone) in zones.iter().enumerate() {
        let id = required(zone, "id")?;
        tz_index_by_id.insert(id.to_owned(), idx);
        add_zone_labels(&mut tz_labels[idx], id);
        if let Some(Value::Array(aliases)) = zone.get("aliases") {
            for alias in aliases {
                if let Some(text) = alias.as_str() {
                    add_zone_labels(&mut tz_labels[idx], text);
                }
            }
        }
        if let Some(comment) = optional(zone, "comment")? {
            add_word(&mut tz_labels[idx], comment);
        }
        let mut c_idxs = Vec::new();
        if let Some(Value::Array(ccs)) = zone.get("countries") {
            for cc in ccs {
                if let Some(code) = cc.as_str() {
                    if let Some(&c_idx) = country_index_by_alpha2.get(code) {
                        c_idxs.push(c_idx);
                    }
                }
            }
        }
        tz_country_indices.push(c_idxs);
    }

    if let Some(locales) = export.names["timezone_cities"].as_array() {
        for loc in locales {
            if let Some(rows) = loc["Rows"].as_array() {
                for row in rows {
                    let key = required(row, "Key")?;
                    if let Some(&idx) = tz_index_by_id.get(key) {
                        add_word(&mut tz_labels[idx], required(row, "Value")?);
                    }
                }
            }
        }
    }

    write_label_slab(
        &mut out,
        "TIMEZONE_LABELS",
        "TIMEZONE_LABEL_RANGES",
        &tz_labels,
    )?;
    writeln!(
        out,
        "\npub(crate) static TIMEZONE_COUNTRY_INDICES: &[&[usize]] = &["
    )?;
    for indices in &tz_country_indices {
        let nums: Vec<String> = indices.iter().map(usize::to_string).collect();
        writeln!(out, "    &[{}],", nums.join(", "))?;
    }
    out.push_str("];\n");

    // Languages
    let langs = export.locales["languages"]
        .as_array()
        .ok_or("locales.json: missing languages")?;
    let mut lang_index_by_code: BTreeMap<String, usize> = BTreeMap::new();
    let mut lang_labels: Vec<BTreeSet<String>> = vec![BTreeSet::new(); langs.len()];
    for (idx, lang) in langs.iter().enumerate() {
        let code = required(lang, "code")?;
        lang_index_by_code.insert(code.to_owned(), idx);
        add_word(&mut lang_labels[idx], required(lang, "name")?);
    }
    if let Some(rows) = export.names["native_languages"].as_array() {
        for row in rows {
            let key = required(row, "Key")?;
            if let Some(&idx) = lang_index_by_code.get(key) {
                add_word(&mut lang_labels[idx], required(row, "Value")?);
            }
        }
    }
    if let Some(locales) = export.names["languages"].as_array() {
        for loc in locales {
            if let Some(rows) = loc["Rows"].as_array() {
                for row in rows {
                    let key = required(row, "Key")?;
                    if let Some(&idx) = lang_index_by_code.get(key) {
                        add_word(&mut lang_labels[idx], required(row, "Value")?);
                    }
                }
            }
        }
    }
    write_label_slab(
        &mut out,
        "LANGUAGE_LABELS",
        "LANGUAGE_LABEL_RANGES",
        &lang_labels,
    )?;

    // Scripts
    let scripts = export.locales["scripts"]
        .as_array()
        .ok_or("locales.json: missing scripts")?;
    let mut script_index_by_code: BTreeMap<String, usize> = BTreeMap::new();
    let mut script_labels: Vec<BTreeSet<String>> = vec![BTreeSet::new(); scripts.len()];
    for (idx, sc) in scripts.iter().enumerate() {
        let code = required(sc, "code")?;
        script_index_by_code.insert(code.to_owned(), idx);
        add_word(&mut script_labels[idx], required(sc, "name")?);
    }
    if let Some(locales) = export.names["scripts"].as_array() {
        for loc in locales {
            if let Some(rows) = loc["Rows"].as_array() {
                for row in rows {
                    let key = required(row, "Key")?;
                    if let Some(&idx) = script_index_by_code.get(key) {
                        add_word(&mut script_labels[idx], required(row, "Value")?);
                    }
                }
            }
        }
    }
    write_label_slab(
        &mut out,
        "SCRIPT_LABELS",
        "SCRIPT_LABEL_RANGES",
        &script_labels,
    )?;

    // Groups
    let mut group_index_by_code: BTreeMap<String, usize> = BTreeMap::new();
    let mut group_labels: Vec<BTreeSet<String>> = vec![BTreeSet::new(); export.groups.len()];
    for (idx, grp) in export.groups.iter().enumerate() {
        let code = required(grp, "code")?;
        group_index_by_code.insert(code.to_owned(), idx);
        add_word(&mut group_labels[idx], code);
        add_word(&mut group_labels[idx], required(grp, "name")?);
        if let Some(cat) = optional(grp, "category")? {
            add_word(&mut group_labels[idx], cat);
        }
    }
    if let Some(locales) = export.names["groups"].as_array() {
        for loc in locales {
            if let Some(rows) = loc["Rows"].as_array() {
                for row in rows {
                    let key = required(row, "Key")?;
                    if let Some(&idx) = group_index_by_code.get(key) {
                        add_word(&mut group_labels[idx], required(row, "Value")?);
                    }
                }
            }
        }
    }
    write_label_slab(
        &mut out,
        "GROUP_LABELS",
        "GROUP_LABEL_RANGES",
        &group_labels,
    )?;

    Ok(out)
}

fn generate_groups(export: &Export) -> Result<String> {
    let mut out = format!(
        "\
// @generated by cargo run -p choros-gen; do not edit.
// Source data: Choros data export {}.
// License: Apache-2.0 for Choros group tables.

use crate::group::{{Category, Group}};

pub(crate) static GROUPS: &[Group] = &[
",
        export.data_version,
    );
    let mut by_country: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (idx, grp) in export.groups.iter().enumerate() {
        let cat = match required(grp, "category")? {
            "customs" => "Category::Customs",
            "economic" => "Category::Economic",
            "military" => "Category::Military",
            "political" => "Category::Political",
            "regional" => "Category::Regional",
            other => return Err(format!("groups.json: unknown category {other:?}").into()),
        };
        writeln!(
            out,
            "    Group {{ code: {}, name: {}, category: {cat}, members: {} }},",
            literal(required(grp, "code")?),
            literal(required(grp, "name")?),
            list(grp, "members")?,
        )?;
        if let Some(Value::Array(members)) = grp.get("members") {
            for m in members {
                if let Some(cc) = m.as_str() {
                    by_country.entry(cc.to_owned()).or_default().push(idx);
                }
            }
        }
    }
    out.push_str("];\n\npub(crate) static GROUPS_BY_COUNTRY: &[(&str, &[usize])] = &[\n");
    for (cc, indices) in &by_country {
        let nums: Vec<String> = indices.iter().map(usize::to_string).collect();
        writeln!(out, "    ({}, &[{}]),", literal(cc), nums.join(", "))?;
    }
    out.push_str("];\n");
    Ok(out)
}

fn generate_locales(export: &Export) -> Result<String> {
    let mut out = format!(
        "\
// @generated by cargo run -p choros-gen; do not edit.
// Source data: Choros data export {}.
// License: LGPL-2.1-or-later for iso-codes data; Unicode-3.0 for CLDR data;
// CC0-1.0 for IANA Language Subtag Registry; Apache-2.0 for the rest.

use crate::locale::{{
    CountryLanguage, Direction, Language, LanguageScope, LanguageStatus, LanguageType, Script,
}};

pub(crate) static LANGUAGES: &[Language] = &[
",
        export.data_version,
    );
    let langs = export.locales["languages"]
        .as_array()
        .ok_or("locales.json: missing languages")?;
    let mut by_country: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (idx, l) in langs.iter().enumerate() {
        let alpha2 = optional(l, "alpha2")?
            .filter(|s| !s.is_empty())
            .map_or_else(|| "None".to_owned(), |s| format!("Some({})", literal(s)));
        let alpha3 = optional(l, "alpha3")?
            .filter(|s| !s.is_empty())
            .map_or_else(|| "None".to_owned(), |s| format!("Some({})", literal(s)));
        let scope = match optional(l, "scope")?.unwrap_or("") {
            "" => "None",
            "I" => "Some(LanguageScope::Individual)",
            "M" => "Some(LanguageScope::Macrolanguage)",
            "S" => "Some(LanguageScope::Special)",
            other => return Err(format!("locales.json: unknown scope {other:?}").into()),
        };
        let lang_type = match optional(l, "type")?.unwrap_or("") {
            "" => "None",
            "L" => "Some(LanguageType::Living)",
            "E" => "Some(LanguageType::Extinct)",
            "H" => "Some(LanguageType::Historical)",
            "C" => "Some(LanguageType::Constructed)",
            "S" => "Some(LanguageType::Special)",
            other => return Err(format!("locales.json: unknown type {other:?}").into()),
        };
        writeln!(
            out,
            "    Language {{ code: {}, alpha2: {alpha2}, alpha3: {alpha3}, name: {}, scope: {scope}, lang_type: {lang_type}, countries: {} }},",
            literal(required(l, "code")?),
            literal(required(l, "name")?),
            list(l, "countries")?,
        )?;
        if let Some(Value::Array(ccs)) = l.get("countries") {
            for cc in ccs {
                if let Some(code) = cc.as_str() {
                    by_country.entry(code.to_owned()).or_default().push(idx);
                }
            }
        }
    }
    out.push_str("];\n\npub(crate) static SCRIPTS: &[Script] = &[\n");
    let scripts = export.locales["scripts"]
        .as_array()
        .ok_or("locales.json: missing scripts")?;
    for s in scripts {
        let dir = match required(s, "direction")? {
            "LTR" => "Direction::Ltr",
            "RTL" => "Direction::Rtl",
            other => return Err(format!("locales.json: unknown direction {other:?}").into()),
        };
        writeln!(
            out,
            "    Script {{ code: {}, numeric: {}, name: {}, direction: {dir} }},",
            literal(required(s, "code")?),
            literal(required(s, "numeric")?),
            literal(required(s, "name")?),
        )?;
    }
    out.push_str("];\n\npub(crate) static LANGUAGE_ALIASES: &[(&str, &str)] = &[\n");
    let aliases = export.locales["language_aliases"]
        .as_object()
        .ok_or("locales.json: missing language_aliases")?;
    let sorted_aliases: BTreeMap<&str, &str> = aliases
        .iter()
        .map(|(k, v)| Ok((k.as_str(), v.as_str().ok_or("non-string alias")?)))
        .collect::<Result<_>>()?;
    for (k, v) in sorted_aliases {
        writeln!(out, "    ({}, {}),", literal(k), literal(v))?;
    }
    out.push_str("];\n\npub(crate) static LANGUAGES_BY_COUNTRY: &[(&str, &[usize])] = &[\n");
    for (cc, indices) in &by_country {
        let nums: Vec<String> = indices.iter().map(usize::to_string).collect();
        writeln!(out, "    ({}, &[{}]),", literal(cc), nums.join(", "))?;
    }
    out.push_str("];\n\npub(crate) static LIKELY_SUBTAGS: &[(&str, &str)] = &[\n");
    let likely = export.locales["likely_subtags"]
        .as_object()
        .ok_or("locales.json: missing likely_subtags")?;
    let sorted_likely: BTreeMap<&str, &str> = likely
        .iter()
        .map(|(k, v)| Ok((k.as_str(), v.as_str().ok_or("non-string likely subtag")?)))
        .collect::<Result<_>>()?;
    for (k, v) in sorted_likely {
        writeln!(out, "    ({}, {}),", literal(k), literal(v))?;
    }
    out.push_str("];\n\npub(crate) static SPOKEN_BY_COUNTRY: &[(&str, &[CountryLanguage])] = &[\n");
    let spoken = export.locales["spoken_by_country"]
        .as_object()
        .ok_or("locales.json: missing spoken_by_country")?;
    let sorted_spoken: BTreeMap<&str, &Value> =
        spoken.iter().map(|(k, v)| (k.as_str(), v)).collect();
    for (cc, arr) in sorted_spoken {
        let items = arr
            .as_array()
            .ok_or("locales.json: spoken_by_country value not array")?;
        writeln!(out, "    ({}, &[", literal(cc))?;
        for item in items {
            let lang = required(item, "language")?;
            let pct = item["population_percent"]
                .as_f64()
                .ok_or("locales.json: missing population_percent")?;
            let status = match optional(item, "status")?.unwrap_or("") {
                "" => "LanguageStatus::Unofficial",
                "official" => "LanguageStatus::Official",
                "de_facto_official" => "LanguageStatus::DeFactoOfficial",
                "official_regional" => "LanguageStatus::OfficialRegional",
                other => return Err(format!("locales.json: unknown status {other:?}").into()),
            };
            writeln!(
                out,
                "        CountryLanguage {{ language: {}, population_percent: {pct:?}, status: {status} }},",
                literal(lang),
            )?;
        }
        out.push_str("    ]),\n");
    }
    out.push_str("];\n\npub(crate) static REGIONS: &[&str] = &[\n");
    let regions = export.locales["regions"]
        .as_array()
        .ok_or("locales.json: missing regions")?;
    for r in regions {
        writeln!(
            out,
            "    {},",
            literal(r.as_str().ok_or("locales.json: region not string")?)
        )?;
    }
    out.push_str("];\n");
    Ok(out)
}

fn write_label_slab(
    out: &mut String,
    slab_name: &str,
    ranges_name: &str,
    label_sets: &[BTreeSet<String>],
) -> Result<()> {
    let mut ranges: Vec<(usize, usize)> = Vec::with_capacity(label_sets.len());
    let mut cursor = 0usize;
    writeln!(out, "\npub(crate) static {slab_name}: &[(u64, &str)] = &[")?;
    for set in label_sets {
        let start = cursor;
        for label in set {
            let mask = fold::rune_mask(label);
            writeln!(out, "    ({mask:#018x}, {}),", literal(label))?;
            cursor += 1;
        }
        ranges.push((start, cursor));
    }
    out.push_str("];\n");
    writeln!(out, "\npub(crate) static {ranges_name}: &[(u32, u32)] = &[")?;
    for (start, end) in ranges {
        writeln!(out, "    ({start}, {end}),")?;
    }
    out.push_str("];\n");
    Ok(())
}

/// Renders an array of strings. A missing field is an empty array.
fn list(record: &Value, name: &str) -> Result<String> {
    let items = match record.get(name) {
        None => &[][..],
        Some(Value::Array(items)) => items,
        Some(_) => return Err(format!("{name:?} is not an array in {record}").into()),
    };
    let items = items
        .iter()
        .map(|item| item.as_str().map(literal))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| format!("{name:?} has an item that is not a string in {record}"))?;
    Ok(format!("&[{}]", items.join(", ")))
}

/// Renders a boolean field. A missing field is false.
fn flagged(record: &Value, name: &str) -> Result<String> {
    match record.get(name) {
        None => Ok("false".to_owned()),
        Some(Value::Bool(value)) => Ok(value.to_string()),
        Some(_) => Err(format!("{name:?} is not a boolean in {record}").into()),
    }
}

fn optional<'a>(record: &'a Value, key: &str) -> Result<Option<&'a str>> {
    match record.get(key) {
        None => Ok(None),
        Some(Value::String(text)) => Ok(Some(text)),
        Some(_) => Err(format!("{key:?} is not a string in {record}").into()),
    }
}

fn required<'a>(record: &'a Value, key: &str) -> Result<&'a str> {
    optional(record, key)?.ok_or_else(|| format!("missing {key:?} in {record}").into())
}

/// Formats text as a Rust string literal, keeping non-ASCII characters readable.
fn literal(text: &str) -> String {
    let mut out = String::from('"');
    for c in text.chars() {
        // A single quote needs no escape inside a string literal.
        if c.is_ascii() && c != '\'' {
            out.extend(c.escape_default());
        } else {
            out.push(c);
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn literals_escape_only_what_rust_needs() {
        assert_eq!(literal("Côte d'Ivoire 🇨🇮"), "\"Côte d'Ivoire 🇨🇮\"");
        assert_eq!(literal("a\"b\\c\n\r\t"), r#""a\"b\\c\n\r\t""#);
        assert_eq!(literal("\0\u{7f}"), r#""\u{0}\u{7f}""#);
    }

    fn export(countries: Vec<Value>, currencies: Vec<Value>) -> Export {
        Export {
            data_version: "v1.20260101.0".into(),
            iso_codes: "1.0".into(),
            iso_codes_ref: "abc".into(),
            countries,
            currencies,
            subdivisions: vec![],
            holidays: vec![],
            timezones: json!({"zones": [], "windows": []}),
            groups: vec![],
            locales: json!({"languages": [], "scripts": [], "language_aliases": {}, "likely_subtags": {}, "spoken_by_country": {}, "regions": []}),
            names: json!({"locales": [], "countries": [], "regions": [], "groups": [], "currencies": [], "symbols": [], "languages": [], "scripts": [], "timezone_cities": [], "aliases": [], "parents": [], "native_countries": [], "native_languages": []}),
        }
    }

    #[test]
    fn missing_optional_fields_have_defaults() {
        let country = json!({
            "alpha2": "XK", "alpha3": "XKX", "name": "Kosovo",
            "region": "150", "region_name": "Europe",
            "subregion": "039", "subregion_name": "Southern Europe",
            "currencies": ["EUR"],
            "coordinates": {"latitude": 42, "longitude": -20.5},
        });
        let out = generate(&export(vec![country], vec![])).unwrap();
        assert!(out.contains("DATA_VERSION: &str = \"v1.20260101.0\";"));
        assert!(out.contains("numeric: \"\","));
        assert!(out.contains("official_name: None,"));
        assert!(out.contains("flag: \"🇽🇰\","));
        assert!(out.contains("currencies: &[\"EUR\"], languages: &[],"));
        assert!(out.contains("Coordinates { latitude: 42.0, longitude: -20.5 }"));
        assert!(out.contains("user_assigned: false }"));
    }

    #[test]
    fn bad_records_are_errors() {
        for (currency, want) in [
            (
                json!({"symbol": "", "minor_units": 0, "code": "XXX"}),
                "missing \"numeric\"",
            ),
            (
                json!({"symbol": "", "minor_units": 0, "code": 1}),
                "not a string",
            ),
            (json!({"symbol": "", "minor_units": -1}), "minor_units"),
        ] {
            let error = generate(&export(vec![], vec![currency])).unwrap_err();
            assert!(error.to_string().contains(want), "{error}");
        }
        assert_eq!(coordinates(None).unwrap(), "None");
        let origin = json!({"latitude": 0, "longitude": 0});
        assert_eq!(coordinates(Some(&origin)).unwrap(), "None");
        assert!(coordinates(Some(&Value::Null)).is_err());
        assert!(coordinates(Some(&json!({"latitude": 91, "longitude": 0}))).is_err());
        assert!(flag("bra").is_err());
        assert!(flag("é").is_err());
    }

    #[test]
    fn files_must_match_the_manifest() {
        // SHA-256 of "[]".
        let sha = "4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945";
        let manifest = json!({"files": {"countries.json": {"sha256": sha}}});
        assert!(verify(&manifest, "countries.json", b"[]").is_ok());
        assert!(verify(&manifest, "countries.json", b"[1]").is_err());
        assert!(verify(&manifest, "currencies.json", b"[]").is_err());
    }
}
