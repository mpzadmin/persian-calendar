// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Gregorian dates, used as input and output of conversions.

use crate::{DateError, arithmetic};

/// A valid date in the proleptic Gregorian calendar, years 1 to 9999.
///
/// This type only carries dates in and out of
/// [`PersianDate`](crate::PersianDate). It is not a general Gregorian calendar.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct GregorianDate {
    year: i32,
    month: u8,
    day: u8,
}

impl GregorianDate {
    /// Creates a date from its year, month and day.
    ///
    /// # Errors
    ///
    /// Returns [`DateError::InvalidGregorianDate`] if the date does not exist
    /// or the year is not between 1 and 9999.
    pub const fn new(year: i32, month: u8, day: u8) -> Result<Self, DateError> {
        if year < 1 || year > 9999 || day < 1 || day > days_in_month(year, month) {
            return Err(DateError::InvalidGregorianDate { year, month, day });
        }
        Ok(Self { year, month, day })
    }

    pub(crate) const fn from_day_number(day_number: i32) -> Self {
        let (year, month, day) = arithmetic::gregorian_from_day_number(day_number);
        Self { year, month, day }
    }

    pub(crate) const fn day_number(self) -> i32 {
        arithmetic::day_number_from_gregorian(self.year, self.month, self.day)
    }

    /// The year.
    pub const fn year(self) -> i32 {
        self.year
    }

    /// The month number, from 1 to 12.
    pub const fn month(self) -> u8 {
        self.month
    }

    /// The day of the month, from 1.
    pub const fn day(self) -> u8 {
        self.day
    }
}

/// Returns 0 for a month that does not exist, so that no day is valid in it.
const fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        _ => 0,
    }
}
