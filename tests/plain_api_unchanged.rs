//! Pins plain signatures and native result bits. Regenerate explicitly with
//! `python3 -I tools/oracle/gen_plain_api.py`; tests only read the snapshot.

#[cfg(test)]
mod common;
#[path = "data/plain_support.rs"]
mod plain_support;

use std::collections::BTreeSet;

fn missing(pins: &str, current: &str) -> Vec<String> {
    let current: BTreeSet<_> = current.lines().collect();
    pins.lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty() && !current.contains(line))
        .map(str::to_owned)
        .collect()
}

// The scope and bit baseline describe plain functions. New uncertainty forms are
// tested separately; the pinned signature comparison above still sees all entries.
fn is_plain_signature(line: &str) -> bool {
    let Some(qualified) = line
        .strip_prefix("rust ")
        .and_then(|s| s.split_whitespace().next())
    else {
        return false;
    };
    !qualified.starts_with("uncertain::")
        && !qualified.ends_with("_u")
        && !qualified.ends_with("_propagate")
}

/// Given plain and uncertainty signatures, when classified, then only plain calls need plain pins.
#[test]
fn plain_baseline_excludes_only_uncertainty_forms() {
    assert!(is_plain_signature(
        "rust gaussian::rayleigh_range pub fn rayleigh_range"
    ));
    assert!(is_plain_signature(
        "rust gaussian::new_plain_function pub fn new_plain_function"
    ));
    assert!(is_plain_signature("rust RayMatrix::new pub const fn new"));
    assert!(!is_plain_signature(
        "rust gaussian_u::rayleigh_range_u pub fn rayleigh_range_u"
    ));
    assert!(!is_plain_signature(
        "rust gaussian_u::rayleigh_range_propagate pub fn rayleigh_range_propagate"
    ));
    assert!(!is_plain_signature("rust uncertain::new pub fn new"));
    assert!(!is_plain_signature("export gaussian::rayleigh_range"));
}

/// Given existing pins, when a signature or bit changes, then the function is named.
#[test]
fn plain_api_unchanged() {
    let pins = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/plain_api.txt"
    ))
    .unwrap_or_default();
    assert!(pins.lines().count() > 300, "plain API snapshot is missing");
    let current = plain_support::snapshot();
    let failures = missing(&pins, &current);
    assert!(
        failures.is_empty(),
        "changed or missing functions:\n{}",
        failures.join("\n")
    );
}

/// Given changed, missing and added entries, when compared, then only removals and changes fail.
#[test]
fn comparison_rejects_changes_and_allows_additions() {
    let signature = "rust matrix::propagation pub fn propagation<T: Float>(distance: T)";
    let bits = "bits f64 rayleigh_range point=1 0123";
    let pins = format!("{signature}\n{bits}\n");
    assert_eq!(
        missing(&pins, &format!("{pins}rust new_function\n")),
        Vec::<String>::new()
    );
    assert_eq!(missing(&pins, signature), vec![bits]);
    assert_eq!(missing(&pins, bits), vec![signature]);
    assert_eq!(
        missing(bits, "bits f64 rayleigh_range point=1 0124"),
        vec![bits]
    );
    assert_eq!(
        missing(
            signature,
            "rust matrix::propagation pub fn propagation(distance: f64)"
        ),
        vec![signature]
    );
}

/// Given the public source API, when checked against the table, then every function has a decision.
#[test]
fn uncertainty_scope_covers_public_functions() {
    let table = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/uncertainty-scope.md"
    ))
    .unwrap_or_default();
    for line in plain_support::signatures()
        .lines()
        .filter(|s| is_plain_signature(s))
    {
        let name = line.split_whitespace().nth(1).unwrap_or_default();
        let marker = format!("| `{name}` | ");
        let row = table.lines().find(|row| row.starts_with(&marker));
        assert!(
            row.is_some_and(|r| r.contains("In scope") || r.contains("Out: ")),
            "missing scope or reason: {name}"
        );
    }
}

/// Given a generated baseline, when inspected, then every scalar has three points per precision.
#[test]
fn snapshot_has_three_points_per_scalar_and_precision() {
    let pins = include_str!("data/plain_api.txt");
    for line in plain_support::signatures()
        .lines()
        .filter(|s| is_plain_signature(s))
    {
        let qualified = line.split_whitespace().nth(1).unwrap_or_default();
        if qualified.starts_with("Float::")
            || qualified.chars().next().is_some_and(char::is_uppercase)
            || qualified.starts_with("batch::")
        {
            continue;
        }
        let name = qualified.split("::").nth(1).unwrap_or_default();
        if name == "system_seidel" {
            continue;
        }
        for kind in ["f32", "f64"] {
            for point in 1..=3 {
                let key = format!("bits {kind} {name} point={point} ");
                assert_eq!(
                    pins.lines().filter(|line| line.starts_with(&key)).count(),
                    1,
                    "missing or duplicate {key}"
                );
            }
        }
    }
}

/// Given the manifest, when the `libm` line is read, then the version is exactly `=0.2.16`.
#[test]
fn libm_version_is_exact() {
    let manifest = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .unwrap_or_default();
    let line = manifest
        .lines()
        .find(|line| line.trim_start().starts_with("libm"))
        .unwrap_or_default();
    assert!(
        line.contains("\"=0.2.16\""),
        "libm must be pinned to =0.2.16: {line}"
    );
}

// not here: error_kind: C helper that reads an error value and gives a code; it has no number argument
// not here: error_kind_name: C helper that gives a text from a code; it has no number argument
// not here: note_text: C helper that gives a text; it has no number argument
// not here: identity: RayMatrix::identity has no argument
