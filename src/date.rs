// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The validated Solar Hijri date type.

use crate::{DateError, GregorianDate, MAX_YEAR, MIN_YEAR, Month, Weekday, arithmetic};

/// A valid Solar Hijri date between 1206-01-01 and 1498-12-30.
///
/// Values cannot be changed after creation, and an invalid date cannot be
/// created. Dates are ordered from earlier to later.
///
/// ```
/// use persian_calendar::{GregorianDate, Month, PersianDate, Weekday};
///
/// # fn main() -> Result<(), persian_calendar::DateError> {
/// let date = PersianDate::new(1403, 12, 30)?;
/// assert_eq!(date.month(), Month::Esfand);
/// assert_eq!(date.weekday(), Weekday::Thursday);
/// assert_eq!(date.to_gregorian(), GregorianDate::new(2025, 3, 20)?);
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct PersianDate {
    year: i32,
    month: Month,
    day: u8,
}

impl PersianDate {
    /// The earliest supported date, 1206-01-01 (1827-03-22 Gregorian).
    pub const MIN: Self = Self {
        year: MIN_YEAR,
        month: Month::Farvardin,
        day: 1,
    };

    /// The latest supported date, 1498-12-30 (2120-03-20 Gregorian).
    pub const MAX: Self = Self {
        year: MAX_YEAR,
        month: Month::Esfand,
        day: 30,
    };

    /// Creates a date from its year, month number and day.
    ///
    /// # Errors
    ///
    /// Returns the first problem found, checking the year, then the month,
    /// then the day.
    pub const fn new(year: i32, month: u8, day: u8) -> Result<Self, DateError> {
        if !is_supported_year(year) {
            return Err(DateError::PersianYearOutOfRange { year });
        }
        match Month::from_number(month) {
            Some(month) => Self::from_month(year, month, day),
            None => Err(DateError::InvalidPersianMonth { month }),
        }
    }

    /// Creates a date from its year, [`Month`] and day.
    ///
    /// ```
    /// use persian_calendar::{Month, PersianDate};
    ///
    /// let date = PersianDate::from_month(1357, Month::Bahman, 22);
    /// assert_eq!(date, PersianDate::new(1357, 11, 22));
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error if the year is not supported or the month does not
    /// have this day.
    pub const fn from_month(year: i32, month: Month, day: u8) -> Result<Self, DateError> {
        match days_in_month(year, month) {
            Ok(last_day) if day >= 1 && day <= last_day => Ok(Self { year, month, day }),
            Ok(_) => Err(DateError::InvalidPersianDay { year, month, day }),
            Err(error) => Err(error),
        }
    }

    /// Converts a Gregorian date.
    ///
    /// # Errors
    ///
    /// Returns [`DateError::GregorianDateOutOfRange`] if the date is before
    /// 1827-03-22 or after 2120-03-20.
    pub const fn from_gregorian(date: GregorianDate) -> Result<Self, DateError> {
        match Self::from_day_number(date.day_number()) {
            Some(persian) => Ok(persian),
            None => Err(DateError::GregorianDateOutOfRange { date }),
        }
    }

    /// Converts to the Gregorian calendar.
    pub const fn to_gregorian(self) -> GregorianDate {
        GregorianDate::from_day_number(self.day_number())
    }

    /// The year.
    pub const fn year(self) -> i32 {
        self.year
    }

    /// The month.
    pub const fn month(self) -> Month {
        self.month
    }

    /// The day of the month, from 1.
    pub const fn day(self) -> u8 {
        self.day
    }

    /// The day of the year, from 1 to 365, or 366 in a leap year.
    pub const fn day_of_year(self) -> u16 {
        arithmetic::days_before_month(self.month.number()) as u16 + self.day as u16
    }

    /// The day of the week.
    pub const fn weekday(self) -> Weekday {
        arithmetic::weekday(self.day_number())
    }

    /// Whether this date is in a leap year.
    pub const fn is_leap_year(self) -> bool {
        arithmetic::is_leap(self.year)
    }

    /// Adds a number of days, or subtracts them if `days` is negative.
    ///
    /// Returns `None` if the result is outside the supported range.
    ///
    /// ```
    /// use persian_calendar::PersianDate;
    ///
    /// # fn main() -> Result<(), persian_calendar::DateError> {
    /// let last_day = PersianDate::new(1404, 12, 29)?;
    /// assert_eq!(last_day.checked_add_days(1), Some(PersianDate::new(1405, 1, 1)?));
    /// assert_eq!(PersianDate::MAX.checked_add_days(1), None);
    /// # Ok(())
    /// # }
    /// ```
    pub const fn checked_add_days(self, days: i32) -> Option<Self> {
        match self.day_number().checked_add(days) {
            Some(day_number) => Self::from_day_number(day_number),
            None => None,
        }
    }

    /// The number of days from this date to `other`.
    ///
    /// The result is positive if `other` is later and negative if it is
    /// earlier.
    ///
    /// ```
    /// use persian_calendar::PersianDate;
    ///
    /// # fn main() -> Result<(), persian_calendar::DateError> {
    /// let start = PersianDate::new(1405, 1, 1)?;
    /// let end = PersianDate::new(1405, 2, 1)?;
    /// assert_eq!(start.days_until(end), 31);
    /// assert_eq!(end.days_until(start), -31);
    /// # Ok(())
    /// # }
    /// ```
    pub const fn days_until(self, other: Self) -> i32 {
        other.day_number() - self.day_number()
    }

    const fn day_number(self) -> i32 {
        arithmetic::day_number_from_persian(self.year, self.month.number(), self.day)
    }

    const fn from_day_number(day_number: i32) -> Option<Self> {
        if day_number < Self::MIN.day_number() || day_number > Self::MAX.day_number() {
            return None;
        }
        let (year, month, day) = arithmetic::persian_from_day_number(day_number);
        match Month::from_number(month) {
            Some(month) => Some(Self { year, month, day }),
            None => None,
        }
    }
}

impl From<PersianDate> for GregorianDate {
    fn from(date: PersianDate) -> Self {
        date.to_gregorian()
    }
}

impl TryFrom<GregorianDate> for PersianDate {
    type Error = DateError;

    fn try_from(date: GregorianDate) -> Result<Self, Self::Error> {
        Self::from_gregorian(date)
    }
}

const fn is_supported_year(year: i32) -> bool {
    year >= MIN_YEAR && year <= MAX_YEAR
}

/// Whether a Solar Hijri year has 366 days.
///
/// # Errors
///
/// Returns [`DateError::PersianYearOutOfRange`] if the year is not supported.
pub const fn is_leap_year(year: i32) -> Result<bool, DateError> {
    if !is_supported_year(year) {
        return Err(DateError::PersianYearOutOfRange { year });
    }
    Ok(arithmetic::is_leap(year))
}

/// The number of days in a month of a given year.
///
/// # Errors
///
/// Returns [`DateError::PersianYearOutOfRange`] if the year is not supported.
pub const fn days_in_month(year: i32, month: Month) -> Result<u8, DateError> {
    match is_leap_year(year) {
        Ok(is_leap) => Ok(match month.number() {
            1..=6 => 31,
            12 if !is_leap => 29,
            _ => 30,
        }),
        Err(error) => Err(error),
    }
}
