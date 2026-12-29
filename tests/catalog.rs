use choros::{
    DATA_VERSION, by_alpha2, by_alpha3, by_country_numeric, by_currency_code, by_currency_numeric,
    countries, currencies,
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
    assert_eq!(countries().len(), 250);
    for country in countries() {
        assert_eq!(by_alpha2(country.alpha2), Some(country));
        assert_eq!(by_alpha3(country.alpha3), Some(country));
        if country.alpha2 != "XK" {
            assert_eq!(by_country_numeric(country.numeric), Some(country));
        }
    }
    let codes: HashSet<_> = currencies().iter().map(|c| c.code).collect();
    assert_eq!(codes.len(), currencies().len());
    for currency in currencies() {
        assert_eq!(by_currency_code(currency.code), Some(currency));
        assert_eq!(by_currency_numeric(currency.numeric), Some(currency));
    }
}

#[test]
fn kosovo_has_no_numeric_code() {
    let kosovo = by_alpha3("XKX").unwrap();
    assert_eq!((kosovo.name, kosovo.numeric), ("Kosovo", ""));
    assert_eq!(by_country_numeric(""), None);
}

#[test]
fn catalogs_are_sorted_and_versioned() {
    assert!(countries().is_sorted_by_key(|c| c.alpha2));
    assert!(currencies().is_sorted_by_key(|c| c.code));
    assert!(DATA_VERSION.starts_with("v1."));
}

#[test]
fn country_details() {
    let brazil = by_alpha2("BR").unwrap();
    assert_eq!(brazil.capital, Some("Brasília"));
    assert_eq!(
        (brazil.region_name, brazil.subregion_name),
        ("Americas", "South America")
    );
    assert_eq!(brazil.currencies, ["BRL"]);
    assert_eq!(brazil.languages, ["pt"]);
    assert_eq!(brazil.calling_codes, ["55"]);
    assert_eq!(brazil.tld, Some(".br"));
    assert!(brazil.independent && !brazil.user_assigned);
    assert!(by_alpha2("XK").unwrap().user_assigned);
    assert_eq!(by_alpha2("AQ").unwrap().capital, None);
}

#[test]
fn currency_details() {
    let real = by_currency_code("BRL").unwrap();
    assert_eq!((real.symbol, real.minor_units), (Some("R$"), 2));
    assert_eq!(real.countries, ["BR"]);
    assert_eq!(by_currency_code("JPY").unwrap().minor_units, 0);
    assert_eq!(by_currency_code("XAU").unwrap().symbol, None);
}

#[test]
fn countries_and_currencies_refer_to_each_other() {
    for country in countries() {
        for code in country.currencies {
            let currency = by_currency_code(code).unwrap();
            assert!(currency.countries.contains(&country.alpha2), "{code}");
        }
    }
    for currency in currencies() {
        for code in currency.countries {
            let country = by_alpha2(code).unwrap();
            assert!(country.currencies.contains(&currency.code), "{code}");
        }
    }
}
