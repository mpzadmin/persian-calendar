// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Solar Hijri (Persian) dates and their conversion to and from the Gregorian
//! calendar.
//!
//! ```
//! use persian_calendar::{GregorianDate, PersianDate};
//!
//! # fn main() -> Result<(), persian_calendar::DateError> {
//! let date = PersianDate::from_gregorian(GregorianDate::new(2025, 3, 21)?)?;
//! assert_eq!(date.to_string(), "1404-01-01");
//! assert_eq!(date.month().persian_name(), "فروردین");
//! # Ok(())
//! # }
//! ```
//!
//! # Accuracy and range
//!
//! The first day of a Solar Hijri year is the day of the March equinox if the
//! equinox falls before noon at the 52.5° E meridian, and the next day
//! otherwise. Leap years therefore follow from astronomy and not from a fixed
//! formula.
//!
//! This crate supports the years 1206 to 1498, for which Iran's calendar
//! authority has published a leap-year table. It calculates leap years with a
//! 33-year cycle, which gives the same result as a public transcription of that
//! table in every supported year.
//!
//! Dates outside the range return an error. Matching the table is not a
//! guarantee about future astronomical observations or later official changes.
//!
//! Iran adopted the calendar in its present form in 1304 (1925). Earlier
//! supported dates apply the same rules backwards.
//!
//! # `no_std`
//!
//! The crate has no dependencies, does not allocate and does not need `std`.

#![no_std]
#![forbid(unsafe_code)]

mod arithmetic;
mod date;
mod error;
mod gregorian;
mod month;
mod text;
mod weekday;

pub use arithmetic::{MAX_YEAR, MIN_YEAR};
pub use date::{PersianDate, days_in_month, is_leap_year};
pub use error::{DateError, ParseDateError};
pub use gregorian::GregorianDate;
pub use month::Month;
pub use weekday::Weekday;

/// Compiles the README example as a documentation test.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExample;
