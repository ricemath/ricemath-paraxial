//! Order and content of the uncertainty section of `docs/perl.md`, and the files of the Perl binding.
use std::fs;

fn page() -> String {
    fs::read_to_string("docs/perl.md").expect("docs/perl.md")
}

/// Given docs/perl.md, when the sections are read, then plain usage comes first and the measured
/// inputs section comes after the functions.
#[test]
fn plain_usage_comes_before_measured_inputs() {
    let text = page();
    let quick = text.find("## Quick start").expect("quick start");
    let functions = text.find("## Functions").expect("functions");
    let measured = text.find("## Measured inputs").expect("measured inputs");
    assert!(quick < functions && functions < measured);
    let plain_part = &text[..measured];
    assert!(!plain_part.contains("std_dev"));
    assert!(!plain_part.to_lowercase().contains("uncertain"));
}

/// Given the measured inputs section, when it is read, then it holds the side by side call, the
/// independence statement, the unchanged plain call and the gradient example.
#[test]
fn measured_section_states_the_rules() {
    let text = page();
    let section = &text[text.find("## Measured inputs").expect("section")..];
    for needle in [
        "Side by side",
        "independent",
        "Plain calls do not change",
        "gradient",
        "correlation 1",
        "near_limit",
        "unavailable",
        "loses the correlation",
    ] {
        assert!(section.contains(needle), "missing: {needle}");
    }
}

/// Given the Perl module, when the table is read, then the wrapper is installed in double precision only.
#[test]
fn wrapper_is_installed_for_double_precision() {
    let module = fs::read_to_string("perl/lib/Math/RiceMath/Paraxial.pm").expect("module");
    assert!(module.contains("Uncertain::wrap"));
    let flat = module.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(flat.contains("!$suffix && $row->[0] ne 'system_matrix'"));
    let manifest = fs::read_to_string("perl/MANIFEST").expect("manifest");
    assert!(manifest.contains("lib/Math/RiceMath/Paraxial/Uncertain.pm"));
    assert!(manifest.contains("t/30-uncertain.t"));
}
