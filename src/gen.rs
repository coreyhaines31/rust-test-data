//! Value generators. Each one takes the generator as `&mut Rng` and draws from it, so one
//! `Rng` yields a reproducible stream of values: the same seed and the same calls give the
//! same results. Locale: US English names and US-style addresses only in v1.

use std::fmt;

use crate::{data, date_between, Date, Rng};

/// A street address in US format.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Address {
    /// House number and street, such as `"482 Maple Ave"`.
    pub street: String,
    pub city: String,
    /// USPS two-letter state code.
    pub state: String,
    /// Five-digit ZIP-style code.
    pub postal_code: String,
}

/// The address on one line: `"482 Maple Ave, Cedarbrook, OR 97123"`.
impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}, {}, {} {}",
            self.street, self.city, self.state, self.postal_code
        )
    }
}

/// A generated person with contact details and a date of birth.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Person {
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub phone: String,
    pub address: Address,
    pub birth_date: Date,
}

/// The range a person's date of birth is drawn from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PersonOptions {
    pub birth_from: Date,
    pub birth_to: Date,
}

/// Birth dates from 1950-01-01 through 2005-12-31.
impl Default for PersonOptions {
    fn default() -> PersonOptions {
        PersonOptions {
            birth_from: Date {
                year: 1950,
                month: 1,
                day: 1,
            },
            birth_to: Date {
                year: 2005,
                month: 12,
                day: 31,
            },
        }
    }
}

fn pick(r: &mut Rng, xs: &[&str]) -> String {
    (*r.pick(xs)).to_string()
}

/// A given name.
pub fn first_name(r: &mut Rng) -> String {
    pick(r, &data::FIRST_NAMES)
}

/// A family name.
pub fn last_name(r: &mut Rng) -> String {
    pick(r, &data::LAST_NAMES)
}

/// A given name and a family name, separated by a space.
pub fn full_name(r: &mut Rng) -> String {
    let first = first_name(r);
    let last = last_name(r);
    format!("{first} {last}")
}

/// An email address at example.com, example.org or example.net, for a random name.
pub fn email(r: &mut Rng) -> String {
    let first = first_name(r);
    let last = last_name(r);
    email_for(r, &first, &last)
}

/// An email address for the given name, at a reserved example domain. The local part is the
/// lowercased name with anything but ASCII letters and digits dropped (`"user"` when nothing
/// is left), in one of a few shapes (`ana.lee`, `ana_lee42`, `alee`, `ana.lee417`).
pub fn email_for(r: &mut Rng, first: &str, last: &str) -> String {
    let f = local_part(first);
    let l = local_part(last);
    let domain = pick(r, &data::EMAIL_DOMAINS);
    let user = match r.below(4) {
        0 => format!("{f}.{l}"),
        1 => format!("{f}_{l}{}", r.between(1, 99)),
        // local_part is non-empty ASCII, so its first byte is a whole character.
        2 => format!("{}{l}", &f[..1]),
        _ => format!("{f}.{l}{}", r.between(1, 999)),
    };
    format!("{user}@{domain}")
}

/// A phone number in the 555-0100 to 555-0199 range, which the North American Numbering
/// Plan reserves for fiction, so it never rings a real line. Format: `(AAA) 555-01NN`.
pub fn phone(r: &mut Rng) -> String {
    // Area codes: first digit 2-9, and never N11 (service codes such as 911).
    let mut area = r.between(200, 999);
    if area % 100 == 11 {
        area += 1;
    }
    let line = r.below(100);
    format!("({area}) 555-01{line:02}")
}

/// A house number and street, such as `"482 Maple Ave"`.
pub fn street(r: &mut Rng) -> String {
    let number = r.between(1, 9999);
    let name = pick(r, &data::STREET_NAMES);
    let suffix = pick(r, &data::STREET_SUFFIXES);
    format!("{number} {name} {suffix}")
}

/// A made-up city name, such as `"Cedarbrook"`.
pub fn city(r: &mut Rng) -> String {
    let a = pick(r, &data::CITY_PREFIXES);
    let b = pick(r, &data::CITY_SUFFIXES);
    format!("{a}{b}")
}

/// A USPS two-letter state code.
pub fn state(r: &mut Rng) -> String {
    pick(r, &data::STATES)
}

/// A five-digit ZIP-style postal code from 01001 to 99950.
pub fn postal_code(r: &mut Rng) -> String {
    format!("{:05}", r.between(1001, 99950))
}

/// A full US-style address.
pub fn address(r: &mut Rng) -> Address {
    let street = street(r);
    let city = city(r);
    let state = state(r);
    let postal_code = postal_code(r);
    Address {
        street,
        city,
        state,
        postal_code,
    }
}

/// A made-up company name, such as `"Cobalt Robotics LLC"` or `"Chen, Patel & Ross"`.
pub fn company(r: &mut Rng) -> String {
    match r.below(3) {
        0 => {
            let word = pick(r, &data::COMPANY_WORDS);
            let industry = pick(r, &data::COMPANY_INDUSTRIES);
            let suffix = pick(r, &data::COMPANY_SUFFIXES);
            format!("{word} {industry} {suffix}")
        }
        1 => {
            let word = pick(r, &data::COMPANY_WORDS);
            let industry = pick(r, &data::COMPANY_INDUSTRIES);
            format!("{word} {industry}")
        }
        _ => {
            let a = last_name(r);
            let b = last_name(r);
            let c = last_name(r);
            format!("{a}, {b} & {c}")
        }
    }
}

/// A date from `from` through `to`, inclusive.
///
/// # Panics
///
/// Panics when `from` is after `to`.
pub fn date(r: &mut Rng, from: Date, to: Date) -> Date {
    date_between(r, from, to)
}

/// A person whose email matches their name.
pub fn person(r: &mut Rng, options: PersonOptions) -> Person {
    let first_name = first_name(r);
    let last_name = last_name(r);
    let email = email_for(r, &first_name, &last_name);
    let phone = phone(r);
    let address = address(r);
    let birth_date = date_between(r, options.birth_from, options.birth_to);
    Person {
        first_name,
        last_name,
        email,
        phone,
        address,
        birth_date,
    }
}

/// `count` people drawn in order from one generator seeded with `seed` (see
/// [`Rng::from_seed`]), so the first person equals `person(&mut Rng::from_seed(seed), options)`.
pub fn people(seed: &str, count: usize, options: PersonOptions) -> Vec<Person> {
    let mut r = Rng::from_seed(seed);
    (0..count).map(|_| person(&mut r, options)).collect()
}

/// `s` lowercased, keeping only ASCII letters and digits, or `"user"` when nothing is left.
fn local_part(s: &str) -> String {
    let kept: String = s
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect();
    if kept.is_empty() {
        "user".to_string()
    } else {
        kept
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(seed: &str) -> String {
        let mut r = Rng::from_seed(seed);
        let mut out = String::new();
        for _ in 0..20 {
            let name = full_name(&mut r);
            let mail = email(&mut r);
            let home = address(&mut r);
            let tel = phone(&mut r);
            let firm = company(&mut r);
            out += &format!("{name}|{mail}|{home}|{tel}|{firm}\n");
        }
        out
    }

    #[test]
    fn the_same_seed_gives_the_same_values_and_different_seeds_differ() {
        assert_eq!(sample("42"), sample("42"));
        assert_eq!(sample("demo"), sample("demo"));
        assert_ne!(sample("42"), sample("43"));
        assert_ne!(sample("42"), sample("demo"));
        let a = people("7", 5, PersonOptions::default());
        assert_eq!(a, people("7", 5, PersonOptions::default()));
        assert_ne!(a, people("8", 5, PersonOptions::default()));
    }

    #[test]
    fn people_are_drawn_in_sequence_so_the_first_matches_a_single_person() {
        let many = people("42", 3, PersonOptions::default());
        assert_eq!(many.len(), 3);
        let one = person(&mut Rng::from_seed("42"), PersonOptions::default());
        assert_eq!(many[0], one);
        assert_ne!(many[0], many[1]);
        assert!(people("42", 0, PersonOptions::default()).is_empty());
    }

    #[test]
    fn known_seeds_give_the_values_blood_prints() {
        // Captured from the Blood CLI built from blood-test-data 54b55b4.
        let p = person(&mut Rng::from_seed("42"), PersonOptions::default());
        assert_eq!(p.first_name, "Anna");
        assert_eq!(p.last_name, "Collins");
        assert_eq!(p.email, "anna.collins@example.com");
        assert_eq!(p.phone, "(250) 555-0162");
        assert_eq!(p.address.to_string(), "9083 Union Ave, Rockwood, NV 43699");
        assert_eq!(p.birth_date.to_string(), "1962-01-11");
        assert_eq!(
            email(&mut Rng::from_seed("demo")),
            "malik.williams@example.com"
        );
        let mut r = Rng::from_seed("2");
        let firms: Vec<String> = (0..4).map(|_| company(&mut r)).collect();
        assert_eq!(
            firms,
            [
                "Fern Ventures",
                "Pine Software Co.",
                "Perez, Flores & Miller",
                "Ridge Tools"
            ]
        );
    }

    #[test]
    fn emails_use_only_reserved_example_domains_and_match_the_person() {
        let mut r = Rng::from_u64(11);
        for _ in 0..500 {
            let e = email(&mut r);
            assert!(
                e.ends_with("@example.com")
                    || e.ends_with("@example.org")
                    || e.ends_with("@example.net"),
                "{e}"
            );
            assert!(!e.contains(' ') && !e.contains('\''));
            assert!(!e.starts_with('@') && !e.starts_with('.'));
        }
        let o = email_for(&mut r, "Liam", "O'Connor");
        assert!(o.contains("oconnor"), "{o}");
        assert!(email_for(&mut r, "Zoë", "Ñ'").contains("user"));
        for p in people("emails", 50, PersonOptions::default()) {
            let local = p.last_name.to_ascii_lowercase().replace('\'', "");
            assert!(p.email.contains(&local), "{p:?}");
        }
    }

    #[test]
    fn phone_numbers_stay_in_the_fictional_555_01nn_range() {
        let mut r = Rng::from_u64(5);
        for _ in 0..500 {
            let p = phone(&mut r);
            let b = p.as_bytes();
            assert_eq!(p.len(), 14);
            assert!(b[0] == b'(' && b[4] == b')');
            assert_eq!(&p[5..12], " 555-01");
            assert!(b[1] >= b'2');
            assert_ne!(&p[2..4], "11");
        }
    }

    #[test]
    fn postal_codes_states_and_streets_have_the_expected_shape() {
        let mut r = Rng::from_u64(9);
        for _ in 0..300 {
            let a = address(&mut r);
            assert_eq!(a.postal_code.len(), 5);
            assert_eq!(a.state.len(), 2);
            assert!(a.postal_code.parse::<u64>().unwrap() >= 1001);
            assert!(a.street.contains(' '));
            assert!(!a.city.is_empty());
        }
    }

    #[test]
    fn birth_dates_respect_the_requested_range() {
        let options = PersonOptions {
            birth_from: Date::parse("1990-06-01").unwrap(),
            birth_to: Date::parse("1990-06-03").unwrap(),
        };
        for p in people("dob", 200, options) {
            let s = p.birth_date.to_string();
            assert!(["1990-06-01", "1990-06-02", "1990-06-03"].contains(&s.as_str()));
        }
        let leap = Date::parse("2024-02-29").unwrap();
        assert_eq!(date(&mut Rng::from_u64(1), leap, leap), leap);
    }

    #[test]
    fn some_company_names_contain_commas() {
        let mut r = Rng::from_u64(2);
        let mut saw_comma = false;
        for _ in 0..100 {
            let c = company(&mut r);
            assert!(!c.is_empty());
            saw_comma |= c.contains(',');
        }
        assert!(saw_comma);
    }
}
