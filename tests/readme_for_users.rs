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

/// Given the README, when read, then the crate name comes first and a description follows.
#[test]
fn first_line_is_crate_name_then_description() {
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-paraxial"));
    let first_text = lines.find(|line| !line.trim().is_empty()).unwrap();
    assert!(
        !first_text.starts_with('#'),
        "description must follow the title"
    );
    assert!(first_text.contains("paraxial optics"));
}

/// Given the README, when read, then Install, Example and Citations come in this order.
#[test]
fn main_headings_are_in_order() {
    let install = heading("## Install").expect("## Install");
    let example = heading("## Example").expect("## Example");
    let citations = heading("## Citations and licence").expect("## Citations and licence");
    assert!(install < example && example < citations);
    assert!(README[install..example].contains("cargo add ricemath-paraxial"));
    if let Some(other) = heading("## Other languages") {
        assert!(
            example < other,
            "## Other languages must come after ## Example"
        );
    }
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

/// Given the README, when read, then each language has a header with a status and its document link.
#[test]
fn other_languages_have_status_and_link() {
    let start = heading("## Other languages").expect("## Other languages");
    let end = heading("## Citations and licence").unwrap();
    let section = &README[start..end];
    let languages = [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ];
    let mut previous = 0;
    for (header, document) in languages {
        let at = heading(header).unwrap_or_else(|| panic!("missing {header}"));
        assert!(
            at > start && at < end && at > previous,
            "{header} out of order"
        );
        previous = at;
        let body = section[at - start..].lines().skip(1);
        let body: Vec<_> = body.take_while(|line| !line.starts_with('#')).collect();
        let body = body.join("\n");
        assert!(
            body.contains(&format!("[{document}]({document})")),
            "{header} link"
        );
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{header} status"
        );
        assert!(body.contains("The repository of this crate also contains"));
    }
}
