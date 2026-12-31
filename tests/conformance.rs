//! Runs every test case of the data export, which record the results of the Go library.

use choros::{
    Coordinates, Date, Subdivision, address, country, currency, geo, group, historic, holidays,
    locale, names, phone, preferences, search, subdivision, timezone, travel,
};
use serde_json::{Value, json};

const CASES: &str = include_str!("../data/conformance.json");

#[test]
fn lookups_and_holidays_match_the_go_library() {
    let cases: Vec<Value> = serde_json::from_str(CASES).unwrap();
    let mut checked = 0;
    for case in &cases {
        let function = case["function"].as_str().unwrap();
        let args = case["args"].as_array().map(Vec::as_slice).unwrap_or(&[]);
        let want_error = case.get("error").and_then(Value::as_str);
        let (got, got_error) = call(function, args);
        assert_eq!(got_error, want_error, "{function} {args:?}");
        if want_error.is_none() {
            if matches!(
                function,
                "geo.distance_km" | "geo.distance_miles" | "geo.bearing"
            ) {
                if let Some(want_f) = case["want"].as_f64() {
                    let got_f = got
                        .as_f64()
                        .unwrap_or_else(|| panic!("{function} {args:?}: got {got}, want {want_f}"));
                    assert!(
                        (got_f - want_f).abs() <= 1e-6,
                        "{function} {args:?}: got {got_f}, want {want_f}"
                    );
                } else {
                    assert_eq!(got, case["want"], "{function} {args:?}");
                }
            } else {
                assert_eq!(got, case["want"], "{function} {args:?}");
            }
        }
        checked += 1;
    }
    assert!(checked > 4700, "only {checked} cases");
}

fn str_arg(args: &[Value], index: usize) -> &str {
    args[index].as_str().unwrap()
}

fn date_arg(args: &[Value], index: usize) -> Date {
    str_arg(args, index).parse().unwrap()
}

fn call(function: &str, args: &[Value]) -> (Value, Option<&'static str>) {
    match function {
        "country.by_alpha2" => (
            json!(country::by_alpha2(str_arg(args, 0)).map(|c| c.alpha2)),
            None,
        ),
        "country.by_alpha3" => (
            json!(country::by_alpha3(str_arg(args, 0)).map(|c| c.alpha2)),
            None,
        ),
        "country.by_numeric" => (
            json!(country::by_numeric(str_arg(args, 0)).map(|c| c.alpha2)),
            None,
        ),
        "country.by_name" => (
            json!(country::by_name(str_arg(args, 0)).map(|c| c.alpha2)),
            None,
        ),
        "currency.by_code" => (
            json!(currency::by_code(str_arg(args, 0)).map(|c| c.code)),
            None,
        ),
        "currency.by_numeric" => (
            json!(currency::by_numeric(str_arg(args, 0)).map(|c| c.code)),
            None,
        ),
        "currency.by_name" => (
            json!(currency::by_name(str_arg(args, 0)).map(|c| c.code)),
            None,
        ),
        "subdivision.by_code" => (
            json!(subdivision::by_code(str_arg(args, 0)).map(|s| s.code)),
            None,
        ),
        "subdivision.by_name" => (
            json!(subdivision::by_name(str_arg(args, 0), str_arg(args, 1)).map(|s| s.code)),
            None,
        ),
        "subdivision.by_country" => (codes(subdivision::by_country(str_arg(args, 0))), None),
        "subdivision.top_level" => (codes(subdivision::top_level(str_arg(args, 0))), None),
        "subdivision.children" => (codes(subdivision::children(str_arg(args, 0))), None),
        "subdivision.by_category" => (
            codes(subdivision::by_category(str_arg(args, 0), str_arg(args, 1))),
            None,
        ),
        "holidays.coverage" => (json!(holidays::calendar(str_arg(args, 0)).coverage()), None),
        "holidays.is_holiday" => (
            json!(holidays::calendar(str_arg(args, 0)).is_holiday(date_arg(args, 1))),
            None,
        ),
        "holidays.makeup_workdays" => {
            let year = args[1].as_i64().unwrap() as i32;
            let days = holidays::calendar(str_arg(args, 0)).makeup_workdays(year);
            let dates: Vec<String> = days.iter().map(|m| m.date.to_string()).collect();
            (json!(dates), None)
        }
        "holidays.is_makeup_workday" => (
            json!(holidays::calendar(str_arg(args, 0)).is_makeup_workday(date_arg(args, 1))),
            None,
        ),
        "holidays.is_business_day" => {
            match holidays::calendar(str_arg(args, 0)).is_business_day(date_arg(args, 1)) {
                Ok(v) => (json!(v), None),
                Err(_) => (Value::Null, Some("no_coverage")),
            }
        }
        "holidays.business_days_between" => {
            match holidays::calendar(str_arg(args, 0))
                .business_days_between(date_arg(args, 1), date_arg(args, 2))
            {
                Ok(v) => (json!(v), None),
                Err(_) => (Value::Null, Some("no_coverage")),
            }
        }
        "holidays.add_business_days" => {
            let n = args[2].as_i64().unwrap() as i32;
            match holidays::calendar(str_arg(args, 0)).add_business_days(date_arg(args, 1), n) {
                Ok(d) => (json!(d.to_string()), None),
                Err(_) => (Value::Null, Some("no_coverage")),
            }
        }
        "holidays.next_holiday" => {
            match holidays::calendar(str_arg(args, 0)).next_holiday(date_arg(args, 1)) {
                Ok(h) => (json!(h.date.to_string()), None),
                Err(_) => (Value::Null, Some("no_coverage")),
            }
        }
        "timezone.by_id" => (json!(timezone::by_id(str_arg(args, 0)).map(|z| z.id)), None),
        "timezone.canonical" => (json!(timezone::canonical(str_arg(args, 0))), None),
        "timezone.resolve" => (
            json!(timezone::resolve(str_arg(args, 0)).map(|z| z.id)),
            None,
        ),
        "timezone.is_alias" => (json!(timezone::is_alias(str_arg(args, 0))), None),
        "timezone.aliases" => (json!(timezone::aliases(str_arg(args, 0))), None),
        "timezone.countries_for" => (json!(timezone::countries_for(str_arg(args, 0))), None),
        "timezone.by_country" => (
            timezone::by_country(str_arg(args, 0))
                .map(|z| z.id)
                .collect(),
            None,
        ),
        "timezone.from_windows" => {
            let territory = args.get(1).and_then(Value::as_str);
            (
                json!(timezone::from_windows(str_arg(args, 0), territory)),
                None,
            )
        }
        "timezone.to_windows" => (json!(timezone::to_windows(str_arg(args, 0))), None),
        "timezone.nearest" => {
            let coords = Coordinates {
                latitude: args[0].as_f64().unwrap(),
                longitude: args[1].as_f64().unwrap(),
            };
            (json!(timezone::nearest(coords).map(|(z, _)| z.id)), None)
        }
        "names.country" => (
            json!(names::country(str_arg(args, 0), str_arg(args, 1))),
            None,
        ),
        "names.country_short" => (
            json!(names::country_short(str_arg(args, 0), str_arg(args, 1))),
            None,
        ),
        "names.region" => (
            json!(names::region(str_arg(args, 0), str_arg(args, 1))),
            None,
        ),
        "names.currency" => (
            json!(names::currency(str_arg(args, 0), str_arg(args, 1))),
            None,
        ),
        "names.currency_symbol" => (
            json!(names::currency_symbol(str_arg(args, 0), str_arg(args, 1))),
            None,
        ),
        "names.timezone_city" => (
            json!(names::timezone_city(str_arg(args, 0), str_arg(args, 1))),
            None,
        ),
        "names.native_country" => (json!(names::native_country(str_arg(args, 0))), None),
        "names.group" => (
            json!(names::group(str_arg(args, 0), str_arg(args, 1))),
            None,
        ),
        "names.language" => (
            json!(names::language(str_arg(args, 0), str_arg(args, 1))),
            None,
        ),
        "names.script" => (
            json!(names::script(str_arg(args, 0), str_arg(args, 1))),
            None,
        ),
        "names.native_language" => (json!(names::native_language(str_arg(args, 0))), None),
        "group.by_code" => (
            json!(group::by_code(str_arg(args, 0)).map(|g| g.code)),
            None,
        ),
        "group.members" => (json!(group::members(str_arg(args, 0))), None),
        "group.is_member" => (
            json!(group::is_member(str_arg(args, 0), str_arg(args, 1))),
            None,
        ),
        "group.by_country" => (
            group::by_country(str_arg(args, 0))
                .map(|g| g.code)
                .collect(),
            None,
        ),
        "group.by_category" => (
            group::by_category(str_arg(args, 0))
                .map(|g| g.code)
                .collect(),
            None,
        ),
        "locale.by_language" => (
            json!(locale::by_language(str_arg(args, 0)).map(|l| l.code)),
            None,
        ),
        "locale.by_script" => (
            json!(locale::by_script(str_arg(args, 0)).map(|s| s.code)),
            None,
        ),
        "locale.likely_script" => (
            json!(locale::likely_script(str_arg(args, 0)).map(|s| s.code)),
            None,
        ),
        "locale.by_country" => (
            locale::by_country(str_arg(args, 0))
                .map(|l| l.code)
                .collect(),
            None,
        ),
        "locale.spoken_in" => (
            locale::spoken_in(str_arg(args, 0))
                .iter()
                .map(|e| e.language)
                .collect(),
            None,
        ),
        "locale.official_in" => (
            locale::official_in(str_arg(args, 0))
                .into_iter()
                .map(|l| l.code)
                .collect(),
            None,
        ),
        "locale.parse_bcp47" => match locale::parse_bcp47(str_arg(args, 0)) {
            Ok(t) => (json!(t.to_string()), None),
            Err(_) => (Value::Null, Some("invalid_tag")),
        },
        "locale.maximize" => (
            json!(
                locale::parse_bcp47(str_arg(args, 0))
                    .unwrap()
                    .maximize()
                    .to_string()
            ),
            None,
        ),
        "locale.minimize" => (
            json!(
                locale::parse_bcp47(str_arg(args, 0))
                    .unwrap()
                    .minimize()
                    .to_string()
            ),
            None,
        ),
        "locale.script_direction" => (
            json!(
                locale::parse_bcp47(str_arg(args, 0))
                    .unwrap()
                    .script_direction()
                    .as_str()
            ),
            None,
        ),
        "locale.match_accept_language" => {
            let supported: Vec<locale::Tag> = args[1]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| locale::parse_bcp47(v.as_str().unwrap()).unwrap())
                .collect();
            (
                json!(
                    locale::match_accept_language(str_arg(args, 0), &supported)
                        .map(|t| t.to_string())
                ),
                None,
            )
        }
        "search.countries" => (
            search::countries(str_arg(args, 0))
                .into_iter()
                .map(|c| c.alpha2)
                .collect(),
            None,
        ),
        "search.currencies" => (
            search::currencies(str_arg(args, 0))
                .into_iter()
                .map(|c| c.code)
                .collect(),
            None,
        ),
        "search.timezones" => (
            search::timezones(str_arg(args, 0))
                .into_iter()
                .map(|z| z.id)
                .collect(),
            None,
        ),
        "search.languages" => (
            search::languages(str_arg(args, 0))
                .into_iter()
                .map(|l| l.code)
                .collect(),
            None,
        ),
        "search.scripts" => (
            search::scripts(str_arg(args, 0))
                .into_iter()
                .map(|s| s.code)
                .collect(),
            None,
        ),
        "search.groups" => (
            search::groups(str_arg(args, 0))
                .into_iter()
                .map(|g| g.code)
                .collect(),
            None,
        ),
        "search.subdivisions" => {
            let countries: Vec<&str> = args
                .get(1)
                .and_then(Value::as_array)
                .map(|arr| arr.iter().map(|v| v.as_str().unwrap()).collect())
                .unwrap_or_default();
            (
                search::subdivisions(str_arg(args, 0), &countries)
                    .into_iter()
                    .map(|s| s.code)
                    .collect(),
                None,
            )
        }
        "geo.neighbors" => (json!(geo::neighbors(str_arg(args, 0))), None),
        "geo.shares_border" => (
            json!(geo::shares_border(str_arg(args, 0), str_arg(args, 1))),
            None,
        ),
        "geo.has_land_borders" => (json!(geo::has_land_borders(str_arg(args, 0))), None),
        "geo.is_landlocked" => (json!(geo::is_landlocked(str_arg(args, 0))), None),
        "geo.landlocked" => (json!(geo::landlocked()), None),
        "geo.distance_km" => (
            json!(geo::distance_km(str_arg(args, 0), str_arg(args, 1))),
            None,
        ),
        "geo.distance_miles" => (
            json!(geo::distance_miles(str_arg(args, 0), str_arg(args, 1))),
            None,
        ),
        "geo.bearing" => (
            json!(geo::bearing(str_arg(args, 0), str_arg(args, 1))),
            None,
        ),
        "geo.nearest" => {
            let coords = Coordinates {
                latitude: args[0].as_f64().unwrap(),
                longitude: args[1].as_f64().unwrap(),
            };
            (json!(geo::nearest(coords).map(|(c, _)| c.alpha2)), None)
        }
        "historic.by_code" => (
            json!(historic::by_code(str_arg(args, 0)).map(|h| h.code)),
            None,
        ),
        "historic.by_former_alpha2" => (
            historic::by_former_alpha2(str_arg(args, 0))
                .map(|h| h.code)
                .collect(),
            None,
        ),
        "historic.by_successor" => (
            historic::by_successor(str_arg(args, 0))
                .map(|h| h.code)
                .collect(),
            None,
        ),
        "preferences.by_country" => (
            json!(preferences::by_country(str_arg(args, 0)).map(|p| p.country)),
            None,
        ),
        "preferences.is_weekend" => (
            json!(preferences::is_weekend(str_arg(args, 0), date_arg(args, 1))),
            None,
        ),
        "preferences.is_business_day" => (
            json!(preferences::is_business_day(
                str_arg(args, 0),
                date_arg(args, 1)
            )),
            None,
        ),
        "preferences.next_business_day" => (
            json!(preferences::next_business_day(str_arg(args, 0), date_arg(args, 1)).to_string()),
            None,
        ),
        "preferences.add_business_days" => (
            json!(
                preferences::add_business_days(
                    str_arg(args, 0),
                    date_arg(args, 1),
                    args[2].as_i64().unwrap() as i32
                )
                .to_string()
            ),
            None,
        ),
        "preferences.business_days_between" => (
            json!(preferences::business_days_between(
                str_arg(args, 0),
                date_arg(args, 1),
                date_arg(args, 2)
            )),
            None,
        ),
        "travel.by_country" => (
            json!(travel::by_country(str_arg(args, 0)).map(|t| t.country)),
            None,
        ),
        "travel.by_driving_side" => (
            travel::by_driving_side(str_arg(args, 0))
                .map(|t| t.country)
                .collect(),
            None,
        ),
        "travel.by_plug_type" => (
            travel::by_plug_type(str_arg(args, 0))
                .map(|t| t.country)
                .collect(),
            None,
        ),
        "travel.is_emergency_number" => (
            json!(travel::is_emergency_number(
                str_arg(args, 0),
                str_arg(args, 1)
            )),
            None,
        ),
        "travel.electrical_supplies" => (
            travel::electrical_supplies(str_arg(args, 0))
                .iter()
                .map(|s| json!([s.voltage, s.frequency]))
                .collect(),
            None,
        ),
        "travel.plug_details" => (
            json!(travel::plug_details(str_arg(args, 0)).map(|p| p.plug_type.as_str())),
            None,
        ),
        "travel.plug_description" => (
            json!(travel::plug_description(str_arg(args, 0), str_arg(args, 1))),
            None,
        ),
        "travel.socket_details" => (
            match travel::socket_details(str_arg(args, 0)) {
                Some(s) => json!({
                    "accepts": s.accepts.iter().map(|p| p.as_str()).collect::<Vec<_>>(),
                    "variant_dependent": s.variant_dependent.iter().map(|p| p.as_str()).collect::<Vec<_>>(),
                }),
                None => Value::Null,
            },
            None,
        ),
        "travel.plug_usages" => (
            travel::plug_usages(str_arg(args, 0))
                .iter()
                .map(|u| json!([u.plug_type.as_str(), u.status.as_str()]))
                .collect(),
            None,
        ),
        "phone.by_country" => (
            json!(phone::by_country(str_arg(args, 0)).map(|m| m.country)),
            None,
        ),
        "phone.validate_national" => (
            json!(phone::validate_national(str_arg(args, 0), str_arg(args, 1))),
            None,
        ),
        "phone.validate_e164" => (json!(phone::validate_e164(str_arg(args, 0))), None),
        "phone.classify" => (
            json!(phone::classify(str_arg(args, 0), str_arg(args, 1)).as_str()),
            None,
        ),
        "phone.format_e164" => (
            json!(phone::format_e164(str_arg(args, 0), str_arg(args, 1))),
            None,
        ),
        "phone.format_national" => (
            json!(phone::format_national(str_arg(args, 0), str_arg(args, 1))),
            None,
        ),
        "phone.format_international" => (
            json!(phone::format_international(
                str_arg(args, 0),
                str_arg(args, 1)
            )),
            None,
        ),
        "phone.format_dialing" => (
            json!(phone::format_dialing(
                str_arg(args, 0),
                str_arg(args, 1),
                str_arg(args, 2)
            )),
            None,
        ),
        "phone.parse_e164" => match phone::parse_e164(str_arg(args, 0)) {
            Ok(n) => (
                json!({"country": n.country, "e164": n.e164, "type": n.number_type.as_str()}),
                None,
            ),
            Err(_) => (Value::Null, Some("invalid_number")),
        },
        "phone.parse_e164_candidates" => match phone::parse_e164_candidates(str_arg(args, 0)) {
            Ok(list) => (list.into_iter().map(|n| n.country).collect(), None),
            Err(_) => (Value::Null, Some("invalid_number")),
        },
        "phone.parse" => match phone::parse(str_arg(args, 0), str_arg(args, 1)) {
            Ok(n) => (
                json!({"country": n.country, "e164": n.e164, "type": n.number_type.as_str()}),
                None,
            ),
            Err(_) => (Value::Null, Some("invalid_number")),
        },
        "phone.parse_with_extension" => {
            match phone::parse_with_extension(str_arg(args, 0), str_arg(args, 1)) {
                Ok((n, ext)) => (
                    json!({
                        "country": n.country,
                        "e164": n.e164,
                        "type": n.number_type.as_str(),
                        "extension": ext,
                    }),
                    None,
                ),
                Err(_) => (Value::Null, Some("invalid_number")),
            }
        }
        "phone.rfc3966" => (
            json!(phone::format_rfc3966(str_arg(args, 0), str_arg(args, 1))),
            None,
        ),
        "address.by_country" => (
            json!(address::by_country(str_arg(args, 0)).map(|f| f.country)),
            None,
        ),
        "address.requires_field" => (
            json!(
                address::Field::parse(str_arg(args, 1))
                    .is_some_and(|f| address::requires_field(str_arg(args, 0), f))
            ),
            None,
        ),
        "address.subdivisions" => (
            address::subdivisions(str_arg(args, 0))
                .iter()
                .map(|s| s.key)
                .collect(),
            None,
        ),
        "address.by_subdivision" => (
            json!(address::by_subdivision(str_arg(args, 0)).map(|s| s.key)),
            None,
        ),
        "address.validate_postal_code" => (
            json!(address::validate_postal_code(
                str_arg(args, 0),
                str_arg(args, 1)
            )),
            None,
        ),
        "address.validate_subdivision_postal_code" => (
            json!(address::validate_subdivision_postal_code(
                str_arg(args, 0),
                str_arg(args, 1),
                str_arg(args, 2)
            )),
            None,
        ),
        "address.render" => {
            let (streets, input) = address_input(args, 1);
            let input = address::Input {
                street_lines: &streets,
                ..input
            };
            (json!(address::render(str_arg(args, 0), &input)), None)
        }
        "address.render_latin" => {
            let (streets, input) = address_input(args, 1);
            let input = address::Input {
                street_lines: &streets,
                ..input
            };
            (json!(address::render_latin(str_arg(args, 0), &input)), None)
        }
        "address.validate" => {
            let (streets, input) = address_input(args, 1);
            let input = address::Input {
                street_lines: &streets,
                ..input
            };
            (
                address::validate(str_arg(args, 0), &input)
                    .into_iter()
                    .map(|iss| json!([iss.field.map_or("", |f| f.as_str()), iss.code.as_str()]))
                    .collect(),
                None,
            )
        }
        _ => panic!("no test for {function} with {args:?}"),
    }
}

fn address_input(args: &[Value], index: usize) -> (Vec<&str>, address::Input<'_>) {
    let obj = args[index].as_object().unwrap();
    let get = |k: &str| obj.get(k).and_then(Value::as_str).unwrap_or("");
    let streets: Vec<&str> = obj
        .get("street_lines")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().map(|v| v.as_str().unwrap()).collect())
        .unwrap_or_default();
    let input = address::Input {
        name: get("name"),
        organization: get("organization"),
        street_lines: &[],
        dependent_locality: get("dependent_locality"),
        city: get("city"),
        state: get("state"),
        postal_code: get("postal_code"),
        sorting_code: get("sorting_code"),
    };
    (streets, input)
}

fn codes(records: impl IntoIterator<Item = &'static Subdivision>) -> Value {
    records.into_iter().map(|s| s.code).collect()
}
