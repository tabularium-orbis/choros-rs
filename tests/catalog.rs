use choros::{
    by_alpha2, by_alpha3, by_country_numeric, by_currency_code, by_currency_numeric, countries,
    currencies,
};
use std::collections::HashSet;

#[test]
fn country_code_lookups() {
    assert_eq!(by_alpha2("br").unwrap().name, "Brazil");
    assert_eq!(by_alpha3("bra").unwrap().alpha2, "BR");
    assert_eq!(by_country_numeric("076").unwrap().alpha2, "BR");
}

#[test]
fn currency_code_lookups() {
    assert_eq!(by_currency_code("usd").unwrap().name, "US Dollar");
    assert_eq!(by_currency_numeric("840").unwrap().code, "USD");
    assert_eq!(by_currency_numeric("999").unwrap().code, "XXX");
}

#[test]
fn unknown_codes_return_none() {
    for code in ["", "ZZ", "B", " BR", "BRA", "ß", "ın"] {
        assert!(by_alpha2(code).is_none(), "{code:?}");
    }
    assert!(by_alpha3("ZZZ").is_none());
    assert!(by_country_numeric("76").is_none());
    assert!(by_currency_code("ZZZ").is_none());
    assert!(by_currency_numeric("000").is_none());
}

#[test]
fn every_record_is_found_by_its_codes() {
    assert_eq!(countries().len(), 249);
    for country in countries() {
        assert_eq!(by_alpha2(country.alpha2), Some(country));
        assert_eq!(by_alpha3(country.alpha3), Some(country));
        assert_eq!(by_country_numeric(country.numeric), Some(country));
    }
    let codes: HashSet<_> = currencies().iter().map(|c| c.code).collect();
    assert_eq!(codes.len(), currencies().len());
    for currency in currencies() {
        assert_eq!(by_currency_code(currency.code), Some(currency));
        assert_eq!(by_currency_numeric(currency.numeric), Some(currency));
    }
}
