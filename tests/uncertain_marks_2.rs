//! Given the two system functions, their number-form rows explain uncertainty support.
#![cfg(test)]

#[cfg(test)]
mod common;

use std::path::Path;

fn assert_resolved(text: &str, module: &str, name: &str) {
    let mut rows = text.lines();
    let header: Vec<_> = rows.next().unwrap().split('\t').collect();
    let reason_column = header
        .iter()
        .position(|column| *column == "reason")
        .unwrap();
    let row = rows
        .find(|line| line.split('\t').next() == Some(name))
        .unwrap_or_else(|| panic!("{module}::{name}: missing number-form row"));
    let reason = row.split('\t').nth(reason_column).unwrap();
    assert!(
        !reason.contains("to do"),
        "{module}::{name}: unresolved reason: {reason}"
    );
}

/// Given the named functions, when their lists are read, then each has a resolved reason.
#[test]
fn system_functions_have_resolved_uncertainty_marks() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lists = root.join("docs/number-forms");
    if !lists.is_dir() {
        eprintln!("SKIP: docs/number-forms/ is absent from the unpacked package");
        return;
    }
    for (module, name) in [("matrix", "system_matrix"), ("seidel", "system_seidel")] {
        let text = std::fs::read_to_string(lists.join(format!("{module}.tsv"))).unwrap();
        assert_resolved(&text, module, name);
    }
}

/// Given an absent function row, when checked, then the check names the missing function.
#[test]
#[should_panic(expected = "matrix::system_matrix: missing number-form row")]
fn an_absent_row_is_rejected() {
    assert_resolved(
        "function\treason\nother\tall forms available\n",
        "matrix",
        "system_matrix",
    );
}

/// Given an unresolved reason, when checked, then the check names the open function.
#[test]
#[should_panic(expected = "seidel::system_seidel: unresolved reason")]
fn an_open_reason_is_rejected() {
    assert_resolved(
        "function\treason\nsystem_seidel\tuncertain: to do\n",
        "seidel",
        "system_seidel",
    );
}
