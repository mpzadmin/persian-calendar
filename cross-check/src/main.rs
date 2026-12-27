// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Compares every supported day with ICU4X.
//!
//! Both libraries use a 33-year leap rule in this range, so agreement is a
//! consistency check and not independent proof of the calendar itself.

use icu_calendar::Date;
use icu_calendar::cal::Gregorian;
use persian_calendar::PersianDate;

fn main() {
    let mut date = PersianDate::MIN;
    let mut days = 1;
    loop {
        let icu = Date::try_new_persian(date.year(), date.month().number(), date.day())
            .unwrap_or_else(|error| panic!("ICU4X rejects {date}: {error}"))
            .to_calendar(Gregorian);
        let ours = date.to_gregorian();
        assert_eq!(
            (ours.year(), ours.month(), ours.day()),
            (
                icu.year().extended_year(),
                icu.month().ordinal,
                icu.day_of_month().0
            ),
            "{date}"
        );
        match date.checked_add_days(1) {
            Some(next) => date = next,
            None => break,
        }
        days += 1;
    }
    println!("{days} days match ICU4X");
}
