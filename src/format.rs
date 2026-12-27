//! Rendering generated values as text, JSON or CSV.

use std::fmt;
use std::fmt::Write as _;
use std::str::FromStr;

use crate::Person;

/// How to print generated values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Format {
    /// One value per line, or `field: value` lines for records, with a blank line between.
    #[default]
    Text,
    /// A JSON object for one record, or an array of objects.
    Json,
    /// A header row, then one row per record (RFC 4180 quoting, `\n` line ends).
    Csv,
}

/// A format name that is not `text`, `json` or `csv`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadFormat {
    pub text: String,
}

impl fmt::Display for BadFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "format must be text, json or csv, got '{}'", self.text)
    }
}

impl std::error::Error for BadFormat {}

impl Format {
    /// Parses `text`, `json` or `csv` (lowercase only).
    pub fn parse(s: &str) -> Result<Format, BadFormat> {
        match s {
            "text" => Ok(Format::Text),
            "json" => Ok(Format::Json),
            "csv" => Ok(Format::Csv),
            _ => Err(BadFormat {
                text: s.to_string(),
            }),
        }
    }
}

impl FromStr for Format {
    type Err = BadFormat;

    fn from_str(s: &str) -> Result<Format, BadFormat> {
        Format::parse(s)
    }
}

/// One named field of a record. All values are text so every format prints them the same.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub value: String,
}

/// An ordered list of fields: one generated person, or one generated value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub fields: Vec<Field>,
}

impl Record {
    /// A record with one field.
    pub fn single(name: &str, value: &str) -> Record {
        Record {
            fields: vec![Field {
                name: name.to_string(),
                value: value.to_string(),
            }],
        }
    }
}

impl Person {
    /// The person as a flat record, with the address split into columns: `first_name`,
    /// `last_name`, `full_name`, `email`, `phone`, `street`, `city`, `state`,
    /// `postal_code`, `birth_date`.
    pub fn to_record(&self) -> Record {
        let full_name = format!("{} {}", self.first_name, self.last_name);
        let birth_date = self.birth_date.to_string();
        let fields = [
            ("first_name", self.first_name.as_str()),
            ("last_name", self.last_name.as_str()),
            ("full_name", full_name.as_str()),
            ("email", self.email.as_str()),
            ("phone", self.phone.as_str()),
            ("street", self.address.street.as_str()),
            ("city", self.address.city.as_str()),
            ("state", self.address.state.as_str()),
            ("postal_code", self.address.postal_code.as_str()),
            ("birth_date", birth_date.as_str()),
        ];
        Record {
            fields: fields
                .into_iter()
                .map(|(name, value)| Field {
                    name: name.to_string(),
                    value: value.to_string(),
                })
                .collect(),
        }
    }
}

/// Renders `records` in `format`. `as_list` asks for a list even for one record: a JSON
/// array instead of one object. Text and CSV look the same either way. Every non-empty
/// output ends with `\n`; text and CSV for no records are empty.
pub fn render(records: &[Record], format: Format, as_list: bool) -> String {
    match format {
        Format::Text => render_text(records),
        Format::Json => render_json(records, as_list),
        Format::Csv => render_csv(records),
    }
}

/// `s` as one CSV field: quoted when it holds a comma, a quote, CR or LF, with each quote
/// doubled (RFC 4180).
pub fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// `s` as a JSON string literal, quotes included. Quote, backslash, and the control
/// characters `\b`, `\f`, `\n`, `\r` and `\t` get short escapes; other control characters
/// below U+0020 are written `\u00XX`; everything else, including non-ASCII, is copied.
pub fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < ' ' => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn render_text(records: &[Record]) -> String {
    let mut out = String::new();
    for (i, rec) in records.iter().enumerate() {
        if let [only] = rec.fields.as_slice() {
            out.push_str(&only.value);
            out.push('\n');
            continue;
        }
        if i > 0 {
            out.push('\n');
        }
        for f in &rec.fields {
            let _ = writeln!(out, "{}: {}", f.name, f.value);
        }
    }
    out
}

fn render_json(records: &[Record], as_list: bool) -> String {
    let list = as_list || records.len() != 1;
    let mut out = String::new();
    if list {
        out.push('[');
    }
    for (i, rec) in records.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        if list {
            out.push_str("\n  ");
        }
        out.push('{');
        for (j, f) in rec.fields.iter().enumerate() {
            if j > 0 {
                out.push_str(", ");
            }
            out.push_str(&json_string(&f.name));
            out.push_str(": ");
            out.push_str(&json_string(&f.value));
        }
        out.push('}');
    }
    if list {
        if !records.is_empty() {
            out.push('\n');
        }
        out.push(']');
    }
    out.push('\n');
    out
}

fn render_csv(records: &[Record]) -> String {
    let Some(first) = records.first() else {
        return String::new();
    };
    let mut out = csv_row(first.fields.iter().map(|f| f.name.as_str()));
    for rec in records {
        out += &csv_row(rec.fields.iter().map(|f| f.value.as_str()));
    }
    out
}

fn csv_row<'a>(cells: impl Iterator<Item = &'a str>) -> String {
    let cells: Vec<String> = cells.map(csv_field).collect();
    cells.join(",") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{people, PersonOptions};

    fn rec(pairs: &[(&str, &str)]) -> Record {
        Record {
            fields: pairs
                .iter()
                .map(|(name, value)| Field {
                    name: name.to_string(),
                    value: value.to_string(),
                })
                .collect(),
        }
    }

    #[test]
    fn csv_fields_are_quoted_and_escaped_per_rfc_4180() {
        assert_eq!(csv_field("plain"), "plain");
        assert_eq!(csv_field(""), "");
        assert_eq!(csv_field("a,b"), "\"a,b\"");
        assert_eq!(csv_field("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(csv_field("two\nlines"), "\"two\nlines\"");
        assert_eq!(csv_field("cr\rhere"), "\"cr\rhere\"");
        let recs = [
            rec(&[("name", "Ana"), ("company", "Lee, Kim & Co")]),
            rec(&[("name", "Bo \"B\""), ("company", "Acme")]),
        ];
        assert_eq!(
            render(&recs, Format::Csv, true),
            "name,company\nAna,\"Lee, Kim & Co\"\n\"Bo \"\"B\"\"\",Acme\n"
        );
        assert_eq!(render(&[], Format::Csv, true), "");
    }

    #[test]
    fn json_output_is_an_object_for_one_record_and_an_array_for_a_list() {
        let one = [Record::single("email", "a\"b@example.com")];
        assert_eq!(
            render(&one, Format::Json, false),
            "{\"email\": \"a\\\"b@example.com\"}\n"
        );
        let one_again = [Record::single("email", "x@example.org")];
        assert_eq!(
            render(&one_again, Format::Json, true),
            "[\n  {\"email\": \"x@example.org\"}\n]\n"
        );
        let two = [Record::single("a", "1"), Record::single("a", "2")];
        assert_eq!(
            render(&two, Format::Json, false),
            "[\n  {\"a\": \"1\"},\n  {\"a\": \"2\"}\n]\n"
        );
        assert_eq!(render(&[], Format::Json, true), "[]\n");
        assert_eq!(render(&[], Format::Json, false), "[]\n");
    }

    #[test]
    fn json_strings_escape_like_blood() {
        assert_eq!(json_string("tab\there"), "\"tab\\there\"");
        // Expected output captured from Blood's json_string on the same input.
        assert_eq!(
            json_string("a/b\u{1}\u{1f}\u{7f}é\u{2028}\u{8}\u{c}\r\n\t\\\"<>&"),
            "\"a/b\\u0001\\u001f\u{7f}é\u{2028}\\b\\f\\r\\n\\t\\\\\\\"<>&\""
        );
    }

    #[test]
    fn text_output_prints_values_or_field_lines() {
        let vals = [
            Record::single("city", "Oakdale"),
            Record::single("city", "Ironwood"),
        ];
        assert_eq!(render(&vals, Format::Text, true), "Oakdale\nIronwood\n");
        let p = people("42", 2, PersonOptions::default());
        let text = render(&[p[0].to_record()], Format::Text, false);
        assert!(text.starts_with(&format!("first_name: {}\n", p[0].first_name)));
        assert!(text.contains(&format!("\nbirth_date: {}\n", p[0].birth_date)));
        assert_eq!(text.lines().count(), 10);
        let two = render(&[p[0].to_record(), p[1].to_record()], Format::Text, true);
        assert_eq!(two.split("\n\n").count(), 2);
        assert_eq!(render(&[], Format::Text, true), "");
    }

    #[test]
    fn person_records_carry_every_field_in_a_fixed_order() {
        let p = people("fields", 1, PersonOptions::default());
        let names: Vec<String> = p[0]
            .to_record()
            .fields
            .into_iter()
            .map(|f| f.name)
            .collect();
        assert_eq!(
            names.join(","),
            "first_name,last_name,full_name,email,phone,street,city,state,postal_code,birth_date"
        );
    }

    #[test]
    fn format_names_parse_and_unknown_ones_fail() {
        assert_eq!(Format::parse("csv"), Ok(Format::Csv));
        assert_eq!(Format::parse("json"), Ok(Format::Json));
        assert_eq!("text".parse::<Format>(), Ok(Format::Text));
        assert!(Format::parse("xml").is_err());
        assert!(Format::parse("JSON").is_err());
    }
}
