//! Runs the built `testdata` binary to check what reaches stdout, stderr and the exit status.

use std::process::{Command, Output};

fn testdata(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_testdata"))
        .args(args)
        .output()
        .expect("run testdata")
}

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).expect("UTF-8 output")
}

#[test]
fn success_prints_to_stdout_and_exits_0() {
    let o = testdata(&["email", "--seed", "demo", "--json"]);
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(
        text(&o.stdout),
        "{\"email\": \"malik.williams@example.com\"}\n"
    );
    assert!(o.stderr.is_empty());
}

#[test]
fn help_goes_to_stdout_without_a_trailing_newline() {
    let o = testdata(&["--help"]);
    assert_eq!(o.status.code(), Some(0));
    let help = text(&o.stdout);
    assert!(help.starts_with("testdata: seeded fake test data"));
    assert!(help.contains("\nUsage: testdata <kind> [options]\n"));
    assert!(help.ends_with("Exit status: 0 on success, 2 on bad input."));
}

#[test]
fn bad_input_prints_one_message_to_stderr_and_exits_2() {
    let o = testdata(&["people", "--count", "nope"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(o.stdout.is_empty());
    assert_eq!(
        text(&o.stderr),
        "testdata: --count must be a whole number, got 'nope'\nRun 'testdata --help' for usage.\n"
    );
}

#[test]
fn missing_kind_prints_the_usage_to_stderr() {
    let o = testdata(&[]);
    assert_eq!(o.status.code(), Some(2));
    assert!(o.stdout.is_empty());
    let err = text(&o.stderr);
    assert!(err.starts_with("testdata: missing kind\n\ntestdata: seeded fake test data"));
    assert!(err.ends_with("2 on bad input.\n"));
}

#[test]
fn empty_output_prints_nothing() {
    let o = testdata(&["city", "--count", "0"]);
    assert_eq!(o.status.code(), Some(0));
    assert!(o.stdout.is_empty() && o.stderr.is_empty());
}

#[cfg(unix)]
#[test]
fn arguments_that_are_not_utf8_are_read_lossily() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let o = Command::new(env!("CARGO_BIN_EXE_testdata"))
        .arg(OsStr::from_bytes(b"city\xff"))
        .output()
        .expect("run testdata");
    assert_eq!(o.status.code(), Some(2));
    assert_eq!(
        text(&o.stderr),
        "testdata: unknown kind 'city\u{fffd}'\nRun 'testdata --help' for usage.\n"
    );
}
