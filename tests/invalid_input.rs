// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Checks that invalid input returns the right error and never panics.

use persian_calendar::{DateError, GregorianDate, Month, PersianDate, days_in_month, is_leap_year};

#[test]
fn unsupported_years_are_rejected() {
    for year in [i32::MIN, -1, 0, 1205, 1499, i32::MAX] {
        let error = DateError::PersianYearOutOfRange { year };
        assert_eq!(PersianDate::new(year, 1, 1), Err(error));
        assert_eq!(PersianDate::from_month(year, Month::Mehr, 1), Err(error));
        assert_eq!(is_leap_year(year), Err(error));
        assert_eq!(days_in_month(year, Month::Esfand), Err(error));
    }
}

#[test]
fn invalid_months_are_rejected() {
    for month in [0, 13, u8::MAX] {
        let error = DateError::InvalidPersianMonth { month };
        assert_eq!(PersianDate::new(1404, month, 1), Err(error));
        assert_eq!(Month::try_from(month), Err(error));
    }
}

#[test]
fn invalid_days_are_rejected() {
    let cases = [
        (1404, Month::Farvardin, 0),
        (1404, Month::Farvardin, 32),
        (1404, Month::Mehr, 31),
        (1404, Month::Esfand, 30),
        (1403, Month::Esfand, 31),
        (1404, Month::Tir, u8::MAX),
    ];
    for (year, month, day) in cases {
        let error = DateError::InvalidPersianDay { year, month, day };
        assert_eq!(PersianDate::new(year, month.number(), day), Err(error));
        assert_eq!(PersianDate::from_month(year, month, day), Err(error));
    }
}

#[test]
fn the_first_problem_is_reported() {
    assert_eq!(
        PersianDate::new(0, 0, 0),
        Err(DateError::PersianYearOutOfRange { year: 0 })
    );
    assert_eq!(
        PersianDate::new(1404, 0, 0),
        Err(DateError::InvalidPersianMonth { month: 0 })
    );
}

#[test]
fn invalid_gregorian_dates_are_rejected() {
    let cases = [
        (i32::MIN, 1, 1),
        (0, 1, 1),
        (10_000, 1, 1),
        (i32::MAX, 1, 1),
        (2025, 0, 1),
        (2025, 13, 1),
        (2025, u8::MAX, 1),
        (2025, 1, 0),
        (2025, 1, 32),
        (2025, 4, 31),
        (2025, 2, 29),
        (1900, 2, 29),
        (2100, 2, 29),
        (2024, 2, 30),
    ];
    for (year, month, day) in cases {
        assert_eq!(
            GregorianDate::new(year, month, day),
            Err(DateError::InvalidGregorianDate { year, month, day })
        );
    }
    assert!(GregorianDate::new(2000, 2, 29).is_ok());
    assert!(GregorianDate::new(2024, 2, 29).is_ok());
}

#[test]
fn gregorian_dates_outside_the_range_are_rejected() {
    for (year, month, day) in [(1, 1, 1), (1827, 3, 21), (2120, 3, 21), (9999, 12, 31)] {
        let date = GregorianDate::new(year, month, day).unwrap();
        let error = DateError::GregorianDateOutOfRange { date };
        assert_eq!(PersianDate::from_gregorian(date), Err(error));
        assert_eq!(PersianDate::try_from(date), Err(error));
    }
}

#[test]
fn adding_days_stops_at_the_range() {
    let whole_range = PersianDate::MIN.days_until(PersianDate::MAX);
    assert_eq!(PersianDate::MAX.days_until(PersianDate::MIN), -whole_range);
    assert_eq!(
        PersianDate::MIN.checked_add_days(whole_range),
        Some(PersianDate::MAX)
    );
    assert_eq!(
        PersianDate::MAX.checked_add_days(-whole_range),
        Some(PersianDate::MIN)
    );

    assert_eq!(PersianDate::MIN.checked_add_days(-1), None);
    assert_eq!(PersianDate::MAX.checked_add_days(1), None);
    for date in [PersianDate::MIN, PersianDate::MAX] {
        assert_eq!(date.checked_add_days(0), Some(date));
        assert_eq!(date.checked_add_days(i32::MIN), None);
        assert_eq!(date.checked_add_days(i32::MAX), None);
    }
}
