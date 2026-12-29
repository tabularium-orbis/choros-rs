//! Runs the test cases of the data export, which record the results of the Go library.

use choros::{Subdivision, country, currency, subdivision};
use serde_json::{Value, json};

const CASES: &str = include_str!("../data/conformance.json");

#[test]
fn lookups_match_the_go_library() {
    let cases: Vec<Value> = serde_json::from_str(CASES).unwrap();
    let mut checked = 0;
    for case in &cases {
        let function = case["function"].as_str().unwrap();
        // This crate has no holiday calendars yet.
        if function.starts_with("holidays.") {
            continue;
        }
        let args: Vec<&str> = case["args"]
            .as_array()
            .unwrap()
            .iter()
            .map(|arg| arg.as_str().unwrap())
            .collect();
        assert_eq!(call(function, &args), case["want"], "{function} {args:?}");
        checked += 1;
    }
    assert!(checked > 800, "only {checked} cases");
}

fn call(function: &str, args: &[&str]) -> Value {
    match (function, args) {
        ("country.by_alpha2", [code]) => json!(country::by_alpha2(code).map(|c| c.alpha2)),
        ("country.by_alpha3", [code]) => json!(country::by_alpha3(code).map(|c| c.alpha2)),
        ("country.by_numeric", [code]) => json!(country::by_numeric(code).map(|c| c.alpha2)),
        ("country.by_name", [name]) => json!(country::by_name(name).map(|c| c.alpha2)),
        ("currency.by_code", [code]) => json!(currency::by_code(code).map(|c| c.code)),
        ("currency.by_numeric", [code]) => json!(currency::by_numeric(code).map(|c| c.code)),
        ("currency.by_name", [name]) => json!(currency::by_name(name).map(|c| c.code)),
        ("subdivision.by_code", [code]) => json!(subdivision::by_code(code).map(|s| s.code)),
        ("subdivision.by_name", [country, name]) => {
            json!(subdivision::by_name(country, name).map(|s| s.code))
        }
        ("subdivision.by_country", [country]) => codes(subdivision::by_country(country)),
        ("subdivision.top_level", [country]) => codes(subdivision::top_level(country)),
        ("subdivision.children", [parent]) => codes(subdivision::children(parent)),
        ("subdivision.by_category", [country, category]) => {
            codes(subdivision::by_category(country, category))
        }
        _ => panic!("no test for {function} with {args:?}"),
    }
}

fn codes(records: impl IntoIterator<Item = &'static Subdivision>) -> Value {
    records.into_iter().map(|s| s.code).collect()
}
