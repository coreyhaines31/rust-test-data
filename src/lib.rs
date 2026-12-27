//! Seeded fake test data: names, email addresses, US-style street addresses, cities, postal
//! codes, phone numbers, company names, dates, and whole person records.
//!
//! The same seed gives the same values on every run and platform. Nothing here makes a
//! network call or reads the clock or system randomness.
//!
//! ```
//! let mut a = testdata::Rng::from_seed("demo");
//! let mut b = testdata::Rng::from_seed("demo");
//! assert_eq!(a.next_u64(), b.next_u64());
//! ```

pub mod data;
mod date;
mod rng;

pub use date::{date_between, days_in_month, is_leap_year, BadDate, Date};
pub use rng::{fnv1a, Rng};
