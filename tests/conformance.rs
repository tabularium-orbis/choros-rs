//! Runs every test case of the data export, which record the results of the Go library.

use choros::{Date, Subdivision, country, currency, holidays, subdivision};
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
        _ => panic!("no test for {function} with {args:?}"),
    }
}

fn codes(records: impl IntoIterator<Item = &'static Subdivision>) -> Value {
    records.into_iter().map(|s| s.code).collect()
}
