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
const GEO_OUTPUT: &str = "src/generated_geo.rs";
const HISTORIC_OUTPUT: &str = "src/generated_historic.rs";
const PREFERENCES_OUTPUT: &str = "src/generated_preferences.rs";
const TRAVEL_OUTPUT: &str = "src/generated_travel.rs";
const PHONE_OUTPUT: &str = "src/generated_phone.rs";
const ADDRESS_OUTPUT: &str = "src/generated_address.rs";
const NAMES_OUTPUT: &str = "src/generated_names.rs";
const SEARCH_OUTPUT: &str = "src/generated_search.rs";

/// The export layouts that this generator reads. Version 2 added make-up workdays.
const SCHEMA_VERSIONS: [u64; 2] = [1, 2];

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
        (GEO_OUTPUT, generate_geo(&export)?),
        (HISTORIC_OUTPUT, generate_historic(&export)?),
        (PREFERENCES_OUTPUT, generate_preferences(&export)?),
        (TRAVEL_OUTPUT, generate_travel(&export)?),
        (PHONE_OUTPUT, generate_phone(&export)?),
        (ADDRESS_OUTPUT, generate_address(&export)?),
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

fn check_schema(manifest: &Value) -> Result<()> {
    let schema = &manifest["schema_version"];
    match schema.as_u64() {
        Some(version) if SCHEMA_VERSIONS.contains(&version) => Ok(()),
        _ => Err(format!("manifest.json: unsupported schema_version {schema}").into()),
    }
}

/// The files of a Choros data export, checked against its manifest.
struct Export {
    data_version: String,
    iso_codes: Option<String>,
    iso_codes_ref: String,
    countries: Vec<Value>,
    currencies: Vec<Value>,
    subdivisions: Vec<Value>,
    holidays: Vec<Value>,
    timezones: Value,
    groups: Vec<Value>,
    locales: Value,
    geo: Value,
    historic: Vec<Value>,
    preferences: Vec<Value>,
    travel: Value,
    phone: Vec<Value>,
    address: Value,
    names: Value,
}

impl Export {
    fn open(dir: PathBuf) -> Result<Self> {
        let manifest: Value = parse("manifest.json", &read(&dir, "manifest.json")?)?;
        check_schema(&manifest)?;
        let upstream = &manifest["upstream"];
        Ok(Self {
            data_version: required(&manifest, "data_version")?.to_owned(),
            iso_codes: optional(&upstream["source_releases"], "iso-codes")?.map(str::to_owned),
            iso_codes_ref: required(upstream, "iso_codes_ref")?.to_owned(),
            countries: records(&dir, &manifest, "countries.json")?,
            currencies: records(&dir, &manifest, "currencies.json")?,
            subdivisions: records(&dir, &manifest, "subdivisions.json")?,
            holidays: records(&dir, &manifest, "holidays.json")?,
            timezones: json_file(&dir, &manifest, "timezones.json")?,
            groups: records(&dir, &manifest, "groups.json")?,
            locales: json_file(&dir, &manifest, "locales.json")?,
            geo: json_file(&dir, &manifest, "geo.json")?,
            historic: records(&dir, &manifest, "historic.json")?,
            preferences: records(&dir, &manifest, "preferences.json")?,
            travel: json_file(&dir, &manifest, "travel.json")?,
            phone: records(&dir, &manifest, "phone.json")?,
            address: json_file(&dir, &manifest, "address.json")?,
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
    let mut actual = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        let _ = write!(&mut actual, "{byte:02x}");
    }
    if actual != expected {
        return Err(format!("{name}: checksum {actual} does not match manifest.json").into());
    }
    Ok(())
}

/// Names the iso-codes snapshot. Exports omit the release when they pin an
/// unreleased commit.
fn iso_codes_source(release: Option<&str>, commit: &str) -> String {
    match release {
        Some(release) => format!("iso-codes {release} at commit {commit}"),
        None => format!("iso-codes at commit {commit}"),
    }
}

fn generate(export: &Export) -> Result<String> {
    let mut out = format!(
        "\
// @generated by cargo run -p choros-gen; do not edit.
// Source data: Choros data export {}, with {}.
// License: LGPL-2.1-or-later for iso-codes data, copyright (C) 2016 Dr. Tobias Quathamer;
// Unicode-3.0 for Unicode CLDR data; Apache-2.0 for the rest.

use super::{{Coordinates, Country, Currency, Subdivision}};

pub(crate) const DATA_VERSION: &str = {};
",
        export.data_version,
        iso_codes_source(export.iso_codes.as_deref(), &export.iso_codes_ref),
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
    // Importing an unused type would be a warning.
    let has_makeup = export
        .holidays
        .iter()
        .flat_map(|cal| cal["years"].as_array().into_iter().flatten())
        .any(|year| year["makeup_workdays"].is_array());
    let imports = if has_makeup {
        "use crate::holidays::{
    CalendarData, Date, Holiday, HolidayStatus, HolidayType, MakeupWorkday, Source, YearData,
};"
    } else {
        "use crate::holidays::{CalendarData, Date, Holiday, HolidayStatus, HolidayType, Source, YearData};"
    };
    let mut out = format!(
        "\
// @generated by cargo run -p choros-gen; do not edit.
// Source data: Choros data export {}.
// License: Apache-2.0 for Choros holiday tables; Unicode-3.0 for CLDR weekend data.

{imports}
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
        let mut makeup = String::new();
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
            for m in y["makeup_workdays"].as_array().into_iter().flatten() {
                let (my, mm, md) = parse_ymd(required(m, "date")?)?;
                write!(
                    makeup,
                    "\n            MakeupWorkday {{ date: Date::new_unchecked({my}, {mm}, {md}), country: {}, subdivision: {subdivision}, note: {}, source: {}, status: {} }},",
                    literal(country),
                    option(m, "note")?,
                    literal(required(m, "source")?),
                    holiday_status(required(m, "status")?)?,
                )?;
            }
            year_blocks.push(format!(
                "            YearData {{ year: {year}, holidays: &[\n                {},\n            ] }},",
                entries.join(",\n                ")
            ));
        }

        if !makeup.is_empty() {
            makeup.push_str("\n        ");
        }
        writeln!(
            out,
            "    CalendarData {{\n        code: {},\n        country: {},\n        subdivision: {subdivision},\n        weekend_mask: {mask:#04x},\n        coverage: &[{}],\n        sources: &[{}],\n        years: &[\n{}\n        ],\n        makeup_workdays: &[{makeup}],\n    }},",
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

    // Subdivisions (ISO 3166-2 + libaddressinput native/Latin names)
    let mut addr_sub_extras: BTreeMap<String, Vec<String>> = BTreeMap::new();
    if let Some(subs_map) = export.address["subdivisions"].as_object() {
        for list_val in subs_map.values() {
            if let Some(list) = list_val.as_array() {
                for item in list {
                    if let Some(code) = optional(item, "code")? {
                        if !code.is_empty() {
                            let entry = addr_sub_extras.entry(code.to_owned()).or_default();
                            if let Some(name) = optional(item, "name")? {
                                if !name.is_empty() {
                                    entry.push(name.to_owned());
                                }
                            }
                            if let Some(latin) = optional(item, "latin_name")? {
                                if !latin.is_empty() {
                                    entry.push(latin.to_owned());
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let mut sub_labels: Vec<BTreeSet<String>> = vec![BTreeSet::new(); export.subdivisions.len()];
    let mut sub_country_ranges: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for (idx, sub) in export.subdivisions.iter().enumerate() {
        let code = required(sub, "code")?;
        let country = required(sub, "country")?;
        let name = required(sub, "name")?;
        sub_country_ranges
            .entry(country.to_owned())
            .and_modify(|r| r.1 = idx + 1)
            .or_insert((idx, idx + 1));
        add_word(&mut sub_labels[idx], name);
        if let Some((before, rest)) = name.split_once('[') {
            add_word(&mut sub_labels[idx], before);
            if let Some((alt, _)) = rest.split_once(']') {
                add_word(&mut sub_labels[idx], alt);
            }
        }
        if let Some((before, _)) = name.split_once(',') {
            add_word(&mut sub_labels[idx], before);
        }
        if let Some(extras) = addr_sub_extras.get(code) {
            for extra in extras {
                add_word(&mut sub_labels[idx], extra);
            }
        }
    }
    write_label_slab(
        &mut out,
        "SUBDIVISION_LABELS",
        "SUBDIVISION_LABEL_RANGES",
        &sub_labels,
    )?;
    out.push_str(
        "\npub(crate) static SUBDIVISION_COUNTRY_RANGES: &[(&str, (usize, usize))] = &[\n",
    );
    for (cc, (start, end)) in sub_country_ranges {
        writeln!(out, "    ({}, ({start}, {end})),", literal(&cc))?;
    }
    out.push_str("];\n");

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

fn generate_geo(export: &Export) -> Result<String> {
    let mut out = String::new();
    writeln!(out, "// @generated by choros-gen; do not edit.")?;
    writeln!(
        out,
        "// Source data: Choros data export {}.",
        export.data_version
    )?;
    writeln!(out, "// License: Apache-2.0.\n")?;

    let borders_obj = export.geo["borders"]
        .as_object()
        .ok_or("geo.json: missing borders object")?;
    let mut borders: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (cc, val) in borders_obj {
        let arr = val
            .as_array()
            .ok_or_else(|| format!("geo.json: borders[{cc}] is not an array"))?;
        let mut neighbors = Vec::with_capacity(arr.len());
        for item in arr {
            neighbors.push(
                item.as_str()
                    .ok_or_else(|| format!("geo.json: non-string neighbor in {cc}"))?,
            );
        }
        borders.insert(cc.as_str(), neighbors);
    }
    out.push_str("pub(crate) static BORDERS: &[(&str, &[&str])] = &[\n");
    for (cc, neighbors) in &borders {
        let items: Vec<String> = neighbors.iter().map(|n| literal(n)).collect();
        writeln!(out, "    ({}, &[{}]),", literal(cc), items.join(", "))?;
    }
    out.push_str("];\n\n");

    let landlocked_arr = export.geo["landlocked"]
        .as_array()
        .ok_or("geo.json: missing landlocked array")?;
    out.push_str("pub(crate) static LANDLOCKED: &[&str] = &[\n");
    for item in landlocked_arr {
        let cc = item
            .as_str()
            .ok_or("geo.json: non-string landlocked entry")?;
        writeln!(out, "    {},", literal(cc))?;
    }
    out.push_str("];\n");
    Ok(out)
}

fn generate_historic(export: &Export) -> Result<String> {
    let mut out = String::new();
    writeln!(out, "// @generated by choros-gen; do not edit.")?;
    writeln!(
        out,
        "// Source data: Choros data export {}.",
        export.data_version
    )?;
    writeln!(
        out,
        "// License: LGPL-2.1-or-later for iso-codes; Apache-2.0 for the rest.\n"
    )?;
    writeln!(out, "use crate::historic::Country;\n")?;

    let mut by_former: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut by_successor: BTreeMap<String, Vec<usize>> = BTreeMap::new();

    out.push_str("pub(crate) static HISTORIC_COUNTRIES: &[Country] = &[\n");
    for (idx, record) in export.historic.iter().enumerate() {
        let code = required(record, "code")?;
        let alpha2 = required(record, "alpha2")?;
        let alpha3 = required(record, "alpha3")?;
        let numeric = optional(record, "numeric")?.unwrap_or("");
        let name = required(record, "name")?;
        let withdrawn = match optional(record, "withdrawn")? {
            Some(s) if !s.is_empty() => format!("Some({})", literal(s)),
            _ => "None".to_owned(),
        };
        let successors = list(record, "successors")?;
        writeln!(
            out,
            "    Country {{ code: {}, alpha2: {}, alpha3: {}, numeric: {}, name: {}, withdrawn: {withdrawn}, successors: {successors} }},",
            literal(code),
            literal(alpha2),
            literal(alpha3),
            literal(numeric),
            literal(name),
        )?;
        by_former.entry(alpha2.to_owned()).or_default().push(idx);
        if let Some(arr) = record.get("successors").and_then(Value::as_array) {
            for item in arr {
                let succ = item
                    .as_str()
                    .ok_or_else(|| format!("historic.json: non-string successor in {code}"))?;
                by_successor.entry(succ.to_owned()).or_default().push(idx);
            }
        }
    }
    out.push_str("];\n\n");

    out.push_str("pub(crate) static BY_FORMER_ALPHA2: &[(&str, &[usize])] = &[\n");
    for (k, indices) in &by_former {
        let items: Vec<String> = indices.iter().map(|i| i.to_string()).collect();
        writeln!(out, "    ({}, &[{}]),", literal(k), items.join(", "))?;
    }
    out.push_str("];\n\n");

    out.push_str("pub(crate) static BY_SUCCESSOR: &[(&str, &[usize])] = &[\n");
    for (k, indices) in &by_successor {
        let items: Vec<String> = indices.iter().map(|i| i.to_string()).collect();
        writeln!(out, "    ({}, &[{}]),", literal(k), items.join(", "))?;
    }
    out.push_str("];\n");
    Ok(out)
}

fn rust_weekday(name: &str) -> Result<&'static str> {
    match name {
        "monday" => Ok("Weekday::Monday"),
        "tuesday" => Ok("Weekday::Tuesday"),
        "wednesday" => Ok("Weekday::Wednesday"),
        "thursday" => Ok("Weekday::Thursday"),
        "friday" => Ok("Weekday::Friday"),
        "saturday" => Ok("Weekday::Saturday"),
        "sunday" => Ok("Weekday::Sunday"),
        _ => Err(format!("unknown weekday {name:?}").into()),
    }
}

fn generate_preferences(export: &Export) -> Result<String> {
    let mut out = String::new();
    writeln!(out, "// @generated by choros-gen; do not edit.")?;
    writeln!(
        out,
        "// Source data: Choros data export {}.",
        export.data_version
    )?;
    writeln!(
        out,
        "// License: Unicode-3.0 for Unicode CLDR data; Apache-2.0 for the rest.\n"
    )?;
    writeln!(
        out,
        "use crate::holidays::Weekday;\nuse crate::preferences::{{\n    CalendarSystem, DateOrder, HourCycle, MeasurementSystem, NumberingSystem, PaperSize,\n    Preferences, TemperatureUnit,\n}};\n"
    )?;

    out.push_str("pub(crate) static PREFERENCES: &[Preferences] = &[\n");
    for record in &export.preferences {
        let country = required(record, "country")?;
        let pref_lang = match optional(record, "preferred_language")? {
            Some(s) if !s.is_empty() => format!("Some({})", literal(s)),
            _ => "None".to_owned(),
        };
        let meas = match required(record, "measurement_system")? {
            "metric" => "MeasurementSystem::Metric",
            "US" => "MeasurementSystem::Us",
            "UK" => "MeasurementSystem::Uk",
            other => return Err(format!("unknown measurement_system {other:?}").into()),
        };
        let temp = match required(record, "temperature_unit")? {
            "celsius" => "TemperatureUnit::Celsius",
            "fahrenheit" => "TemperatureUnit::Fahrenheit",
            other => return Err(format!("unknown temperature_unit {other:?}").into()),
        };
        let paper = match required(record, "paper_size")? {
            "A4" => "PaperSize::A4",
            "US-Letter" => "PaperSize::UsLetter",
            other => return Err(format!("unknown paper_size {other:?}").into()),
        };
        let cur_pat = required(record, "currency_pattern")?;
        let dec_sep = required(record, "decimal_separator")?;
        let grp_sep = required(record, "group_separator")?;
        let hour = match required(record, "hour_cycle")? {
            "12h" => "HourCycle::H12",
            "24h" => "HourCycle::H24",
            other => return Err(format!("unknown hour_cycle {other:?}").into()),
        };
        let date_ord = match required(record, "date_order")? {
            "DMY" => "DateOrder::Dmy",
            "MDY" => "DateOrder::Mdy",
            "YMD" => "DateOrder::Ymd",
            other => return Err(format!("unknown date_order {other:?}").into()),
        };
        let date_fmt = required(record, "date_format")?;
        let cal = match required(record, "calendar")? {
            "gregorian" => "CalendarSystem::Gregorian",
            "buddhist" => "CalendarSystem::Buddhist",
            "persian" => "CalendarSystem::Persian",
            other => return Err(format!("unknown calendar {other:?}").into()),
        };
        let num_sys = match required(record, "numbering_system")? {
            "latn" => "NumberingSystem::Latin",
            "arab" => "NumberingSystem::Arabic",
            "arabext" => "NumberingSystem::ArabicExt",
            "beng" => "NumberingSystem::Bengali",
            "deva" => "NumberingSystem::Devanagari",
            "mymr" => "NumberingSystem::Myanmar",
            other => return Err(format!("unknown numbering_system {other:?}").into()),
        };
        let first_dow = rust_weekday(required(record, "first_day_of_week")?)?;
        let wk_start = rust_weekday(required(record, "weekend_start")?)?;
        let wk_end = rust_weekday(required(record, "weekend_end")?)?;

        writeln!(
            out,
            "    Preferences {{ country: {}, preferred_language: {pref_lang}, measurement_system: {meas}, temperature_unit: {temp}, paper_size: {paper}, currency_pattern: {}, decimal_separator: {}, group_separator: {}, hour_cycle: {hour}, date_order: {date_ord}, date_format: {}, calendar: {cal}, numbering_system: {num_sys}, first_day_of_week: {first_dow}, weekend_start: {wk_start}, weekend_end: {wk_end} }},",
            literal(country),
            literal(cur_pat),
            literal(dec_sep),
            literal(grp_sep),
            literal(date_fmt),
        )?;
    }
    out.push_str("];\n");
    Ok(out)
}

fn rust_plug_type(s: &str) -> Result<(&'static str, usize)> {
    match s {
        "A" => Ok(("PlugType::A", 0)),
        "B" => Ok(("PlugType::B", 1)),
        "C" => Ok(("PlugType::C", 2)),
        "D" => Ok(("PlugType::D", 3)),
        "E" => Ok(("PlugType::E", 4)),
        "F" => Ok(("PlugType::F", 5)),
        "G" => Ok(("PlugType::G", 6)),
        "H" => Ok(("PlugType::H", 7)),
        "I" => Ok(("PlugType::I", 8)),
        "J" => Ok(("PlugType::J", 9)),
        "K" => Ok(("PlugType::K", 10)),
        "L" => Ok(("PlugType::L", 11)),
        "M" => Ok(("PlugType::M", 12)),
        "N" => Ok(("PlugType::N", 13)),
        "O" => Ok(("PlugType::O", 14)),
        _ => Err(format!("unknown plug type {s:?}").into()),
    }
}

fn validate_emergency_pattern(pattern: &str) -> Result<()> {
    let bytes = pattern.as_bytes();
    let mut i = 0usize;
    let mut depth = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'0'..=b'9' | b'|' | b'?' => i += 1,
            b'\\' => {
                if i + 1 >= bytes.len() || bytes[i + 1] != b'd' {
                    return Err(
                        format!("unsupported escape in emergency_pattern {pattern:?}").into(),
                    );
                }
                i += 2;
            }
            b'(' => {
                if i + 2 >= bytes.len() || bytes[i + 1] != b'?' || bytes[i + 2] != b':' {
                    return Err(
                        format!("unsupported group in emergency_pattern {pattern:?}").into(),
                    );
                }
                depth += 1;
                i += 3;
            }
            b')' => {
                if depth == 0 {
                    return Err(format!("unbalanced ')' in emergency_pattern {pattern:?}").into());
                }
                depth -= 1;
                i += 1;
            }
            b'[' => {
                i += 1;
                let start = i;
                while i < bytes.len() && bytes[i] != b']' {
                    if !bytes[i].is_ascii_digit() && bytes[i] != b'-' {
                        return Err(format!(
                            "unsupported char class in emergency_pattern {pattern:?}"
                        )
                        .into());
                    }
                    i += 1;
                }
                if i >= bytes.len() || i == start {
                    return Err(format!(
                        "unterminated char class in emergency_pattern {pattern:?}"
                    )
                    .into());
                }
                i += 1;
            }
            _ => return Err(format!("unsupported syntax in emergency_pattern {pattern:?}").into()),
        }
    }
    if depth != 0 {
        return Err(format!("unbalanced '(' in emergency_pattern {pattern:?}").into());
    }
    Ok(())
}

fn generate_travel(export: &Export) -> Result<String> {
    let mut out = String::new();
    writeln!(out, "// @generated by choros-gen; do not edit.")?;
    writeln!(
        out,
        "// Source data: Choros data export {}.",
        export.data_version
    )?;
    writeln!(out, "// License: Apache-2.0.\n")?;
    writeln!(
        out,
        "use crate::travel::{{\n    DrivingSide, ElectricalSupply, Info, PlugInfo, PlugStatus, PlugType, PlugUsage,\n    PlugVariant, SocketInfo,\n}};\n"
    )?;

    let countries = export.travel["countries"]
        .as_array()
        .ok_or("travel.json: missing countries array")?;
    let mut by_side: [Vec<usize>; 2] = [Vec::new(), Vec::new()];
    let mut by_plug: [Vec<usize>; 15] = Default::default();
    let mut supplies_rows: Vec<String> = Vec::with_capacity(countries.len());
    let mut usage_rows: Vec<String> = Vec::with_capacity(countries.len());

    out.push_str("pub(crate) static TRAVEL: &[Info] = &[\n");
    for (idx, record) in countries.iter().enumerate() {
        let country = required(record, "country")?;
        let driving = match optional(record, "driving_side")? {
            Some("left") => {
                by_side[0].push(idx);
                "Some(DrivingSide::Left)"
            }
            Some("right") => {
                by_side[1].push(idx);
                "Some(DrivingSide::Right)"
            }
            None | Some("") => "None",
            Some(other) => return Err(format!("unknown driving_side {other:?}").into()),
        };
        let voltage = record.get("voltage").and_then(Value::as_u64).unwrap_or(0);
        let frequency = record.get("frequency").and_then(Value::as_u64).unwrap_or(0);
        let mut plug_items = Vec::new();
        if let Some(arr) = record.get("plug_types").and_then(Value::as_array) {
            for item in arr {
                let s = item
                    .as_str()
                    .ok_or_else(|| format!("travel.json: non-string plug in {country}"))?;
                let (expr, pidx) = rust_plug_type(s)?;
                plug_items.push(expr);
                by_plug[pidx].push(idx);
            }
        }
        let em_nums = list(record, "emergency_numbers")?;
        let em_pat = optional(record, "emergency_pattern")?.unwrap_or("");
        if !em_pat.is_empty() {
            validate_emergency_pattern(em_pat)?;
        }
        writeln!(
            out,
            "    Info {{ country: {}, driving_side: {driving}, voltage: {voltage}, frequency: {frequency}, plug_types: &[{}], emergency_numbers: {em_nums}, emergency_pattern: {} }},",
            literal(country),
            plug_items.join(", "),
            literal(em_pat),
        )?;

        let mut sup_items = Vec::new();
        if let Some(arr) = record.get("electrical_supplies").and_then(Value::as_array) {
            for item in arr {
                let v = item["voltage"]
                    .as_u64()
                    .ok_or_else(|| format!("travel.json: bad supply voltage in {country}"))?;
                let f = item["frequency"]
                    .as_u64()
                    .ok_or_else(|| format!("travel.json: bad supply frequency in {country}"))?;
                sup_items.push(format!(
                    "ElectricalSupply {{ voltage: {v}, frequency: {f} }}"
                ));
            }
        }
        supplies_rows.push(format!("&[{}]", sup_items.join(", ")));

        let mut u_items = Vec::new();
        if let Some(arr) = record.get("plug_usages").and_then(Value::as_array) {
            for item in arr {
                let (pt_expr, _) = rust_plug_type(required(item, "type")?)?;
                let st_expr = match required(item, "status")? {
                    "mandatory" => "PlugStatus::Mandatory",
                    "standardized" => "PlugStatus::Standardized",
                    "permitted" => "PlugStatus::Permitted",
                    "legacy" => "PlugStatus::Legacy",
                    "reported" => "PlugStatus::Reported",
                    "unknown" => "PlugStatus::Unknown",
                    other => return Err(format!("unknown plug status {other:?}").into()),
                };
                let opt = |k: &str| -> Result<String> {
                    Ok(match optional(item, k)? {
                        Some(s) if !s.is_empty() => format!("Some({})", literal(s)),
                        _ => "None".to_owned(),
                    })
                };
                u_items.push(format!(
                    "PlugUsage {{ plug_type: {pt_expr}, status: {st_expr}, standard: {}, scope: {}, authority: {}, source: {}, verified_on: {} }}",
                    opt("standard")?,
                    opt("scope")?,
                    opt("authority")?,
                    opt("source")?,
                    opt("verified_on")?,
                ));
            }
        }
        usage_rows.push(format!("&[{}]", u_items.join(", ")));
    }
    out.push_str("];\n\n");

    out.push_str("pub(crate) static BY_DRIVING_SIDE: &[&[usize]; 2] = &[\n");
    for side in &by_side {
        let items: Vec<String> = side.iter().map(|i| i.to_string()).collect();
        writeln!(out, "    &[{}],", items.join(", "))?;
    }
    out.push_str("];\n\n");

    out.push_str("pub(crate) static BY_PLUG_TYPE: &[&[usize]; 15] = &[\n");
    for bucket in &by_plug {
        let items: Vec<String> = bucket.iter().map(|i| i.to_string()).collect();
        writeln!(out, "    &[{}],", items.join(", "))?;
    }
    out.push_str("];\n\n");

    out.push_str("pub(crate) static ELECTRICAL_SUPPLIES: &[&[ElectricalSupply]] = &[\n");
    for row in &supplies_rows {
        writeln!(out, "    {row},")?;
    }
    out.push_str("];\n\n");

    out.push_str("pub(crate) static PLUG_USAGES: &[&[PlugUsage]] = &[\n");
    for row in &usage_rows {
        writeln!(out, "    {row},")?;
    }
    out.push_str("];\n\n");

    let plugs = export.travel["plugs"]
        .as_array()
        .ok_or("travel.json: missing plugs array")?;
    if plugs.len() != 15 {
        return Err(format!("travel.json: expected 15 plugs, got {}", plugs.len()).into());
    }
    out.push_str("pub(crate) static PLUGS: &[(PlugInfo, &str, &str); 15] = &[\n");
    for p in plugs {
        let (pt_expr, _) = rust_plug_type(required(p, "type")?)?;
        let desc_en = required(p, "description")?;
        let descs = p["descriptions"]
            .as_object()
            .ok_or("travel.json: missing plug descriptions")?;
        let desc_pt = descs
            .get("pt")
            .and_then(Value::as_str)
            .ok_or("travel.json: missing pt plug description")?;
        let desc_es = descs
            .get("es")
            .and_then(Value::as_str)
            .ok_or("travel.json: missing es plug description")?;
        let vars = p["variants"]
            .as_array()
            .ok_or("travel.json: missing plug variants")?;
        let mut var_items = Vec::with_capacity(vars.len());
        for v in vars {
            let pins = v["pins"].as_u64().ok_or("travel.json: bad pins")?;
            let grounded = v["grounded"].as_bool().ok_or("travel.json: bad grounded")?;
            let amps = v["rated_amps"]
                .as_f64()
                .ok_or("travel.json: bad rated_amps")?;
            var_items.push(format!(
                "PlugVariant {{ pins: {pins}, grounded: {grounded}, rated_amps: {amps:?} }}"
            ));
        }
        writeln!(
            out,
            "    (PlugInfo {{ plug_type: {pt_expr}, description: {}, variants: &[{}] }}, {}, {}),",
            literal(desc_en),
            var_items.join(", "),
            literal(desc_pt),
            literal(desc_es),
        )?;
    }
    out.push_str("];\n\n");

    let sockets = export.travel["sockets"]
        .as_array()
        .ok_or("travel.json: missing sockets array")?;
    if sockets.len() != 15 {
        return Err(format!("travel.json: expected 15 sockets, got {}", sockets.len()).into());
    }
    out.push_str("pub(crate) static SOCKETS: &[SocketInfo; 15] = &[\n");
    for s in sockets {
        let (st_expr, _) = rust_plug_type(required(s, "type")?)?;
        let mut acc = Vec::new();
        if let Some(arr) = s.get("accepts").and_then(Value::as_array) {
            for item in arr {
                acc.push(rust_plug_type(item.as_str().ok_or("travel.json: bad accepts")?)?.0);
            }
        }
        let mut vdep = Vec::new();
        if let Some(arr) = s.get("variant_dependent").and_then(Value::as_array) {
            for item in arr {
                vdep.push(
                    rust_plug_type(item.as_str().ok_or("travel.json: bad variant_dependent")?)?.0,
                );
            }
        }
        writeln!(
            out,
            "    SocketInfo {{ socket_type: {st_expr}, accepts: &[{}], variant_dependent: &[{}] }},",
            acc.join(", "),
            vdep.join(", "),
        )?;
    }
    out.push_str("];\n");
    Ok(out)
}

fn validate_phone_pattern(pattern: &str, allow_captures: bool, allow_dollar: bool) -> Result<()> {
    let bytes = pattern.as_bytes();
    let mut i = 0usize;
    let mut depth = 0usize;
    let mut captures = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'0'..=b'9' | b'|' | b'?' => i += 1,
            b'$' if allow_dollar => i += 1,
            b'\\' => {
                if i + 1 >= bytes.len() || bytes[i + 1] != b'd' {
                    return Err(format!("unsupported escape in phone pattern {pattern:?}").into());
                }
                i += 2;
            }
            b'(' => {
                if i + 2 < bytes.len() && bytes[i + 1] == b'?' && bytes[i + 2] == b':' {
                    depth += 1;
                    i += 3;
                } else if allow_captures {
                    captures += 1;
                    if captures > 9 {
                        return Err(
                            format!("too many captures in phone pattern {pattern:?}").into()
                        );
                    }
                    depth += 1;
                    i += 1;
                } else {
                    return Err(
                        format!("unexpected capture group in phone pattern {pattern:?}").into(),
                    );
                }
            }
            b')' => {
                if depth == 0 {
                    return Err(format!("unbalanced ')' in phone pattern {pattern:?}").into());
                }
                depth -= 1;
                i += 1;
            }
            b'[' => {
                i += 1;
                let start = i;
                while i < bytes.len() && bytes[i] != b']' {
                    if !bytes[i].is_ascii_digit() && bytes[i] != b'-' {
                        return Err(
                            format!("unsupported char class in phone pattern {pattern:?}").into(),
                        );
                    }
                    i += 1;
                }
                if i >= bytes.len() || i == start {
                    return Err(
                        format!("unterminated char class in phone pattern {pattern:?}").into(),
                    );
                }
                i += 1;
            }
            b'{' => {
                i += 1;
                let start = i;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                if i == start {
                    return Err(format!("bad quantifier in phone pattern {pattern:?}").into());
                }
                if i < bytes.len() && bytes[i] == b',' {
                    i += 1;
                    let mstart = i;
                    while i < bytes.len() && bytes[i].is_ascii_digit() {
                        i += 1;
                    }
                    if i == mstart {
                        return Err(
                            format!("unbounded quantifier in phone pattern {pattern:?}").into()
                        );
                    }
                }
                if i >= bytes.len() || bytes[i] != b'}' {
                    return Err(
                        format!("unterminated quantifier in phone pattern {pattern:?}").into(),
                    );
                }
                i += 1;
            }
            _ => return Err(format!("unsupported syntax in phone pattern {pattern:?}").into()),
        }
    }
    if depth != 0 {
        return Err(format!("unbalanced '(' in phone pattern {pattern:?}").into());
    }
    Ok(())
}

fn generate_phone(export: &Export) -> Result<String> {
    let mut out = String::new();
    writeln!(out, "// @generated by choros-gen; do not edit.")?;
    writeln!(
        out,
        "// Source data: Choros data export {}.",
        export.data_version
    )?;
    writeln!(out, "// License: Apache-2.0.\n")?;
    writeln!(
        out,
        "use crate::phone::{{FormatRule, Metadata, NationalPrefixRule, TypePatterns}};\n"
    )?;

    let mut by_cc_main: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut by_cc_other: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut np_rules: Vec<String> = Vec::with_capacity(export.phone.len());
    let mut specific_rows: Vec<String> = Vec::with_capacity(export.phone.len());
    let mut type_rows: Vec<String> = Vec::with_capacity(export.phone.len());
    let mut format_rows: Vec<String> = Vec::with_capacity(export.phone.len());

    out.push_str("pub(crate) static PHONE: &[Metadata] = &[\n");
    for (idx, record) in export.phone.iter().enumerate() {
        let country = required(record, "country")?;
        let cc = required(record, "calling_code")?;
        let main_country = record
            .get("main_country")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if main_country {
            by_cc_main.entry(cc.to_owned()).or_default().push(idx);
        } else {
            by_cc_other.entry(cc.to_owned()).or_default().push(idx);
        }
        let opt_str = |key: &str| -> Result<String> {
            Ok(match optional(record, key)? {
                Some(s) if !s.is_empty() => format!("Some({})", literal(s)),
                _ => "None".to_owned(),
            })
        };
        let idd = opt_str("international_prefix")?;
        let np = opt_str("national_prefix")?;
        let ld_raw = optional(record, "leading_digits")?.unwrap_or("");
        if !ld_raw.is_empty() {
            validate_phone_pattern(ld_raw, false, false)?;
        }
        let ld = if ld_raw.is_empty() {
            "None".to_owned()
        } else {
            format!("Some({})", literal(ld_raw))
        };
        let nat_pat = optional(record, "national_pattern")?.unwrap_or("");
        if !nat_pat.is_empty() {
            validate_phone_pattern(nat_pat, false, false)?;
        }
        let mut lengths = Vec::new();
        if let Some(arr) = record.get("national_lengths").and_then(Value::as_array) {
            for item in arr {
                let v = item
                    .as_u64()
                    .ok_or_else(|| format!("phone.json: bad length in {country}"))?;
                lengths.push(v.to_string());
            }
        }
        let example = opt_str("example_number")?;
        writeln!(
            out,
            "    Metadata {{ country: {}, calling_code: {}, main_country: {main_country}, international_prefix: {idd}, national_prefix: {np}, leading_digits: {ld}, national_pattern: {}, national_lengths: &[{}], example_number: {example} }},",
            literal(country),
            literal(cc),
            literal(nat_pat),
            lengths.join(", "),
        )?;

        if let Some(rule) = record
            .get("national_prefix_rule")
            .and_then(Value::as_object)
        {
            let pat = rule
                .get("pattern")
                .and_then(Value::as_str)
                .ok_or_else(|| format!("phone.json: bad national_prefix_rule in {country}"))?;
            let transform = rule.get("transform").and_then(Value::as_str).unwrap_or("");
            validate_phone_pattern(pat, true, true)?;
            np_rules.push(format!(
                "Some(NationalPrefixRule {{ pattern: {}, transform: {} }})",
                literal(pat),
                literal(transform)
            ));
        } else {
            np_rules.push("None".to_owned());
        }

        let spec = optional(record, "specific_pattern")?.unwrap_or("");
        if !spec.is_empty() {
            validate_phone_pattern(spec, false, false)?;
        }
        specific_rows.push(literal(spec));

        if let Some(tp) = record.get("types").and_then(Value::as_object) {
            let get_tp = |k: &str| -> Result<&str> {
                let s = tp.get(k).and_then(Value::as_str).unwrap_or("");
                if !s.is_empty() {
                    validate_phone_pattern(s, false, false)?;
                }
                Ok(s)
            };
            type_rows.push(format!(
                "Some(TypePatterns {{ fixed_line: {}, mobile: {}, toll_free: {}, premium_rate: {}, shared_cost: {}, voip: {}, personal_number: {}, pager: {}, uan: {}, voicemail: {} }})",
                literal(get_tp("fixed_line")?),
                literal(get_tp("mobile")?),
                literal(get_tp("toll_free")?),
                literal(get_tp("premium_rate")?),
                literal(get_tp("shared_cost")?),
                literal(get_tp("voip")?),
                literal(get_tp("personal_number")?),
                literal(get_tp("pager")?),
                literal(get_tp("uan")?),
                literal(get_tp("voicemail")?),
            ));
        } else {
            type_rows.push("None".to_owned());
        }

        let mut fmt_items = Vec::new();
        if let Some(arr) = record.get("formats").and_then(Value::as_array) {
            for f in arr {
                let pat = required(f, "pattern")?;
                let fmt = optional(f, "format")?.unwrap_or("");
                let intl = optional(f, "intl_format")?.unwrap_or("");
                let ld = optional(f, "leading_digits")?.unwrap_or("");
                let np_rule = optional(f, "np_rule")?.unwrap_or("");
                validate_phone_pattern(pat, true, false)?;
                if !ld.is_empty() {
                    validate_phone_pattern(ld, false, false)?;
                }
                fmt_items.push(format!(
                    "FormatRule {{ pattern: {}, format: {}, intl_format: {}, leading_digits: {}, np_rule: {} }}",
                    literal(pat),
                    literal(fmt),
                    literal(intl),
                    literal(ld),
                    literal(np_rule),
                ));
            }
        }
        format_rows.push(format!("&[{}]", fmt_items.join(", ")));
    }
    out.push_str("];\n\n");

    let mut by_cc: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (cc, list) in by_cc_main {
        by_cc.entry(cc).or_default().extend(list);
    }
    for (cc, list) in by_cc_other {
        by_cc.entry(cc).or_default().extend(list);
    }
    out.push_str("pub(crate) static BY_CALLING_CODE: &[(&str, &[usize])] = &[\n");
    for (cc, list) in &by_cc {
        let items: Vec<String> = list.iter().map(|i| i.to_string()).collect();
        writeln!(out, "    ({}, &[{}]),", literal(cc), items.join(", "))?;
    }
    out.push_str("];\n\n");

    out.push_str("pub(crate) static NATIONAL_PREFIX_RULES: &[Option<NationalPrefixRule>] = &[\n");
    for row in &np_rules {
        writeln!(out, "    {row},")?;
    }
    out.push_str("];\n\n");

    out.push_str("pub(crate) static SPECIFIC_PATTERNS: &[&str] = &[\n");
    for row in &specific_rows {
        writeln!(out, "    {row},")?;
    }
    out.push_str("];\n\n");

    out.push_str("pub(crate) static TYPE_PATTERNS: &[Option<TypePatterns>] = &[\n");
    for row in &type_rows {
        writeln!(out, "    {row},")?;
    }
    out.push_str("];\n\n");

    out.push_str("pub(crate) static FORMATS: &[&[FormatRule]] = &[\n");
    for row in &format_rows {
        writeln!(out, "    {row},")?;
    }
    out.push_str("];\n");
    Ok(out)
}

fn rust_address_field(token: &str) -> Result<&'static str> {
    match token {
        "N" => Ok("Field::Name"),
        "O" => Ok("Field::Organization"),
        "A" => Ok("Field::Street"),
        "D" => Ok("Field::DependentLocality"),
        "C" => Ok("Field::City"),
        "S" => Ok("Field::State"),
        "Z" => Ok("Field::PostalCode"),
        "X" => Ok("Field::SortingCode"),
        _ => Err(format!("unknown address field token {token:?}").into()),
    }
}

fn validate_postal_pattern(pattern: &str) -> Result<()> {
    let bytes = pattern.as_bytes();
    let mut i = 0usize;
    let mut depth = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'0'..=b'9' | b'A'..=b'Z' | b' ' | b'-' | b'|' | b'?' | b'^' | b'$' => i += 1,
            b'\\' => {
                if i + 1 >= bytes.len() || !matches!(bytes[i + 1], b'd' | b'b' | b'-') {
                    return Err(format!("unsupported escape in postal pattern {pattern:?}").into());
                }
                i += 2;
            }
            b'(' => {
                if i + 2 < bytes.len() && bytes[i + 1] == b'?' && bytes[i + 2] == b':' {
                    depth += 1;
                    i += 3;
                } else {
                    depth += 1;
                    i += 1;
                }
            }
            b')' => {
                if depth == 0 {
                    return Err(format!("unbalanced ')' in postal pattern {pattern:?}").into());
                }
                depth -= 1;
                i += 1;
            }
            b'[' => {
                i += 1;
                let start = i;
                while i < bytes.len() && bytes[i] != b']' {
                    if bytes[i] == b'\\' {
                        if i + 1 >= bytes.len() || !matches!(bytes[i + 1], b'd' | b'-') {
                            return Err(format!(
                                "unsupported escape in postal char class {pattern:?}"
                            )
                            .into());
                        }
                        i += 2;
                    } else if matches!(bytes[i], b'0'..=b'9' | b'A'..=b'Z' | b' ' | b'-' | b'|') {
                        i += 1;
                    } else {
                        return Err(
                            format!("unsupported char in postal char class {pattern:?}").into()
                        );
                    }
                }
                if i >= bytes.len() || i == start {
                    return Err(
                        format!("unterminated char class in postal pattern {pattern:?}").into(),
                    );
                }
                i += 1;
            }
            b'{' => {
                i += 1;
                let start = i;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                if i == start {
                    return Err(format!("bad quantifier in postal pattern {pattern:?}").into());
                }
                if i < bytes.len() && bytes[i] == b',' {
                    i += 1;
                    let mstart = i;
                    while i < bytes.len() && bytes[i].is_ascii_digit() {
                        i += 1;
                    }
                    if i == mstart {
                        return Err(
                            format!("unbounded quantifier in postal pattern {pattern:?}").into(),
                        );
                    }
                }
                if i >= bytes.len() || bytes[i] != b'}' {
                    return Err(
                        format!("unterminated quantifier in postal pattern {pattern:?}").into(),
                    );
                }
                i += 1;
            }
            _ => return Err(format!("unsupported syntax in postal pattern {pattern:?}").into()),
        }
    }
    if depth != 0 {
        return Err(format!("unbalanced '(' in postal pattern {pattern:?}").into());
    }
    Ok(())
}

fn generate_address(export: &Export) -> Result<String> {
    let mut out = String::new();
    writeln!(out, "// @generated by choros-gen; do not edit.")?;
    writeln!(
        out,
        "// Source data: Choros data export {}.",
        export.data_version
    )?;
    writeln!(
        out,
        "// Address metadata from Google Address Data Service (libaddressinput), licensed under CC BY 4.0; normalized and adapted by Choros.\n"
    )?;
    writeln!(
        out,
        "use crate::address::{{Field, Format, SubdivisionFormat}};\n"
    )?;

    let formats = export.address["formats"]
        .as_array()
        .ok_or("address.json: missing formats array")?;
    out.push_str("pub(crate) static FORMATS: &[Format] = &[\n");
    for f in formats {
        let country = required(f, "country")?;
        let tmpl = required(f, "template")?;
        let opt_str = |key: &str| -> Result<String> {
            Ok(match optional(f, key)? {
                Some(s) if !s.is_empty() => format!("Some({})", literal(s)),
                _ => "None".to_owned(),
            })
        };
        let field_slice = |key: &str| -> Result<String> {
            let mut items = Vec::new();
            if let Some(arr) = f.get(key).and_then(Value::as_array) {
                for item in arr {
                    items
                        .push(rust_address_field(item.as_str().ok_or_else(|| {
                            format!("address.json: bad {key} in {country}")
                        })?)?);
                }
            }
            Ok(format!("&[{}]", items.join(", ")))
        };
        if let Some(pat) = optional(f, "postal_code_pattern")? {
            if !pat.is_empty() {
                validate_postal_pattern(pat)?;
            }
        }
        writeln!(
            out,
            "    Format {{ country: {}, template: {}, latin_template: {}, required: {}, uppercase: {}, postal_code_pattern: {}, postal_code_example: {}, postal_code_type: {}, state_type: {}, locality_type: {}, sublocality_type: {} }},",
            literal(country),
            literal(tmpl),
            opt_str("latin_template")?,
            field_slice("required")?,
            field_slice("uppercase")?,
            opt_str("postal_code_pattern")?,
            opt_str("postal_code_example")?,
            opt_str("postal_code_type")?,
            opt_str("state_type")?,
            opt_str("locality_type")?,
            opt_str("sublocality_type")?,
        )?;
    }
    out.push_str("];\n\n");

    let subs_obj = export.address["subdivisions"]
        .as_object()
        .ok_or("address.json: missing subdivisions object")?;
    let sorted_subs: BTreeMap<&str, &Value> =
        subs_obj.iter().map(|(k, v)| (k.as_str(), v)).collect();
    let mut by_code: BTreeMap<String, (usize, usize)> = BTreeMap::new();

    out.push_str(
        "pub(crate) static SUBDIVISIONS_BY_COUNTRY: &[(&str, &[SubdivisionFormat])] = &[\n",
    );
    for (c_idx, (cc, val)) in sorted_subs.iter().enumerate() {
        let arr = val
            .as_array()
            .ok_or_else(|| format!("address.json: subdivisions[{cc}] not an array"))?;
        writeln!(out, "    ({}, &[", literal(cc))?;
        for (s_idx, s) in arr.iter().enumerate() {
            let country = required(s, "country")?;
            let key = required(s, "key")?;
            let opt_s = |k: &str| -> Result<String> {
                Ok(match optional(s, k)? {
                    Some(v) if !v.is_empty() => format!("Some({})", literal(v)),
                    _ => "None".to_owned(),
                })
            };
            if let Some(code) = optional(s, "code")? {
                if !code.is_empty() {
                    by_code.entry(code.to_owned()).or_insert((c_idx, s_idx));
                }
            }
            if let Some(pat) = optional(s, "postal_code_pattern")? {
                if !pat.is_empty() {
                    validate_postal_pattern(pat)?;
                }
            }
            writeln!(
                out,
                "        SubdivisionFormat {{ country: {}, key: {}, code: {}, name: {}, latin_name: {}, postal_code_pattern: {}, postal_code_example: {} }},",
                literal(country),
                literal(key),
                opt_s("code")?,
                opt_s("name")?,
                opt_s("latin_name")?,
                opt_s("postal_code_pattern")?,
                opt_s("postal_code_example")?,
            )?;
        }
        out.push_str("    ]),\n");
    }
    out.push_str("];\n\n");

    out.push_str("pub(crate) static SUBDIVISION_BY_CODE: &[(&str, usize, usize)] = &[\n");
    for (code, (c_idx, s_idx)) in by_code {
        writeln!(out, "    ({}, {c_idx}, {s_idx}),", literal(&code))?;
    }
    out.push_str("];\n");
    Ok(out)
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
            iso_codes: Some("1.0".into()),
            iso_codes_ref: "abc".into(),
            countries,
            currencies,
            subdivisions: vec![],
            holidays: vec![],
            timezones: json!({"zones": [], "windows": []}),
            groups: vec![],
            locales: json!({"languages": [], "scripts": [], "language_aliases": {}, "likely_subtags": {}, "spoken_by_country": {}, "regions": []}),
            geo: json!({"borders": {}, "landlocked": []}),
            historic: vec![],
            preferences: vec![],
            travel: json!({"countries": [], "plugs": [], "sockets": []}),
            phone: vec![],
            address: json!({"formats": [], "subdivisions": {}}),
            names: json!({"locales": [], "countries": [], "regions": [], "groups": [], "currencies": [], "symbols": [], "languages": [], "scripts": [], "timezone_cities": [], "aliases": [], "parents": [], "native_countries": [], "native_languages": []}),
        }
    }

    #[test]
    fn iso_codes_release_is_optional() {
        let mut data = export(vec![], vec![]);
        let released = generate(&data).unwrap();
        assert!(released.contains("v1.20260101.0, with iso-codes 1.0 at commit abc.\n"));
        data.iso_codes = None;
        let unreleased = generate(&data).unwrap();
        assert!(unreleased.contains("v1.20260101.0, with iso-codes at commit abc.\n"));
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
    fn known_schemas_are_accepted() {
        assert!(check_schema(&json!({"schema_version": 1})).is_ok());
        assert!(check_schema(&json!({"schema_version": 2})).is_ok());
        for bad in [json!({}), json!({"schema_version": 3})] {
            let error = check_schema(&bad).unwrap_err().to_string();
            assert!(error.contains("schema_version"), "{error}");
        }
    }

    #[test]
    fn makeup_workdays_are_optional() {
        let mut data = export(vec![], vec![]);
        data.holidays = vec![json!({
            "code": "HU", "country": "HU", "weekend": ["saturday", "sunday"], "sources": [],
            "years": [{"year": 2026, "holidays": []}],
        })];
        let without = generate_holidays(&data).unwrap();
        assert!(without.contains("makeup_workdays: &[],"));
        assert!(!without.contains("MakeupWorkday"));

        data.holidays[0]["years"][0]["makeup_workdays"] = json!([
            {"date": "2026-01-10", "status": "confirmed", "source": "https://example.org"},
        ]);
        let with = generate_holidays(&data).unwrap();
        assert!(with.contains("HolidayType, MakeupWorkday, Source"));
        assert!(with.contains(
            "MakeupWorkday { date: Date::new_unchecked(2026, 1, 10), country: \"HU\", subdivision: None, note: None, source: \"https://example.org\", status: HolidayStatus::Confirmed },"
        ));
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
