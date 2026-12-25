//! Every documented function is in the validation report, or in `NOT_IN_REPORT` with a reason.
use std::fs;
use std::path::Path;

/// Documented functions that have no reference rows, each with the reason.
/// A name here must not be in the report. A function with an "open fault" goes here too,
/// with its numbers.
const NOT_IN_REPORT: &[(&str, &str)] = &[(
    "batch_kernel",
    "a helper that runs a caller closure over slices; checked by properties in tests/batch.rs, no reference rows",
)];

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

/// The names of the functions that have a section in `docs/pages/functions.md`.
fn documented() -> Vec<String> {
    let text = read("docs/pages/functions.md");
    let mut names = Vec::new();
    for line in text.lines() {
        if line.starts_with("## Numbers with an uncertainty") {
            break;
        }
        let Some(title) = line
            .strip_prefix("### ")
            .or_else(|| line.strip_prefix("## "))
        else {
            continue;
        };
        if !title.is_empty()
            && title
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        {
            names.push(title.to_owned());
        }
    }
    names
}

/// The keys of the report: each entry line starts with two spaces and the quoted name.
fn reported() -> Vec<String> {
    read("docs/validation-report.json")
        .lines()
        .filter_map(|l| l.strip_prefix("  \""))
        .filter_map(|l| l.split('"').next())
        .map(str::to_owned)
        .collect()
}

/// Given the docs, when each documented function is looked up, then it is in the report or in
/// `NOT_IN_REPORT` with a reason.
#[test]
fn every_documented_function_is_in_the_report_or_listed() {
    let (documented, reported) = (documented(), reported());
    assert!(documented.len() >= 50, "{documented:?}");
    let missing: Vec<_> = documented
        .iter()
        .filter(|n| !reported.contains(n) && !NOT_IN_REPORT.iter().any(|(l, _)| l == n))
        .collect();
    assert!(missing.is_empty(), "not in the report: {missing:?}");
}

/// Given `NOT_IN_REPORT`, when its names are looked up, then each has a reason, is documented,
/// and is not in the report.
#[test]
fn not_in_report_names_are_honest() {
    let (documented, reported) = (documented(), reported());
    for (name, reason) in NOT_IN_REPORT {
        assert!(!reason.is_empty(), "{name}: no reason");
        assert!(
            documented.iter().any(|d| d == name),
            "{name}: not documented"
        );
        assert!(
            !reported.iter().any(|r| r == name),
            "{name}: is in the report"
        );
    }
}

/// Given the report, when a pattern line is read, then an entry has an f64 object with rows.
#[test]
fn every_entry_counts_rows() {
    for line in read("docs/validation-report.json")
        .lines()
        .filter(|l| l.starts_with("  \""))
    {
        assert!(line.contains("\"f64\": {\"error_rows\""), "{line}");
        assert!(!line.contains("\"rows\": 0,"), "{line}");
    }
}
