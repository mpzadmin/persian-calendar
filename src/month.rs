// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The twelve months of the Solar Hijri year.

use crate::DateError;

/// A month of the Solar Hijri year.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u8)]
pub enum Month {
    /// Month 1, 31 days.
    Farvardin = 1,
    /// Month 2, 31 days.
    Ordibehesht = 2,
    /// Month 3, 31 days.
    Khordad = 3,
    /// Month 4, 31 days.
    Tir = 4,
    /// Month 5, 31 days.
    Mordad = 5,
    /// Month 6, 31 days.
    Shahrivar = 6,
    /// Month 7, 30 days.
    Mehr = 7,
    /// Month 8, 30 days.
    Aban = 8,
    /// Month 9, 30 days.
    Azar = 9,
    /// Month 10, 30 days.
    Dey = 10,
    /// Month 11, 30 days.
    Bahman = 11,
    /// Month 12, 29 days, or 30 in a leap year.
    Esfand = 12,
}

impl Month {
    pub(crate) const fn from_number(number: u8) -> Option<Self> {
        Some(match number {
            1 => Self::Farvardin,
            2 => Self::Ordibehesht,
            3 => Self::Khordad,
            4 => Self::Tir,
            5 => Self::Mordad,
            6 => Self::Shahrivar,
            7 => Self::Mehr,
            8 => Self::Aban,
            9 => Self::Azar,
            10 => Self::Dey,
            11 => Self::Bahman,
            12 => Self::Esfand,
            _ => return None,
        })
    }

    /// The month number, from 1 for Farvardin to 12 for Esfand.
    pub const fn number(self) -> u8 {
        self as u8
    }

    /// The month name in Latin letters.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Farvardin => "Farvardin",
            Self::Ordibehesht => "Ordibehesht",
            Self::Khordad => "Khordad",
            Self::Tir => "Tir",
            Self::Mordad => "Mordad",
            Self::Shahrivar => "Shahrivar",
            Self::Mehr => "Mehr",
            Self::Aban => "Aban",
            Self::Azar => "Azar",
            Self::Dey => "Dey",
            Self::Bahman => "Bahman",
            Self::Esfand => "Esfand",
        }
    }

    /// The month name in Persian.
    pub const fn persian_name(self) -> &'static str {
        match self {
            Self::Farvardin => "فروردین",
            Self::Ordibehesht => "اردیبهشت",
            Self::Khordad => "خرداد",
            Self::Tir => "تیر",
            Self::Mordad => "مرداد",
            Self::Shahrivar => "شهریور",
            Self::Mehr => "مهر",
            Self::Aban => "آبان",
            Self::Azar => "آذر",
            Self::Dey => "دی",
            Self::Bahman => "بهمن",
            Self::Esfand => "اسفند",
        }
    }
}

impl TryFrom<u8> for Month {
    type Error = DateError;

    fn try_from(number: u8) -> Result<Self, Self::Error> {
        Self::from_number(number).ok_or(DateError::InvalidPersianMonth { month: number })
    }
}
