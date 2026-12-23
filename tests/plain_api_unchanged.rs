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
        .filter(|s| s.starts_with("rust "))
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
        .filter(|s| s.starts_with("rust "))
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
