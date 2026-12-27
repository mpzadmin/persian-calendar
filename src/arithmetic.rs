// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Conversions between calendar fields and a shared day number.
//!
//! Day 1 is 0001-01-01 in the proleptic Gregorian calendar. Every function
//! expects fields that have already been validated.

use crate::Weekday;

/// First supported Solar Hijri year.
pub const MIN_YEAR: i32 = 1206;

/// Last supported Solar Hijri year.
pub const MAX_YEAR: i32 = 1498;

/// Day number of 1 Farvardin of year 1 under the 33-year rule.
const PERSIAN_EPOCH: i32 = 226_895;

/// The rule places 8 leap years in every 33. It reproduces the official table
/// for all supported years, but not the astronomical calendar indefinitely,
/// which is why the range is limited.
pub(crate) const fn is_leap(year: i32) -> bool {
    (25 * year + 11) % 33 < 8
}

const fn days_before_year(year: i32) -> i32 {
    365 * (year - 1) + (8 * year + 21) / 33
}

pub(crate) const fn days_before_month(month: u8) -> i32 {
    let months = month as i32 - 1;
    if month <= 7 {
        31 * months
    } else {
        30 * months + 6
    }
}

pub(crate) const fn day_number_from_persian(year: i32, month: u8, day: u8) -> i32 {
    PERSIAN_EPOCH + days_before_year(year) + days_before_month(month) + day as i32 - 1
}

pub(crate) const fn persian_from_day_number(day_number: i32) -> (i32, u8, u8) {
    let days = day_number - PERSIAN_EPOCH;
    // 33 years contain 12,053 days.
    let year = 1 + (33 * days + 3) / 12_053;
    let day_of_year = days - days_before_year(year);
    // The first six months have 31 days each, 186 in total.
    let (month, day) = if day_of_year < 186 {
        (day_of_year / 31 + 1, day_of_year % 31 + 1)
    } else {
        let rest = day_of_year - 186;
        (rest / 30 + 7, rest % 30 + 1)
    };
    (year, month as u8, day as u8)
}

// The Gregorian functions count years from 1 March, so that the leap day is
// the last day of the year and month lengths follow one formula.

pub(crate) const fn day_number_from_gregorian(year: i32, month: u8, day: u8) -> i32 {
    let shifted_year = if month <= 2 { year - 1 } else { year };
    let months_since_march = (month as i32 + 9) % 12;
    let day_of_year = (153 * months_since_march + 2) / 5 + day as i32 - 1;
    365 * shifted_year + shifted_year / 4 - shifted_year / 100 + shifted_year / 400 + day_of_year
        - 305
}

pub(crate) const fn gregorian_from_day_number(day_number: i32) -> (i32, u8, u8) {
    let days = day_number + 305;
    // 400 years contain 146,097 days.
    let cycle = days / 146_097;
    let day_of_cycle = days % 146_097;
    let year_of_cycle = (day_of_cycle - day_of_cycle / 1_460 + day_of_cycle / 36_524
        - day_of_cycle / 146_096)
        / 365;
    let day_of_year =
        day_of_cycle - (365 * year_of_cycle + year_of_cycle / 4 - year_of_cycle / 100);
    let months_since_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * months_since_march + 2) / 5 + 1;
    let shifted_year = 400 * cycle + year_of_cycle;
    if months_since_march < 10 {
        (shifted_year, months_since_march as u8 + 3, day as u8)
    } else {
        (shifted_year + 1, months_since_march as u8 - 9, day as u8)
    }
}

pub(crate) const fn weekday(day_number: i32) -> Weekday {
    // Day 1 is a Monday.
    match day_number % 7 {
        0 => Weekday::Sunday,
        1 => Weekday::Monday,
        2 => Weekday::Tuesday,
        3 => Weekday::Wednesday,
        4 => Weekday::Thursday,
        5 => Weekday::Friday,
        _ => Weekday::Saturday,
    }
}
