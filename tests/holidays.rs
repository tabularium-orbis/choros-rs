use choros::holidays::{self, Date, HolidayType, Weekday};

#[test]
fn date_validation_and_arithmetic() {
    assert!(Date::new(2024, 2, 29).is_some());
    assert!(Date::new(2026, 2, 29).is_none());
    assert!(Date::new(2026, 0, 1).is_none());
    assert!(Date::new(2026, 13, 1).is_none());

    let d: Date = "2026-01-01".parse().unwrap();
    assert_eq!((d.year(), d.month(), d.day()), (2026, 1, 1));
    assert_eq!(d.weekday(), Weekday::Thursday);
    assert_eq!(d.to_string(), "2026-01-01");
    assert_eq!(d.add_days(365).to_string(), "2027-01-01");
    assert_eq!(d.add_days(-1).to_string(), "2025-12-31");
    assert_eq!(d.add_days(10).days_since(d), 10);

    for bad in ["", "2026-1-1", "2026-02-29", "2026/01/01", "abcd-01-01"] {
        assert!(bad.parse::<Date>().is_err(), "{bad:?}");
    }
}

#[test]
fn supported_calendars_and_metadata() {
    // Minimums, so that data releases can add calendars but not drop them.
    assert!(holidays::supported_countries().len() >= 47);
    assert!(holidays::supported_subdivisions().len() >= 113);

    let br = holidays::for_country(" br ");
    assert_eq!(
        (br.code(), br.country(), br.subdivision()),
        ("BR", "BR", None)
    );
    assert!(br.has_coverage(2026));
    assert!(!br.has_coverage(1999));
    assert!(!br.sources().is_empty());
    assert!(holidays::for_country("DE-BY").coverage().is_empty());

    let by = holidays::for_subdivision(" de-by ");
    assert_eq!(
        (by.code(), by.country(), by.subdivision()),
        ("DE-BY", "DE", Some("DE-BY"))
    );
    assert!(holidays::for_subdivision("DE").coverage().is_empty());
}

#[test]
fn optional_days_and_between() {
    let br = holidays::for_country("BR");
    let carnival = Date::new(2026, 2, 16).unwrap();
    let entry = br.holiday_on(carnival).unwrap();
    assert_eq!(entry.kind, HolidayType::Optional);
    assert!(!br.is_holiday(carnival));
    assert!(br.is_business_day(carnival).unwrap());

    let jan1 = Date::new(2026, 1, 1).unwrap();
    let may1 = Date::new(2026, 5, 1).unwrap();
    let entries = br.between(jan1, may1).unwrap();
    assert!(entries.iter().any(|h| h.date == carnival));
    assert_eq!(br.between(may1, jan1).unwrap(), entries);
    assert!(br.between(jan1, jan1).unwrap().is_empty());

    let err = br
        .between(Date::new(2025, 12, 31).unwrap(), jan1)
        .unwrap_err();
    assert_eq!((err.code(), err.year()), ("BR", 2025));
    assert!(err.to_string().contains("BR"));
}

#[test]
fn national_convenience_functions() {
    let jan1 = Date::new(2026, 1, 1).unwrap();
    assert!(holidays::has_coverage("BR", 2026));
    assert!(!holidays::by_country("BR", 2026).is_empty());
    assert!(holidays::is_holiday("BR", jan1));
    assert!(holidays::holiday_on("BR", jan1).is_some());
    assert!(!holidays::is_business_day("BR", jan1).unwrap());
    assert_eq!(
        holidays::next_business_day("BR", jan1).unwrap(),
        Date::new(2026, 1, 2).unwrap()
    );
    assert!(holidays::next_holiday("BR", jan1).is_ok());
    assert!(
        holidays::business_days_between("BR", jan1, Date::new(2027, 1, 1).unwrap()).unwrap() > 240
    );
}
