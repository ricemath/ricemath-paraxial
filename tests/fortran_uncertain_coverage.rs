//! Coverage of the Fortran folder: each function that the C library offers with a form for numbers
//! with an uncertainty (`_propagate`, double precision) must have a generic name in the two
//! Fortran modules for uncertain numbers, or a reason in `EXCEPTIONS`. The calls are run by
//! `fortran/check.sh` (the test program `check_uncertain_forms`).

const HEADER: &str = include_str!("../capi/include/ricemath_paraxial_uncertain.h");
const MODULES: [&str; 2] = [
    include_str!("../fortran/src/ricemath_paraxial_uncertain.f90"),
    include_str!("../fortran/src/ricemath_paraxial_uncertain_forms.f90"),
];

/// A function with a reason why Fortran has no form for it. Empty: each function has one.
const EXCEPTIONS: [(&str, &str); 0] = [];

fn c_names(header: &str) -> Vec<String> {
    let mut names: Vec<String> = header
        .lines()
        .filter_map(|l| l.strip_prefix("int32_t rm_paraxial_"))
        .filter_map(|l| l.split_once("_propagate(").map(|(n, _)| n.to_string()))
        .filter(|n| !n.ends_with("_f32"))
        .collect();
    names.sort();
    names.dedup();
    names
}

/// The names that have no generic interface in the given module texts.
fn missing(header: &str, modules: &[&str]) -> Vec<String> {
    c_names(header)
        .into_iter()
        .filter(|n| !EXCEPTIONS.iter().any(|(e, _)| e == n))
        .filter(|n| {
            let want = format!("interface {n}\n");
            !modules.iter().any(|m| m.contains(&want))
        })
        .collect()
}

#[test]
fn the_header_lists_the_functions_with_an_uncertain_form() {
    assert!(c_names(HEADER).len() >= 47, "the C header lost functions");
}

#[test]
fn each_c_function_with_an_uncertain_form_is_in_fortran() {
    let gone = missing(HEADER, &MODULES);
    assert!(
        gone.is_empty(),
        "Fortran has no uncertain form of: {gone:?}"
    );
}

#[test]
fn a_folder_without_one_function_fails_and_names_it() {
    let copy: Vec<String> = MODULES
        .iter()
        .map(|m| m.replace("interface compose\n", "interface composed\n"))
        .collect();
    let refs: Vec<&str> = copy.iter().map(String::as_str).collect();
    assert_eq!(missing(HEADER, &refs), vec!["compose".to_string()]);
}

#[test]
fn each_exception_has_a_reason() {
    for (name, reason) in EXCEPTIONS {
        assert!(
            reason.len() > 20 && !reason.contains("not written yet"),
            "{name}"
        );
    }
}
