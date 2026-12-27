// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Text form of dates: `YYYY-MM-DD` with ASCII digits.

use core::fmt::{self, Alignment, Write};
use core::str::{self, FromStr};

use crate::{GregorianDate, ParseDateError, PersianDate};

const TEXT_LENGTH: usize = 10;

/// Writes the whole date with the requested width, fill and alignment.
///
/// `Formatter::pad` is not used because it would also apply a precision, and
/// `{:.4}` would then shorten the date to its year.
fn write_date(f: &mut fmt::Formatter<'_>, year: i32, month: u8, day: u8) -> fmt::Result {
    let digit = |value: i32| b'0' + (value % 10) as u8;
    let (month, day) = (i32::from(month), i32::from(day));
    let text: [u8; TEXT_LENGTH] = [
        digit(year / 1000),
        digit(year / 100),
        digit(year / 10),
        digit(year),
        b'-',
        digit(month / 10),
        digit(month),
        b'-',
        digit(day / 10),
        digit(day),
    ];
    let text = str::from_utf8(&text).map_err(|_| fmt::Error)?;

    let padding = f.width().unwrap_or(0).saturating_sub(TEXT_LENGTH);
    let before = match f.align() {
        Some(Alignment::Right) => padding,
        Some(Alignment::Center) => padding / 2,
        Some(Alignment::Left) | None => 0,
    };
    let fill = f.fill();
    for _ in 0..before {
        f.write_char(fill)?;
    }
    f.write_str(text)?;
    for _ in before..padding {
        f.write_char(fill)?;
    }
    Ok(())
}

impl fmt::Display for PersianDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_date(f, self.year(), self.month().number(), self.day())
    }
}

impl fmt::Display for GregorianDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_date(f, self.year(), self.month(), self.day())
    }
}

/// Reads exactly the form that `Display` writes.
///
/// ```
/// use persian_calendar::PersianDate;
///
/// let date: PersianDate = "1405-10-06".parse()?;
/// assert_eq!(date.to_string(), "1405-10-06");
/// assert!("1405/10/06".parse::<PersianDate>().is_err());
/// # Ok::<(), persian_calendar::ParseDateError>(())
/// ```
impl FromStr for PersianDate {
    type Err = ParseDateError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let bytes = text.as_bytes();
        if bytes.len() != TEXT_LENGTH || bytes[4] != b'-' || bytes[7] != b'-' {
            return Err(ParseDateError::InvalidFormat);
        }
        let year = parse_digits(&bytes[..4])?;
        let month = parse_digits(&bytes[5..7])?;
        let day = parse_digits(&bytes[8..])?;
        // Two digits always fit in a `u8`.
        Self::new(year, month as u8, day as u8).map_err(ParseDateError::InvalidDate)
    }
}

fn parse_digits(digits: &[u8]) -> Result<i32, ParseDateError> {
    digits.iter().try_fold(0, |value, &byte| {
        if byte.is_ascii_digit() {
            Ok(value * 10 + i32::from(byte - b'0'))
        } else {
            Err(ParseDateError::InvalidFormat)
        }
    })
}
