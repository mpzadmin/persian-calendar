// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Error types.

use core::error::Error;
use core::fmt;

use crate::{GregorianDate, MAX_YEAR, MIN_YEAR, Month, PersianDate};

/// The reason a date was rejected.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum DateError {
    /// The Persian year is outside [`MIN_YEAR`] to [`MAX_YEAR`].
    PersianYearOutOfRange {
        /// The rejected year.
        year: i32,
    },
    /// The Persian month is not between 1 and 12.
    InvalidPersianMonth {
        /// The rejected month number.
        month: u8,
    },
    /// The Persian month does not have this day in this year.
    InvalidPersianDay {
        /// The year of the rejected date.
        year: i32,
        /// The month of the rejected date.
        month: Month,
        /// The rejected day.
        day: u8,
    },
    /// The Gregorian date does not exist, or its year is not between 1 and 9999.
    InvalidGregorianDate {
        /// The rejected year.
        year: i32,
        /// The rejected month number.
        month: u8,
        /// The rejected day.
        day: u8,
    },
    /// The Gregorian date exists but has no supported Persian equivalent.
    GregorianDateOutOfRange {
        /// The date that could not be converted.
        date: GregorianDate,
    },
}

impl fmt::Display for DateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PersianYearOutOfRange { year } => write!(
                f,
                "Persian year {year} is outside the supported range {MIN_YEAR} to {MAX_YEAR}"
            ),
            Self::InvalidPersianMonth { month } => {
                write!(f, "Persian month {month} is not between 1 and 12")
            }
            Self::InvalidPersianDay { year, month, day } => {
                write!(f, "{} {year} has no day {day}", month.name())
            }
            Self::InvalidGregorianDate { year, month, day } => write!(
                f,
                "year {year}, month {month}, day {day} is not a valid Gregorian date"
            ),
            Self::GregorianDateOutOfRange { date } => {
                write!(
                    f,
                    "Gregorian date {date} is outside the supported range {} to {}",
                    PersianDate::MIN.to_gregorian(),
                    PersianDate::MAX.to_gregorian()
                )
            }
        }
    }
}

impl Error for DateError {}

/// The reason a text could not be read as a [`PersianDate`](crate::PersianDate).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum ParseDateError {
    /// The text is not in the form `YYYY-MM-DD` with ASCII digits.
    InvalidFormat,
    /// The text has the right form, but the date is not valid.
    InvalidDate(DateError),
}

impl fmt::Display for ParseDateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFormat => f.write_str("expected a date in the form YYYY-MM-DD"),
            Self::InvalidDate(error) => write!(f, "the date is not valid: {error}"),
        }
    }
}

impl Error for ParseDateError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidFormat => None,
            Self::InvalidDate(error) => Some(error),
        }
    }
}
