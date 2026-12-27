// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Converts a Persian date given on the command line to Gregorian.
//!
//! Run with `cargo run --example convert -- 1405-10-06`.

use std::error::Error;

use persian_calendar::PersianDate;

fn main() -> Result<(), Box<dyn Error>> {
    let text = std::env::args().nth(1).ok_or("usage: convert YYYY-MM-DD")?;
    let date: PersianDate = text.parse()?;

    println!(
        "{} {} {} {} is {}",
        date.weekday().name(),
        date.day(),
        date.month().name(),
        date.year(),
        date.to_gregorian()
    );
    Ok(())
}
