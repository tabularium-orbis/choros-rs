//! Runs every test case of the data export, which record the results of the Go library.

use choros::{
    Coordinates, Date, Subdivision, country, currency, group, holidays, locale, names, search,
    subdivision, timezone,
};
use serde_json::{Value, json};

const CASES: &str = include_str!("../data/conformance.json");

#[test]
fn lookups_and_holidays_match_the_go_library() {
    let cases: Vec<Value> = serde_json::from_str(CASES).unwrap();
    let mut checked = 0;
    for case in &cases {
        let function = case["function"].as_str().unwrap();
        let args = case["args"].as_array().unwrap();
        let want_error = case.get("error").and_then(Value::as_str);
        let (got, got_error) = call(function, args);
        assert_eq!(got_error, want_error, "{function} {args:?}");
        if want_error.is_none() {
            assert_eq!(got, case["want"], "{function} {args:?}");
        }
        checked += 1;
    }
    assert!(checked > 2900, "only {checked} cases");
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
        _ => panic!("no test for {function} with {args:?}"),
    }
}

fn codes(records: impl IntoIterator<Item = &'static Subdivision>) -> Value {
    records.into_iter().map(|s| s.code).collect()
}
