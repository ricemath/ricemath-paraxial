//! The README is the crates.io page: it must speak to Rust users and hold no repository-work text.

const README: &str = include_str!("../README.md");

/// Byte offset of a heading line, or `None` when the README has no such line.
fn heading(name: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == name {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

/// Given the README, when read, then the crate name comes first, then the Languages line, then a description before Install.
#[test]
fn first_line_is_crate_name_then_description() {
    let mut lines = README.lines().filter(|line| !line.trim().is_empty());
    assert_eq!(lines.next(), Some("# ricemath-paraxial"));
    assert!(lines.next().unwrap().starts_with("**Languages:**"));
    let first_text = lines.next().unwrap();
    assert!(
        !first_text.starts_with('#'),
        "description must follow the Languages line"
    );
    assert!(first_text.contains("light"));
}

/// Given the README, when read, then the main sections come in the agreed order.
#[test]
fn main_headings_are_in_order() {
    let names = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut previous = 0;
    for name in names {
        let at = heading(name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(at > previous, "{name} out of order");
        previous = at;
    }
    let install = heading("## Install").unwrap();
    let quick = heading("## Quick start").unwrap();
    assert!(README[install..quick].contains("cargo add ricemath-paraxial"));
    assert!(heading("## Other languages").is_none());
}

/// Given the README, when searched, then it has no repository-work or publish-state text.
#[test]
fn no_repository_work_text() {
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}
