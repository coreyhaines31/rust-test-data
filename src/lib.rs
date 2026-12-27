//! Seeded fake test data: names, email addresses, US-style street addresses, cities, postal
//! codes, phone numbers, company names, dates, and whole person records.
//!
//! The same seed gives the same values on every run and platform. Nothing here makes a
//! network call or reads the clock or system randomness.
//!
//! ```
//! let mut r = testdata::Rng::from_seed("demo");
//! assert_eq!(testdata::email(&mut r), "malik.williams@example.com");
//! ```

pub mod data;
mod date;
mod format;
mod gen;
mod rng;

pub use date::{date_between, days_in_month, is_leap_year, BadDate, Date};
pub use format::{csv_field, json_string, render, BadFormat, Field, Format, Record};
pub use gen::{
    address, city, company, date, email, email_for, first_name, full_name, last_name, people,
    person, phone, postal_code, state, street, Address, Person, PersonOptions,
};
pub use rng::{fnv1a, Rng};

/// Compiles and runs the Rust examples in README.md as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
