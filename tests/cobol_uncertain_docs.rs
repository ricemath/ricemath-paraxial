//! Scenario 'COBOL -U entries are listed and have a copybook': the section of `docs/uncertainty-scope.md` holds
//! the sorted list of the functions that `cobol/` lacked, both halves have a copybook and a call of the C
//! `_propagate` function, and the COBOL tests run in `cobol/check.sh` (the gate runs it).
use std::fs;

fn section_names(scope: &str, label: &str) -> Vec<String> {
    let start = scope.find(label).expect("the label is in the section");
    let line = scope[start..].lines().next().expect("a line");
    let names = &line[line
        .find("): ")
        .map_or(line.find(": ").unwrap_or(0), |i| i + 1)..];
    names
        .split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

#[test]
fn cobol_missing_list_is_sorted_and_split_in_two() {
    let scope = include_str!("../docs/uncertainty-scope.md");
    let first = section_names(scope, "First half, done in");
    let rest = section_names(scope, "Second half, done in");
    let all: Vec<String> = first.iter().chain(rest.iter()).cloned().collect();
    let mut sorted = all.clone();
    sorted.sort();
    assert_eq!(all, sorted, "the list is sorted by name");
    assert_eq!(
        first.len(),
        all.len().div_ceil(2),
        "the first half is rounded up"
    );
    let header = include_str!("../capi/include/ricemath_paraxial_uncertain.h");
    for name in &all {
        let call = format!("rm_paraxial_{name}_propagate(");
        assert!(header.contains(&call), "{name} has a _propagate form");
    }
}

#[test]
fn cobol_first_half_has_copybook_and_call() {
    let scope = include_str!("../docs/uncertainty-scope.md");
    let dispatch = include_str!("../cobol/tests/uncertain_dispatch.cob");
    let mut names = section_names(scope, "First half, done in");
    names.extend(section_names(scope, "Second half, done in"));
    assert_eq!(names.len(), 47, "every function has a -U entry");
    for name in names {
        let book = format!(
            "cobol/copybooks/RMPU{}.cpy",
            name.replace('_', "").to_uppercase()
        );
        let text = fs::read_to_string(book).expect("the copybook exists");
        assert!(
            text.contains("XPFX-OUT-NOTE"),
            "{name} copybook has the note"
        );
        assert!(
            dispatch.contains(&format!("CALL \"rm_paraxial_{name}_propagate\"")),
            "{name} has the call of the C function"
        );
    }
}

#[test]
fn cobol_check_runs_the_uncertain_test() {
    let check = include_str!("../cobol/check.sh");
    assert!(check.contains("uncertain_dispatch"));
    assert!(check.contains("RICEMATH_UNCERTAIN_REF"));
}
