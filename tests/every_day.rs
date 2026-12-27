// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Walks through every supported day and checks each operation on it.

use persian_calendar::{GregorianDate, Month, PersianDate, Weekday, days_in_month, is_leap_year};

const SUPPORTED_DAYS: i32 = 107_016;

const WEEK: [Weekday; 7] = [
    Weekday::Saturday,
    Weekday::Sunday,
    Weekday::Monday,
    Weekday::Tuesday,
    Weekday::Wednesday,
    Weekday::Thursday,
    Weekday::Friday,
];

/// The next Gregorian day, found by validation alone so that the test does not
/// depend on the day-number formulas it is checking.
fn next_gregorian(date: GregorianDate) -> GregorianDate {
    let (year, month, day) = (date.year(), date.month(), date.day());
    GregorianDate::new(year, month, day + 1)
        .or_else(|_| GregorianDate::new(year, month + 1, 1))
        .or_else(|_| GregorianDate::new(year + 1, 1, 1))
        .unwrap()
}

/// The next Persian day, found from the month lengths.
fn next_persian(date: PersianDate) -> Option<PersianDate> {
    let (year, month) = (date.year(), date.month().number());
    PersianDate::new(year, month, date.day() + 1)
        .or_else(|_| PersianDate::new(year, month + 1, 1))
        .or_else(|_| PersianDate::new(year + 1, 1, 1))
        .ok()
}

#[test]
fn every_day_is_consistent() {
    let mut persian = PersianDate::MIN;
    let mut gregorian = GregorianDate::new(1827, 3, 22).unwrap();
    // 1827-03-22 was a Thursday, which is position 5 in the week.
    let mut weekday = 5;
    let mut day_of_year = 1;
    let mut offset = 0;

    loop {
        assert_eq!(persian.to_gregorian(), gregorian);
        assert_eq!(PersianDate::from_gregorian(gregorian), Ok(persian));
        assert_eq!(persian.weekday(), WEEK[weekday], "{persian}");
        assert_eq!(persian.day_of_year(), day_of_year, "{persian}");
        assert_eq!(Ok(persian.is_leap_year()), is_leap_year(persian.year()));
        assert_eq!(PersianDate::MIN.checked_add_days(offset), Some(persian));
        assert_eq!(persian.checked_add_days(-offset), Some(PersianDate::MIN));
        assert_eq!(PersianDate::MIN.days_until(persian), offset);
        assert_eq!(persian.to_string().parse(), Ok(persian));

        let next = next_persian(persian);
        assert_eq!(persian.checked_add_days(1), next, "{persian}");
        let Some(next) = next else { break };
        assert!(next > persian);

        day_of_year = if next.year() == persian.year() {
            day_of_year + 1
        } else {
            1
        };
        persian = next;
        gregorian = next_gregorian(gregorian);
        weekday = (weekday + 1) % 7;
        offset += 1;
    }

    assert_eq!(persian, PersianDate::MAX);
    assert_eq!(gregorian, GregorianDate::new(2120, 3, 20).unwrap());
    assert_eq!(offset + 1, SUPPORTED_DAYS);
}

#[test]
fn known_dates_match() {
    let known = [
        ((1357, 11, 22), (1979, 2, 11), Weekday::Sunday),
        ((1403, 12, 30), (2025, 3, 20), Weekday::Thursday),
        ((1404, 1, 1), (2025, 3, 21), Weekday::Friday),
    ];
    for ((year, month, day), (g_year, g_month, g_day), weekday) in known {
        let date = PersianDate::new(year, month, day).unwrap();
        assert_eq!(
            date.to_gregorian(),
            GregorianDate::new(g_year, g_month, g_day).unwrap()
        );
        assert_eq!(date.weekday(), weekday);
    }
}

#[test]
fn month_lengths_follow_the_calendar() {
    let lengths = |year| {
        (1..=12)
            .map(|month| days_in_month(year, Month::try_from(month).unwrap()).unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        lengths(1403),
        [31, 31, 31, 31, 31, 31, 30, 30, 30, 30, 30, 30]
    );
    assert_eq!(
        lengths(1404),
        [31, 31, 31, 31, 31, 31, 30, 30, 30, 30, 30, 29]
    );
}
