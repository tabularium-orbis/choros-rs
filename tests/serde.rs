//! Compares serialized records with the data export and round-trips value types.

use std::fmt::Debug;

use choros::*;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

/// Reparses numbers as `f64`, since the export writes whole floats as integers.
fn normalize(value: &mut Value) {
    match value {
        Value::Number(n) => *value = json!(n.as_f64().unwrap()),
        Value::Array(items) => items.iter_mut().for_each(normalize),
        Value::Object(map) => map.values_mut().for_each(normalize),
        _ => {}
    }
}

fn parse(text: &str) -> Value {
    let mut value = serde_json::from_str(text).unwrap();
    normalize(&mut value);
    value
}

fn encode<T: Serialize + ?Sized>(value: &T) -> Value {
    parse(&serde_json::to_string(value).unwrap())
}

fn assert_records<T: Serialize>(records: &[T], want: &Value) {
    let want = want.as_array().unwrap();
    assert!(!want.is_empty());
    assert_eq!(records.len(), want.len());
    for (record, want) in records.iter().zip(want) {
        assert_eq!(&encode(record), want);
    }
}

macro_rules! export {
    ($name:literal) => {
        parse(include_str!(concat!("../data/", $name, ".json")))
    };
}

#[test]
fn flat_catalogs_match_the_export() {
    let mut countries = export!("countries");
    for want in countries.as_array_mut().unwrap() {
        // The export leaves out the flag, which is derived from the code.
        let code = want["alpha2"].as_str().unwrap();
        want["flag"] = json!(country::by_alpha2(code).unwrap().flag);
    }
    assert_records(country::all(), &countries);
    assert_records(currency::all(), &export!("currencies"));
    assert_records(subdivision::all(), &export!("subdivisions"));
    assert_records(group::all(), &export!("groups"));
    assert_records(historic::all(), &export!("historic"));
    assert_records(preferences::all(), &export!("preferences"));
    assert_records(timezone::all(), &export!("timezones")["zones"]);
    assert_records(address::all(), &export!("address")["formats"]);
}

#[test]
fn address_subdivisions_match_the_export() {
    for (country, want) in export!("address")["subdivisions"].as_object().unwrap() {
        assert_eq!(&encode(&address::subdivisions(country)), want, "{country}");
    }
}

#[test]
fn locales_match_the_export() {
    let export = export!("locales");
    assert_records(locale::all_languages(), &export["languages"]);
    assert_records(locale::all_scripts(), &export["scripts"]);
    for (country, want) in export["spoken_by_country"].as_object().unwrap() {
        assert_eq!(&encode(&locale::spoken_in(country)), want, "{country}");
    }
}

#[test]
fn holidays_match_the_export() {
    let mut export = export!("holidays");
    for want in export.as_array_mut().unwrap() {
        let code = want["code"].as_str().unwrap().to_owned();
        let code = code.as_str();
        let calendar = holidays::calendar(code);
        assert_eq!(encode(&calendar.sources()), want["sources"], "{code}");
        for year in want["years"].as_array_mut().unwrap() {
            // The export states the calendar once instead of on each holiday.
            let mut makeup = year.get("makeup_workdays").cloned().unwrap_or(json!([]));
            let holidays = year["holidays"].as_array_mut().unwrap();
            for day in holidays.iter_mut().chain(makeup.as_array_mut().unwrap()) {
                day["country"] = json!(code[..2]);
                if code.len() > 2 {
                    day["subdivision"] = json!(code);
                }
            }
            let number = year["year"].as_f64().unwrap() as i32;
            assert_eq!(
                encode(calendar.holidays(number)),
                year["holidays"],
                "{code} {number}"
            );
            assert_eq!(
                encode(calendar.makeup_workdays(number)),
                makeup,
                "{code} {number}"
            );
        }
    }
}

#[test]
fn phone_metadata_matches_the_export() {
    let mut export = export!("phone");
    for want in export.as_array_mut().unwrap() {
        // Formatting and classification rules are private to the crate.
        for key in [
            "formats",
            "national_prefix_rule",
            "specific_pattern",
            "types",
        ] {
            want.as_object_mut().unwrap().remove(key);
        }
    }
    assert_records(phone::all(), &export);
}

#[test]
fn travel_matches_the_export() {
    let mut export = export!("travel");
    for want in export["countries"].as_array_mut().unwrap() {
        let want = want.as_object_mut().unwrap();
        let country = want["country"].as_str().unwrap().to_owned();
        for (key, got) in [
            (
                "electrical_supplies",
                encode(travel::electrical_supplies(&country)),
            ),
            ("plug_usages", encode(travel::plug_usages(&country))),
        ] {
            let listed = want.remove(key).unwrap_or(json!([]));
            assert_eq!(got, listed, "{country} {key}");
        }
    }
    assert_records(travel::all(), &export["countries"]);
    for want in export["plugs"].as_array_mut().unwrap() {
        want.as_object_mut().unwrap().remove("descriptions");
        let plug = travel::plug_details(want["type"].as_str().unwrap()).unwrap();
        assert_eq!(&encode(plug), want);
    }
    for want in export["sockets"].as_array_mut().unwrap() {
        let socket = travel::socket_details(want["type"].as_str().unwrap()).unwrap();
        let mut got = encode(socket);
        // The export may leave out empty lists.
        for value in [&mut got, &mut *want] {
            value
                .as_object_mut()
                .unwrap()
                .retain(|_, v| v.as_array().is_none_or(|a| !a.is_empty()));
        }
        assert_eq!(&got, want);
    }
}

fn round_trip<T: Serialize + DeserializeOwned + PartialEq + Debug>(value: T, want: Value) {
    assert_eq!(serde_json::to_value(&value).unwrap(), want);
    assert_eq!(serde_json::from_value::<T>(want).unwrap(), value);
}

#[test]
fn enums_use_their_wire_names() {
    macro_rules! check {
        ($($ty:ident: $($variant:ident)+;)+) => {
            $($(round_trip($ty::$variant, json!($ty::$variant.as_str()));)+)+
        };
    }
    check! {
        AddressField: Name Organization Street DependentLocality City State PostalCode SortingCode;
        AddressIssueCode: UnknownCountry MissingRequired InvalidPostalCode PostalCodeStateMismatch;
        GroupCategory: Customs Economic Military Political Regional;
        Direction: Ltr Rtl;
        PhoneType: Unknown FixedLine Mobile FixedOrMobile TollFree PremiumRate SharedCost Voip
            PersonalNumber Pager Uan Voicemail;
        MeasurementSystem: Metric Us Uk;
        TemperatureUnit: Celsius Fahrenheit;
        PaperSize: A4 UsLetter;
        HourCycle: H12 H24;
        DateOrder: Dmy Mdy Ymd;
        CalendarSystem: Gregorian Buddhist Persian;
        NumberingSystem: Latin Arabic ArabicExt Bengali Devanagari Myanmar;
        DrivingSide: Left Right;
        PlugType: A B C D E F G H I J K L M N O;
        PlugStatus: Mandatory Standardized Permitted Legacy Reported Unknown;
    }
    round_trip(Weekday::Sunday, json!("sunday"));
    round_trip(HolidayType::Government, json!("government"));
    round_trip(HolidayStatus::Provisional, json!("provisional"));
    round_trip(LanguageStatus::DeFactoOfficial, json!("de_facto_official"));
    round_trip(LanguageStatus::Unofficial, json!(""));
    round_trip(LanguageScope::Macrolanguage, json!("M"));
    round_trip(LanguageType::Constructed, json!("C"));
    assert!(serde_json::from_value::<PlugType>(json!("Z")).is_err());
}

#[test]
fn value_types_round_trip_and_validate() {
    round_trip(Date::new(2028, 2, 29).unwrap(), json!("2028-02-29"));
    for bad in ["2027-02-29", "2027-2-1", ""] {
        assert!(serde_json::from_value::<Date>(json!(bad)).is_err(), "{bad}");
    }

    round_trip(
        locale::parse_bcp47("zh-Hant-TW").unwrap(),
        json!("zh-Hant-TW"),
    );
    assert!(serde_json::from_value::<Tag>(json!("not a tag")).is_err());
    round_trip(
        locale::parse_accept_language("pt-BR, *;q=0.5"),
        json!([{"tag": "pt-BR", "quality": 1.0}, {"quality": 0.5, "wildcard": true}]),
    );

    round_trip(
        Coordinates {
            latitude: -23.5,
            longitude: -46.625,
        },
        json!({"latitude": -23.5, "longitude": -46.625}),
    );
    round_trip(
        ElectricalSupply {
            voltage: 127,
            frequency: 60,
        },
        json!({"voltage": 127, "frequency": 60}),
    );
    round_trip(
        PlugVariant {
            pins: 2,
            grounded: false,
            rated_amps: 2.5,
        },
        json!({"pins": 2, "grounded": false, "rated_amps": 2.5}),
    );
    round_trip(
        AddressIssue {
            field: None,
            code: AddressIssueCode::UnknownCountry,
        },
        json!({"code": "unknown_country"}),
    );
}

#[test]
fn computed_records_serialize() {
    assert_eq!(
        serde_json::to_value(phone::parse("+5511999999999", "").unwrap()).unwrap(),
        json!({
            "country": "BR",
            "calling_code": "55",
            "national": "11999999999",
            "e164": "+5511999999999",
            "type": "mobile",
        })
    );
    assert_eq!(
        serde_json::to_value(AddressInput {
            city: "Recife",
            street_lines: &["Rua A, 1"],
            ..Default::default()
        })
        .unwrap(),
        json!({"street_lines": ["Rua A, 1"], "city": "Recife"})
    );
}
