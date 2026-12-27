// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Checks parsing, formatting, names and error messages.

use std::error::Error;

use persian_calendar::{DateError, GregorianDate, Month, ParseDateError, PersianDate, Weekday};

#[test]
fn dates_are_padded_to_ten_characters() {
    let date = PersianDate::new(1405, 1, 6).unwrap();
    assert_eq!(date.to_string(), "1405-01-06");
    assert_eq!(
        GregorianDate::new(7, 1, 2).unwrap().to_string(),
        "0007-01-02"
    );
}

#[test]
fn formatting_respects_width_fill_and_alignment() {
    let persian = PersianDate::new(1405, 10, 6).unwrap();
    let gregorian = GregorianDate::new(2026, 12, 27).unwrap();

    assert_eq!(format!("{persian:13}|"), "1405-10-06   |");
    assert_eq!(format!("{persian:<13}|"), "1405-10-06   |");
    assert_eq!(format!("{persian:>13}|"), "   1405-10-06|");
    assert_eq!(format!("{persian:^13}|"), " 1405-10-06  |");
    assert_eq!(format!("{persian:*^14}"), "**1405-10-06**");
    assert_eq!(format!("{persian:۰>12}"), "۰۰1405-10-06");
    assert_eq!(format!("{persian:4}"), "1405-10-06");

    assert_eq!(format!("{gregorian:>13}|"), "   2026-12-27|");
    assert_eq!(format!("{gregorian:*^14}"), "**2026-12-27**");
}

#[test]
fn precision_never_shortens_a_date() {
    let persian = PersianDate::new(1405, 10, 6).unwrap();
    let gregorian = GregorianDate::new(2026, 12, 27).unwrap();

    assert_eq!(format!("{persian:.4}"), "1405-10-06");
    assert_eq!(format!("{persian:.0}"), "1405-10-06");
    assert_eq!(format!("{persian:*>12.4}"), "**1405-10-06");
    assert_eq!(format!("{gregorian:.4}"), "2026-12-27");
    assert_eq!(format!("{gregorian:*>12.4}"), "**2026-12-27");
}

#[test]
fn other_text_forms_are_rejected() {
    let cases = [
        "",
        "1405",
        "1405-1-6",
        "1405-10-6",
        "1405-10-066",
        "1405/10/06",
        "1405/10-06",
        "1405-10/06",
        "14051006",
        " 1405-10-06",
        "1405-10-06 ",
        "+405-10-06",
        "-405-10-06",
        "1405-+1-06",
        "1405-10- 6",
        "14O5-10-06",
        "۱۴۰۵-۱۰-۰۶",
        // Ten bytes, with a two-byte character across a separator.
        "140é-10-06",
    ];
    for text in cases {
        assert_eq!(
            text.parse::<PersianDate>(),
            Err(ParseDateError::InvalidFormat),
            "{text:?}"
        );
    }
}

#[test]
fn impossible_dates_keep_their_cause() {
    let parse = |text: &str| text.parse::<PersianDate>();
    assert_eq!(
        parse("1404-12-30"),
        Err(ParseDateError::InvalidDate(DateError::InvalidPersianDay {
            year: 1404,
            month: Month::Esfand,
            day: 30
        }))
    );
    assert_eq!(
        parse("1404-99-01"),
        Err(ParseDateError::InvalidDate(
            DateError::InvalidPersianMonth { month: 99 }
        ))
    );
    assert_eq!(
        parse("9999-01-01"),
        Err(ParseDateError::InvalidDate(
            DateError::PersianYearOutOfRange { year: 9999 }
        ))
    );
}

#[test]
fn errors_explain_the_problem() {
    let gregorian = GregorianDate::new(1800, 1, 1).unwrap();
    let messages = [
        (
            PersianDate::new(1500, 1, 1).unwrap_err(),
            "Persian year 1500 is outside the supported range 1206 to 1498",
        ),
        (
            PersianDate::new(1404, 13, 1).unwrap_err(),
            "Persian month 13 is not between 1 and 12",
        ),
        (
            PersianDate::new(1404, 12, 30).unwrap_err(),
            "Esfand 1404 has no day 30",
        ),
        (
            GregorianDate::new(2025, 2, 29).unwrap_err(),
            "year 2025, month 2, day 29 is not a valid Gregorian date",
        ),
        (
            PersianDate::from_gregorian(gregorian).unwrap_err(),
            "Gregorian date 1800-01-01 is outside the supported range 1827-03-22 to 2120-03-20",
        ),
    ];
    for (error, message) in messages {
        assert_eq!(error.to_string(), message);
    }

    let format_error = "x".parse::<PersianDate>().unwrap_err();
    assert_eq!(
        format_error.to_string(),
        "expected a date in the form YYYY-MM-DD"
    );
    assert!(format_error.source().is_none());

    let date_error = "1404-12-30".parse::<PersianDate>().unwrap_err();
    assert_eq!(
        date_error.to_string(),
        "the date is not valid: Esfand 1404 has no day 30"
    );
    assert_eq!(
        date_error.source().unwrap().to_string(),
        "Esfand 1404 has no day 30"
    );
}

#[test]
fn months_have_numbers_and_names() {
    let names: Vec<_> = (1..=12)
        .map(|number| {
            let month = Month::try_from(number).unwrap();
            assert_eq!(month.number(), number);
            (month.name(), month.persian_name())
        })
        .collect();
    assert_eq!(
        names,
        [
            ("Farvardin", "فروردین"),
            ("Ordibehesht", "اردیبهشت"),
            ("Khordad", "خرداد"),
            ("Tir", "تیر"),
            ("Mordad", "مرداد"),
            ("Shahrivar", "شهریور"),
            ("Mehr", "مهر"),
            ("Aban", "آبان"),
            ("Azar", "آذر"),
            ("Dey", "دی"),
            ("Bahman", "بهمن"),
            ("Esfand", "اسفند"),
        ]
    );
}

#[test]
fn weekdays_have_names() {
    assert_eq!(Weekday::Saturday.name(), "Saturday");
    assert_eq!(Weekday::Saturday.persian_name(), "شنبه");
    assert_eq!(Weekday::Tuesday.persian_name(), "سه\u{200c}شنبه");
    assert_eq!(Weekday::Friday.persian_name(), "جمعه");
}
