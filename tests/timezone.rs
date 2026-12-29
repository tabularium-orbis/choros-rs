use choros::{Coordinates, timezone};

#[test]
fn canonical_and_alias_lookups() {
    let sp = timezone::by_id("America/Sao_Paulo").unwrap();
    assert_eq!(sp.id, "America/Sao_Paulo");
    assert!(sp.countries.contains(&"BR"));
    assert_eq!(sp.windows, Some("E. South America Standard Time"));
    assert!(timezone::is_valid("America/Sao_Paulo"));
    assert!(timezone::is_valid("UTC"));
    assert!(timezone::is_valid("Etc/UTC"));
    assert!(!timezone::is_valid("america/sao_paulo"));
    assert!(!timezone::is_valid("Asia/Calcutta"));

    assert_eq!(timezone::by_id("UTC"), None);
    assert_eq!(timezone::by_id("Asia/Calcutta"), None);
    assert!(timezone::is_alias("Asia/Calcutta"));
    assert!(!timezone::is_alias("Asia/Kolkata"));
    assert_eq!(timezone::canonical("us/eastern"), Some("America/New_York"));
    assert_eq!(
        timezone::resolve("Asia/Calcutta").unwrap().id,
        "Asia/Kolkata"
    );
    assert!(timezone::aliases("America/Sao_Paulo").contains(&"Brazil/East"));
}

#[test]
fn country_and_windows_mappings() {
    let br: Vec<_> = timezone::by_country("br").collect();
    assert!(br.len() >= 10);
    let xk: Vec<_> = timezone::by_country("XK").collect();
    assert_eq!(xk.len(), 1);
    assert_eq!(xk[0].id, "Europe/Belgrade");
    assert!(timezone::countries_for("Europe/Zurich").contains(&"CH"));

    assert_eq!(
        timezone::from_windows("Eastern Standard Time", None),
        Some("America/New_York")
    );
    assert_eq!(
        timezone::from_windows("Eastern Standard Time", Some("CA")),
        Some("America/Toronto")
    );
    assert_eq!(timezone::from_windows("UTC", None), Some("Etc/UTC"));
    assert_eq!(
        timezone::to_windows("Asia/Calcutta"),
        Some("India Standard Time")
    );
    assert_eq!(timezone::to_windows("etc/utc"), Some("UTC"));
}

#[test]
fn nearest_and_distance() {
    let sp = Coordinates {
        latitude: -23.5505,
        longitude: -46.6333,
    };
    let (zone, dist) = timezone::nearest(sp).unwrap();
    assert_eq!(zone.id, "America/Sao_Paulo");
    assert!(dist < 20.0, "unexpected distance {dist}");
    assert_eq!(sp.distance_km(sp), 0.0);
    assert!(
        timezone::nearest(Coordinates {
            latitude: f64::NAN,
            longitude: 0.0
        })
        .is_none()
    );
    assert!(
        timezone::nearest(Coordinates {
            latitude: 91.0,
            longitude: 0.0
        })
        .is_none()
    );
    assert!(timezone::all().len() >= 300);
}
