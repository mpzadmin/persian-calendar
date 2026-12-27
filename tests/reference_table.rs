// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Compares every supported year with a transcription of the leap-year table
//! published by Iran's calendar authority. The transcription has not been
//! compared with the authority's original PDF.
//!
//! `data/kabise.txt` is an unmodified copy (CC0 1.0) of the file at
//! <https://github.com/roozbehp/persiancalendar>, commit
//! 63562e04042fd9735b0aaa555719830311c6981d, SHA-256
//! 39e85faf0235c1c60087c27be92fae9d6571b83261b9690c76e90f49899500a8.

use persian_calendar::{MAX_YEAR, MIN_YEAR, Month, PersianDate, days_in_month, is_leap_year};

const REFERENCE_TABLE: &str = include_str!("data/kabise.txt");

struct ReferenceYear<'a> {
    year: i32,
    is_leap: bool,
    new_year: &'a str,
}

/// Each line holds a Persian year, marked with stars if it is a leap year, and
/// the Gregorian date of its first day.
fn reference_years() -> impl Iterator<Item = ReferenceYear<'static>> {
    REFERENCE_TABLE
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .map(|line| {
            let mut columns = line.split_whitespace();
            let year = columns.next().expect("year column");
            let new_year = columns.next().expect("date column");
            ReferenceYear {
                year: year.trim_end_matches('*').parse().expect("year number"),
                is_leap: year.ends_with('*'),
                new_year,
            }
        })
}

#[test]
fn table_covers_exactly_the_supported_years() {
    let years: Vec<i32> = reference_years().map(|reference| reference.year).collect();
    assert_eq!(years, (MIN_YEAR..=MAX_YEAR).collect::<Vec<_>>());
}

#[test]
fn leap_years_match() {
    for ReferenceYear { year, is_leap, .. } in reference_years() {
        assert_eq!(is_leap_year(year), Ok(is_leap), "year {year}");
        let last_day = if is_leap { 30 } else { 29 };
        assert_eq!(
            days_in_month(year, Month::Esfand),
            Ok(last_day),
            "year {year}"
        );
    }
}

#[test]
fn new_year_dates_match() {
    for ReferenceYear { year, new_year, .. } in reference_years() {
        let first_day = PersianDate::new(year, 1, 1).unwrap();
        assert_eq!(
            first_day.to_gregorian().to_string(),
            new_year,
            "year {year}"
        );
    }
}
