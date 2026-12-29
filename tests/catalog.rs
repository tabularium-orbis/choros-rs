use choros::{DATA_VERSION, country, currency};
use std::collections::HashSet;

#[test]
fn country_code_lookups() {
    assert_eq!(country::by_alpha2("br").unwrap().name, "Brazil");
    assert_eq!(country::by_alpha3("bra").unwrap().alpha2, "BR");
    assert_eq!(country::by_numeric("076").unwrap().alpha2, "BR");
    assert_eq!(country::by_alpha2(" br\t").unwrap().alpha2, "BR");
    assert_eq!(country::by_alpha3(" BRA ").unwrap().alpha2, "BR");
    assert_eq!(country::by_numeric(" 076 ").unwrap().alpha2, "BR");
}

#[test]
fn currency_code_lookups() {
    assert_eq!(currency::by_code("usd").unwrap().name, "US Dollar");
    assert_eq!(currency::by_numeric("840").unwrap().code, "USD");
    assert_eq!(currency::by_numeric("999").unwrap().code, "XXX");
    assert_eq!(currency::by_code(" usd\t").unwrap().code, "USD");
    assert_eq!(currency::by_numeric(" 840 ").unwrap().code, "USD");
}

#[test]
fn unknown_codes_return_none() {
    for code in ["", "ZZ", "B", "B R", "BRA", "ß", "ın"] {
        assert!(country::by_alpha2(code).is_none(), "{code:?}");
    }
    assert!(country::by_alpha3("ZZZ").is_none());
    assert!(country::by_numeric("76").is_none());
    assert!(currency::by_code("ZZZ").is_none());
    assert!(currency::by_numeric("000").is_none());
}

#[test]
fn every_record_is_found_by_its_codes() {
    assert_eq!(country::all().len(), 250);
    for country in country::all() {
        assert_eq!(country::by_alpha2(country.alpha2), Some(country));
        assert_eq!(country::by_alpha3(country.alpha3), Some(country));
        if country.alpha2 != "XK" {
            assert_eq!(country::by_numeric(country.numeric), Some(country));
        }
    }
    let codes: HashSet<_> = currency::all().iter().map(|c| c.code).collect();
    assert_eq!(codes.len(), currency::all().len());
    for currency in currency::all() {
        assert_eq!(currency::by_code(currency.code), Some(currency));
        assert_eq!(currency::by_numeric(currency.numeric), Some(currency));
    }
}

#[test]
fn kosovo_has_no_numeric_code() {
    let kosovo = country::by_alpha3("XKX").unwrap();
    assert_eq!((kosovo.name, kosovo.numeric), ("Kosovo", ""));
    assert_eq!(country::by_numeric(""), None);
}

#[test]
fn catalogs_are_sorted_and_versioned() {
    assert!(country::all().is_sorted_by_key(|c| c.alpha2));
    assert!(currency::all().is_sorted_by_key(|c| c.code));
    assert!(DATA_VERSION.starts_with("v1."));
}

#[test]
fn country_details() {
    let brazil = country::by_alpha2("BR").unwrap();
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
    assert!(country::by_alpha2("XK").unwrap().user_assigned);
    assert_eq!(country::by_alpha2("AQ").unwrap().capital, None);
}

#[test]
fn currency_details() {
    let real = currency::by_code("BRL").unwrap();
    assert_eq!((real.symbol, real.minor_units), (Some("R$"), 2));
    assert_eq!(real.countries, ["BR"]);
    assert_eq!(currency::by_code("JPY").unwrap().minor_units, 0);
    assert_eq!(currency::by_code("XAU").unwrap().symbol, None);
}

#[test]
fn countries_and_currencies_refer_to_each_other() {
    for country in country::all() {
        for code in country.currencies {
            let currency = currency::by_code(code).unwrap();
            assert!(currency.countries.contains(&country.alpha2), "{code}");
        }
    }
    for currency in currency::all() {
        for code in currency.countries {
            let country = country::by_alpha2(code).unwrap();
            assert!(country.currencies.contains(&currency.code), "{code}");
        }
    }
}

#[test]
fn country_name_lookups() {
    let code = |name| country::by_name(name).map(|c| c.alpha2);
    assert_eq!(code(" bRaZiL "), Some("BR"));
    assert_eq!(code("Federative Republic of Brazil"), Some("BR"));
    assert_eq!(code("Czech Republic"), Some("CZ"));
    assert_eq!(code("TURKIYE"), Some("TR"));
    assert_eq!(code("Co\u{302}te d\u{2019}Ivoire"), Some("CI"));
    for name in ["", " ", "BR", "Atlantis"] {
        assert_eq!(code(name), None, "{name:?}");
    }
    for record in country::all() {
        let names = [record.name].into_iter().chain(record.official_name);
        for name in names.chain(record.aliases.iter().copied()) {
            assert_eq!(code(name), Some(record.alpha2), "{name}");
        }
    }
}

#[test]
fn currency_name_lookups() {
    let code = |name| currency::by_name(name).map(|c| c.code);
    assert_eq!(code(" brazilian REAL "), Some("BRL"));
    assert_eq!(code("Bolivar Soberano"), Some("VES"));
    for name in ["", " ", "BRL", "Galactic Credit"] {
        assert_eq!(code(name), None, "{name:?}");
    }
    for record in currency::all().iter().filter(|c| c.code != "VED") {
        assert_eq!(code(record.name), Some(record.code), "{}", record.name);
    }
}

#[test]
fn countries_have_coordinates() {
    let brazil = country::by_alpha2("BR").unwrap().coordinates.unwrap();
    assert!((brazil.latitude - -23.5333).abs() < 0.1, "{brazil:?}");
    assert!((brazil.longitude - -46.6167).abs() < 0.1, "{brazil:?}");
    let australia = country::by_alpha2("AU").unwrap().coordinates.unwrap();
    assert!((australia.latitude - -33.8667).abs() < 0.1, "{australia:?}");
    assert!(
        (australia.longitude - 151.2167).abs() < 0.1,
        "{australia:?}"
    );
    let without: Vec<&str> = country::all()
        .iter()
        .filter(|country| country.coordinates.is_none())
        .map(|country| country.alpha2)
        .collect();
    assert_eq!(without, ["BV", "HM"]);
}
