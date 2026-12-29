use choros::{country, subdivision};

fn code(country: &str, name: &str) -> Option<&'static str> {
    subdivision::by_name(country, name).map(|s| s.code)
}

#[test]
fn code_and_country_lookups() {
    assert_eq!(subdivision::by_code(" br-sp ").unwrap().name, "São Paulo");
    assert_eq!(subdivision::by_country("br").len(), 27);
    assert!(subdivision::by_code("ZZ-XX").is_none());
    assert!(subdivision::by_code("\u{131}n-ap").is_none());
    for country in ["", "ZZ", "B", "ß"] {
        assert!(subdivision::by_country(country).is_empty(), "{country:?}");
    }
}

#[test]
fn every_record_is_found() {
    let all = subdivision::all();
    assert_eq!(all.len(), 5046);
    assert!(all.is_sorted_by_key(|s| s.code));
    for record in all {
        assert_eq!(subdivision::by_code(record.code), Some(record));
        assert!(
            country::by_alpha2(record.country).is_some(),
            "{}",
            record.code
        );
        assert!(subdivision::by_country(record.country).contains(record));
        assert!(subdivision::by_name(record.country, record.name).is_some());
        if let Some(parent) = record.parent {
            assert!(subdivision::children(parent).any(|s| s == record));
        }
    }
}

#[test]
fn names_ignore_case_and_diacritics() {
    assert_eq!(code("BR", "sao paulo"), Some("BR-SP"));
    assert_eq!(code("BR", "Sa\u{303}o Paulo"), Some("BR-SP"));
    assert_eq!(code("TR", "KIRKLARELI"), Some("TR-39"));
    assert_eq!(code("TR", "KIRKLARELİ"), Some("TR-39"));
    assert_eq!(code("VN", "nam dinh"), Some("VN-67"));
    assert_eq!(code("BR", "not a state"), None);
    assert_eq!(code("BR", " "), None);
}

#[test]
fn partial_names_match() {
    assert_eq!(code("ES", "Cataluna"), Some("ES-CT"));
    assert_eq!(code("ES", "Catalunya"), Some("ES-CT"));
    assert_eq!(code("ES", "Madrid"), Some("ES-M"));
}

#[test]
fn category_and_parent_queries() {
    assert_eq!(subdivision::by_category("BR", " state ").count(), 26);
    let children: Vec<_> = subdivision::children("az-nx").map(|s| s.code).collect();
    assert_eq!(children.len(), 8);
    assert_eq!(children[0], "AZ-BAB");
    let top: Vec<_> = subdivision::top_level("az").map(|s| s.code).collect();
    assert!(top.contains(&"AZ-NX") && !top.contains(&"AZ-BAB"));
}
