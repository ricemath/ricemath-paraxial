//! The guide page `docs/guide/numbers-with-an-uncertainty.md`: order, rules and example output.
use ricemath_paraxial::matrix::thin_lens_u;
use ricemath_paraxial::thin_lens;
use ricemath_paraxial::uncertain::Measured;

const PAGE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");

/// The output of the Rust example on the page.
fn rust_example() -> String {
    let plain = thin_lens(0.1_f64).unwrap();
    let m = thin_lens_u(Measured::new(0.1_f64, 0.001).unwrap()).unwrap();
    let c = m[2].unwrap();
    format!(
        "plain c: {}\nuncertain c: {} +/- {}\nsame bits: {}\n",
        plain.c,
        c.value,
        c.std_dev,
        plain.c.to_bits() == c.value.to_bits()
    )
}

/// The text block that follows the nth block of a language on the page.
fn block_after(lang: &str, n: usize) -> String {
    let start = PAGE
        .match_indices(&format!("```{lang}\n"))
        .nth(n)
        .expect("block")
        .0;
    let rest = &PAGE[start..];
    let (_, rest) = rest.split_once("```text\n").expect("output block");
    rest.split_once("```").unwrap().0.to_string()
}

/// Given the Rust example on the page, when the gate runs it, then its output equals the output on the page.
#[test]
fn rust_example_output_equals_the_page() {
    assert_eq!(rust_example(), block_after("rust", 0));
}

/// Given the Rust example on the page, when it is read, then it holds the same print lines as the test.
#[test]
fn rust_example_on_the_page_has_the_test_calls() {
    for needle in [
        "thin_lens(0.1_f64)?",
        "thin_lens_u(Measured::new(0.1_f64, 0.001)?)?",
        "println!(\"plain c: {}\", plain.c);",
        "println!(\"uncertain c: {} +/- {}\", c.value, c.std_dev);",
    ] {
        assert!(PAGE.contains(needle), "missing: {needle}");
    }
}

/// Given the page, when the sections are read, then the second one is "Without uncertainty nothing changes".
#[test]
fn second_section_says_nothing_changes() {
    let headings: Vec<&str> = PAGE.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(headings[1], "## Without uncertainty nothing changes");
    let section = PAGE
        .split("## Without uncertainty nothing changes")
        .nth(1)
        .unwrap();
    let section = section.split("\n## ").next().unwrap();
    for needle in [
        "same signature",
        "same type",
        "no slower",
        "no new argument",
        "nothing more to install",
    ] {
        assert!(section.contains(needle), "missing: {needle}");
    }
}

/// Given the page, when it is read, then it covers each topic of the guide.
#[test]
fn page_covers_its_topics() {
    for needle in [
        "std_dev",
        "near_limit",
        "larger +/-",
        "unavailable",
        "correlat",
        "first order",
        "the inputs count as independent",
    ] {
        assert!(PAGE.contains(needle), "missing: {needle}");
    }
}

/// Given the README, when read, then the plain call comes first and the uncertainty section comes
/// later with a link to the guide.
#[test]
fn readme_puts_plain_call_first() {
    let readme = include_str!("../README.md");
    let quick = readme.find("## Quick start").unwrap();
    let section = readme
        .find("## Numbers with an uncertainty (optional)")
        .expect("section");
    assert!(quick < section);
    assert!(!readme[..section].to_lowercase().contains("uncertain"));
    assert!(readme[section..].contains("docs/guide/numbers-with-an-uncertainty.md"));
}

/// Given the guide index and functions page, when read, then both link to the new page.
#[test]
fn index_and_functions_link_to_the_page() {
    assert!(include_str!("../docs/guide/index.md").contains("numbers-with-an-uncertainty.md"));
    assert!(include_str!("../docs/pages/functions.md").contains("numbers-with-an-uncertainty.md"));
}
