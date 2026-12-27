# persian-calendar

[![crates.io](https://img.shields.io/crates/v/persian-calendar.svg)](https://crates.io/crates/persian-calendar)
[![docs.rs](https://img.shields.io/docsrs/persian-calendar)](https://docs.rs/persian-calendar)
[![CI](https://github.com/mpzadmin/persian-calendar/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/mpzadmin/persian-calendar/actions/workflows/ci.yml)
[![Rust 1.85+](https://img.shields.io/badge/rust-1.85%2B-blue.svg)](#minimum-rust-version)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

Solar Hijri (Persian) dates for Rust: validation, conversion to and from the Gregorian calendar, weekdays, day arithmetic, parsing and formatting.

- Tested for every year from 1206 to 1498 against a transcription of the leap-year table published by Iran's calendar authority
- Invalid dates cannot be created, and invalid input returns an error instead of panicking
- No dependencies, no allocation, no unsafe code, works without `std`

## Usage

```sh
cargo add persian-calendar
```

```rust
use persian_calendar::{GregorianDate, Month, PersianDate, Weekday};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let new_year = PersianDate::from_gregorian(GregorianDate::new(2025, 3, 21)?)?;
    assert_eq!(new_year.to_string(), "1404-01-01");
    assert_eq!(new_year.weekday(), Weekday::Friday);

    let date: PersianDate = "1405-10-06".parse()?;
    assert_eq!(date.month(), Month::Dey);
    assert_eq!(date.month().persian_name(), "دی");
    assert_eq!(date.to_gregorian().to_string(), "2026-12-27");
    assert_eq!(new_year.days_until(date), 646);

    // 1404 is not a leap year, so Esfand has 29 days.
    assert!(PersianDate::new(1404, 12, 30).is_err());
    Ok(())
}
```

## Supported range

1206-01-01 to 1498-12-30, which is 1827-03-22 to 2120-03-20. Dates outside it return an error.

The first day of a Solar Hijri year is the day of the March equinox if the equinox falls before noon at the 52.5° E meridian, and the next day otherwise. Leap years therefore follow from astronomy and not from a fixed formula.

The published table ends in 1498, and this library does not predict later years. Within the range it uses a 33-year cycle, which gives the same result as the table. That is not a guarantee about future astronomical observations or official changes.

Iran adopted the calendar in its present form in 1304 (1925). Earlier supported dates apply the same rules backwards.

## Not included

Time of day, time zones, the current date, month and year arithmetic, custom formats and Persian digits.

## Testing

`cargo test` covers all 293 years of the table and all 107,016 supported days in both directions. The table in `tests/data/kabise.txt` is a CC0 transcription from [roozbehp/persiancalendar](https://github.com/roozbehp/persiancalendar). It has not been compared with the authority's original PDF.

A separate program compares every day with [ICU4X](https://github.com/unicode-org/icu4x). It is not part of the published package, so run it from a checkout of the GitHub repository:

```sh
cargo run --manifest-path cross-check/Cargo.toml
```

ICU4X uses a related leap-year rule, so this is a consistency check and not independent astronomical proof.

## Minimum Rust version

1.85

## License

Licensed under either the [MIT license](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE), at your option.

Copyright (c) 2026 Masoud PourZahmatkesh
