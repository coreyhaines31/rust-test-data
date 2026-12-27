//! `testdata`: the command-line front end for the testdata library. `run` does all the work
//! and returns what to print and the exit status, so tests call it directly.

use std::io::Write;
use std::process::ExitCode;

use testdata::{Date, Format, PersonOptions, Record, Rng};

const VERSION: &str = env!("CARGO_PKG_VERSION");

const USAGE: &str = r#"testdata: seeded fake test data (names, emails, addresses, phones, companies, dates)

Usage: testdata <kind> [options]

Kinds:
  person        one person record (name, email, phone, address, birth date)
  people        several person records (default --count 10)
  first-name    a given name
  last-name     a family name
  name          a given name and a family name
  email         an email address at example.com, example.org or example.net
  phone         a phone number in the fictional 555-0100 to 555-0199 range
  street        a house number and street
  city          a made-up city name
  state         a US state code
  postal-code   a five-digit ZIP-style code
  address       a full US-style address
  company       a made-up company name
  date          a date between --from and --to

Options:
  --seed <S>      integer or text seed (default 0); the same seed gives the same output
  --count <N>     how many values or records, 0 to 100000
  --format <F>    text (default), json, or csv
  --json          same as --format json
  --from <DATE>   earliest date, YYYY-MM-DD (date: 2000-01-01, birth dates: 1950-01-01)
  --to <DATE>     latest date, YYYY-MM-DD (date: 2026-12-31, birth dates: 2005-12-31)
  -h, --help      show this help
  --version       show the version

Exit status: 0 on success, 2 on bad input."#;

const MAX_COUNT: u64 = 100_000;

const KINDS: [&str; 14] = [
    "person",
    "people",
    "first-name",
    "last-name",
    "name",
    "email",
    "phone",
    "street",
    "city",
    "state",
    "postal-code",
    "address",
    "company",
    "date",
];

/// What a run prints and its exit status.
#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    stdout: String,
    stderr: String,
    code: u8,
}

/// Bad command-line input, with the message to print.
#[derive(Debug)]
struct Usage(String);

/// The parsed command line.
#[derive(Debug)]
struct Request {
    kind: String,
    seed: String,
    count: Option<u64>,
    format: Format,
    from: Option<Date>,
    to: Option<Date>,
}

/// Runs the CLI on `args` (without the program name).
fn run(args: &[String]) -> Outcome {
    if args.is_empty() {
        return Outcome {
            stdout: String::new(),
            stderr: format!("testdata: missing kind\n\n{USAGE}"),
            code: 2,
        };
    }
    for a in args {
        if a == "-h" || a == "--help" || a == "help" {
            return Outcome {
                stdout: USAGE.to_string(),
                stderr: String::new(),
                code: 0,
            };
        }
        if a == "--version" {
            return Outcome {
                stdout: format!("testdata {VERSION}\n"),
                stderr: String::new(),
                code: 0,
            };
        }
    }
    match parse(args).and_then(generate) {
        Ok(stdout) => Outcome {
            stdout,
            stderr: String::new(),
            code: 0,
        },
        Err(Usage(message)) => Outcome {
            stdout: String::new(),
            stderr: format!("testdata: {message}\nRun 'testdata --help' for usage.\n"),
            code: 2,
        },
    }
}

fn generate(req: Request) -> Result<String, Usage> {
    let is_people = req.kind == "people";
    let is_person = is_people || req.kind == "person";
    let count = req.count.unwrap_or(if is_people { 10 } else { 1 });
    let as_list = is_people || req.count.is_some();
    let mut r = Rng::from_seed(&req.seed);

    if is_person {
        let defaults = PersonOptions::default();
        let options = PersonOptions {
            birth_from: req.from.unwrap_or(defaults.birth_from),
            birth_to: req.to.unwrap_or(defaults.birth_to),
        };
        check_range(options.birth_from, options.birth_to)?;
        let records: Vec<Record> = (0..count)
            .map(|_| testdata::person(&mut r, options).to_record())
            .collect();
        return Ok(testdata::render(&records, req.format, as_list));
    }

    let from = req.from.unwrap_or(Date {
        year: 2000,
        month: 1,
        day: 1,
    });
    let to = req.to.unwrap_or(Date {
        year: 2026,
        month: 12,
        day: 31,
    });
    if req.kind == "date" {
        check_range(from, to)?;
    } else if req.from.is_some() || req.to.is_some() {
        return Err(Usage(
            "--from and --to apply only to date, person and people".to_string(),
        ));
    }
    let field = req.kind.replace('-', "_");
    let records: Vec<Record> = (0..count)
        .map(|_| {
            let value = match req.kind.as_str() {
                "first-name" => testdata::first_name(&mut r),
                "last-name" => testdata::last_name(&mut r),
                "name" => testdata::full_name(&mut r),
                "email" => testdata::email(&mut r),
                "phone" => testdata::phone(&mut r),
                "street" => testdata::street(&mut r),
                "city" => testdata::city(&mut r),
                "state" => testdata::state(&mut r),
                "postal-code" => testdata::postal_code(&mut r),
                "address" => testdata::address(&mut r).to_string(),
                "company" => testdata::company(&mut r),
                _ => testdata::date(&mut r, from, to).to_string(),
            };
            Record::single(&field, &value)
        })
        .collect();
    Ok(testdata::render(&records, req.format, as_list))
}

fn check_range(from: Date, to: Date) -> Result<(), Usage> {
    if from > to {
        return Err(Usage(format!("--from {from} is after --to {to}")));
    }
    Ok(())
}

fn parse(args: &[String]) -> Result<Request, Usage> {
    let mut req = Request {
        kind: String::new(),
        seed: "0".to_string(),
        count: None,
        format: Format::Text,
        from: None,
        to: None,
    };
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        if !arg.starts_with('-') {
            if !req.kind.is_empty() {
                return Err(Usage(format!("unexpected argument '{arg}'")));
            }
            if !KINDS.contains(&arg.as_str()) {
                return Err(Usage(format!("unknown kind '{arg}'")));
            }
            req.kind = arg.clone();
            continue;
        }
        // `--name=value` carries its value inline; `--name` and `-x` do not.
        let (name, inline) = match arg.split_once('=') {
            Some((name, value)) if arg.starts_with("--") => (name, Some(value)),
            _ => (arg.as_str(), None),
        };
        if name == "--json" {
            if inline.is_some() {
                return Err(Usage("--json takes no value".to_string()));
            }
            req.format = Format::Json;
            continue;
        }
        if !["--seed", "--count", "--format", "--from", "--to"].contains(&name) {
            return Err(Usage(format!("unknown option '{name}'")));
        }
        let value = match inline {
            Some(v) => v,
            None => rest
                .next()
                .ok_or_else(|| Usage(format!("{name} needs a value")))?,
        };
        match name {
            "--seed" => {
                if value.is_empty() {
                    return Err(Usage("--seed must not be empty".to_string()));
                }
                req.seed = value.to_string();
            }
            "--count" => {
                let n: u64 = value
                    .parse()
                    .map_err(|_| Usage(format!("--count must be a whole number, got '{value}'")))?;
                if n > MAX_COUNT {
                    return Err(Usage(format!("--count must be at most {MAX_COUNT}")));
                }
                req.count = Some(n);
            }
            "--format" => {
                req.format = Format::parse(value).map_err(|_| {
                    Usage(format!("--format must be text, json or csv, got '{value}'"))
                })?;
            }
            _ => {
                let d = Date::parse(value)
                    .map_err(|e| Usage(format!("{name} '{}': {}", e.text, e.reason)))?;
                if name == "--from" {
                    req.from = Some(d);
                } else {
                    req.to = Some(d);
                }
            }
        }
    }
    if req.kind.is_empty() {
        return Err(Usage("missing kind".to_string()));
    }
    Ok(req)
}

/// Runs on the process arguments and exits with the run's status: 0 on success, 2 on bad
/// input, 1 when stdout cannot be written.
fn main() -> ExitCode {
    // Arguments that are not valid UTF-8 are read with U+FFFD in place of bad bytes.
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let outcome = run(&args);
    if !outcome.stdout.is_empty() {
        let mut out = std::io::stdout().lock();
        if out
            .write_all(outcome.stdout.as_bytes())
            .and_then(|()| out.flush())
            .is_err()
        {
            return ExitCode::from(1);
        }
    }
    if !outcome.stderr.is_empty() {
        let _ = writeln!(std::io::stderr(), "{}", outcome.stderr.trim());
    }
    ExitCode::from(outcome.code)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_args(args: &[&str]) -> Outcome {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        run(&args)
    }

    fn out(args: &[&str]) -> String {
        let o = run_args(args);
        assert_eq!(o.code, 0, "{args:?}: {}", o.stderr);
        o.stdout
    }

    #[track_caller]
    fn expect_usage_error(args: &[&str], says: &str) {
        let o = run_args(args);
        assert_eq!(o.code, 2, "{args:?}");
        assert!(o.stdout.is_empty(), "{args:?}");
        assert!(o.stderr.contains(says), "{args:?}: {}", o.stderr);
    }

    #[test]
    fn help_and_version_exit_0() {
        let h = run_args(&["--help"]);
        assert!(h.code == 0 && h.stdout.contains("Usage: testdata <kind>") && h.stderr.is_empty());
        assert_eq!(run_args(&["person", "-h"]).code, 0);
        assert_eq!(out(&["help"]), USAGE);
        // Help wins wherever it appears, even where a value is expected.
        assert_eq!(out(&["name", "--seed", "-h"]), USAGE);
        assert_eq!(out(&["--version"]), "testdata 0.1.0\n");
        assert!(!USAGE.ends_with('\n'));
    }

    #[test]
    fn bad_input_exits_2_with_a_message_on_stderr() {
        expect_usage_error(&[], "missing kind");
        expect_usage_error(&["robot"], "unknown kind 'robot'");
        expect_usage_error(&["email", "extra"], "unexpected argument 'extra'");
        expect_usage_error(&["email", "--colour"], "unknown option '--colour'");
        expect_usage_error(&["email", "--seed"], "--seed needs a value");
        expect_usage_error(&["email", "--seed="], "--seed must not be empty");
        expect_usage_error(
            &["people", "--count", "-3"],
            "--count must be a whole number",
        );
        expect_usage_error(
            &["people", "--count", "ten"],
            "--count must be a whole number",
        );
        expect_usage_error(&["people", "--count", "100001"], "at most 100000");
        expect_usage_error(
            &["email", "--format", "xml"],
            "--format must be text, json or csv",
        );
        expect_usage_error(&["date", "--from", "2020-02-30"], "day is out of range");
        expect_usage_error(&["date", "--to", "12/31/2026"], "expected YYYY-MM-DD");
        expect_usage_error(
            &["date", "--from", "2026-01-02", "--to", "2026-01-01"],
            "is after",
        );
        expect_usage_error(
            &["person", "--from", "2010-01-01", "--to", "2000-01-01"],
            "is after",
        );
        expect_usage_error(&["email", "--from", "2020-01-01"], "apply only to date");
        expect_usage_error(&["email", "--json=yes"], "--json takes no value");
        expect_usage_error(&["--seed", "1"], "missing kind");
        expect_usage_error(&["name", "-x"], "unknown option '-x'");
        expect_usage_error(&["name", "-"], "unknown option '-'");
        expect_usage_error(
            &["date", "--from", "2027-01-01"],
            "--from 2027-01-01 is after --to 2026-12-31",
        );
    }

    #[test]
    fn error_messages_match_blood_exactly() {
        let o = run_args(&["date", "--from=0000-01-01"]);
        assert_eq!(
            o.stderr,
            "testdata: --from '0000-01-01': year must be 1 to 9999\nRun 'testdata --help' for usage.\n"
        );
        let o = run_args(&[]);
        assert_eq!(o.stderr, format!("testdata: missing kind\n\n{USAGE}"));
        let o = run_args(&["city", "--count", ""]);
        assert_eq!(
            o.stderr,
            "testdata: --count must be a whole number, got ''\nRun 'testdata --help' for usage.\n"
        );
    }

    #[test]
    fn count_parses_like_blood() {
        // Blood's parse_u64 accepts a leading + and leading zeros, and nothing else.
        assert_eq!(out(&["city", "--count", "+2"]).lines().count(), 2);
        assert_eq!(out(&["city", "--count=002"]).lines().count(), 2);
        assert_eq!(out(&["city", "--count", "100000"]).lines().count(), 100_000);
        for bad in [
            "",
            " 1",
            "1 ",
            "+",
            "-0",
            "0x5",
            "1_0",
            "18446744073709551616",
        ] {
            expect_usage_error(&["city", "--count", bad], "--count must be a whole number");
        }
    }

    #[test]
    fn the_same_seed_prints_the_same_output_and_different_seeds_differ() {
        let a = out(&["people", "--seed", "42", "--count", "5", "--format", "csv"]);
        let b = out(&["people", "--count=5", "--format=csv", "--seed=42"]);
        assert_eq!(a, b);
        let c = out(&["people", "--seed", "43", "--count", "5", "--format", "csv"]);
        assert_ne!(a, c);
        assert_eq!(
            out(&["email", "--seed", "demo"]),
            out(&["email", "--seed", "demo"])
        );
        assert_ne!(
            out(&["email", "--seed", "demo"]),
            out(&["email", "--seed", "demo2"])
        );
        // Without --seed the seed is 0.
        assert_eq!(out(&["name"]), out(&["name", "--seed", "0"]));
        // The last of repeated options wins, and the kind may come after the options.
        assert_eq!(
            out(&["--seed", "1", "--seed", "2", "name"]),
            out(&["name", "--seed", "2"])
        );
        assert_eq!(
            out(&["email", "--json", "--format", "text"]),
            out(&["email"])
        );
    }

    #[test]
    fn person_is_the_first_record_of_people_with_the_same_seed() {
        let one = out(&["person", "--seed", "42", "--format", "csv"]);
        let many = out(&["people", "--seed", "42", "--count", "3", "--format", "csv"]);
        let (one, many): (Vec<&str>, Vec<&str>) = (one.lines().collect(), many.lines().collect());
        assert!(one.len() == 2 && many.len() == 4);
        assert_eq!(one[..], many[..2]);
        assert_eq!(
            one[0],
            "first_name,last_name,full_name,email,phone,street,city,state,postal_code,birth_date"
        );
    }

    #[test]
    fn count_sets_how_many_values_print() {
        assert_eq!(out(&["people", "--seed", "1"]).split("\n\n").count(), 10);
        assert_eq!(out(&["city", "--count", "7"]).lines().count(), 7);
        assert_eq!(out(&["city", "--count", "0"]), "");
        assert_eq!(out(&["city", "--count", "0", "--format", "csv"]), "");
        assert_eq!(out(&["city", "--count", "0", "--json"]), "[]\n");
        assert_eq!(
            out(&["email", "--count", "3", "--format", "csv"])
                .lines()
                .count(),
            4
        );
    }

    #[test]
    fn json_output_is_an_object_for_one_value_and_an_array_with_count() {
        assert_eq!(
            out(&["email", "--seed", "demo", "--json"]),
            "{\"email\": \"malik.williams@example.com\"}\n"
        );
        let list = out(&["postal-code", "--count", "2", "--json"]);
        assert!(list.starts_with("[\n  {\"postal_code\": ") && list.ends_with("}\n]\n"));
        let p = out(&["person", "--seed", "42", "--json"]);
        assert!(p.starts_with("{\"first_name\": ") && p.contains("\"birth_date\": "));
        assert!(out(&["people", "--count", "1", "--json"]).starts_with("[\n"));
        assert!(out(&["person", "--count", "1", "--json"]).starts_with("[\n"));
    }

    #[test]
    fn readme_examples_print_what_blood_prints() {
        assert_eq!(
            out(&["person", "--seed", "42"]),
            "first_name: Anna\nlast_name: Collins\nfull_name: Anna Collins\n\
             email: anna.collins@example.com\nphone: (250) 555-0162\nstreet: 9083 Union Ave\n\
             city: Rockwood\nstate: NV\npostal_code: 43699\nbirth_date: 1962-01-11\n"
        );
        assert_eq!(
            out(&["company", "--seed", "2", "--count", "4", "--format", "csv"]),
            "company\nFern Ventures\nPine Software Co.\n\"Perez, Flores & Miller\"\nRidge Tools\n"
        );
    }

    #[test]
    fn date_respects_from_and_to() {
        let days = out(&[
            "date",
            "--seed",
            "7",
            "--count",
            "200",
            "--from",
            "2024-12-30",
            "--to",
            "2025-01-01",
        ]);
        assert_eq!(days.lines().count(), 200);
        for line in days.lines() {
            assert!(
                ["2024-12-30", "2024-12-31", "2025-01-01"].contains(&line),
                "{line}"
            );
        }
        let d = out(&[
            "date",
            "--seed",
            "7",
            "--from",
            "2020-01-01",
            "--to",
            "2026-12-31",
        ]);
        let d = d.trim();
        assert!(("2020-01-01"..="2026-12-31").contains(&d) && d.len() == 10);
        let dob = out(&[
            "people",
            "--count",
            "30",
            "--from",
            "1999-01-01",
            "--to",
            "1999-01-31",
            "--format",
            "csv",
        ]);
        for row in dob.lines().skip(1) {
            assert!(row.contains(",1999-01-"), "{row}");
        }
    }

    #[test]
    fn every_value_kind_prints_one_line() {
        for k in &KINDS[2..] {
            assert_eq!(out(&[k, "--seed", "3"]).lines().count(), 1, "{k}");
            let csv = out(&[k, "--format", "csv"]);
            assert_eq!(csv.lines().next(), Some(k.replace('-', "_").as_str()));
        }
    }
}
