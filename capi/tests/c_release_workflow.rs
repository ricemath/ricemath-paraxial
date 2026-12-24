//! Check `.github/workflows/c-release.yml` and the prebuilt-archive section of `docs/c-api.md`.
use std::fs;

const CHECKOUT: &str = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1";

fn read(path: &str) -> String {
    let full = format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(full).unwrap_or_default()
}

fn workflow() -> String {
    read(".github/workflows/c-release.yml")
}

/// The text of the `release:` job, up to the end of the file.
fn release_job(text: &str) -> Result<&str, String> {
    let start = text.find("\n  release:\n").ok_or("no release job")?;
    Ok(&text[start..])
}

fn check_workflow(text: &str) -> Result<(), String> {
    for needle in ["'v*'", "'c-v*'", "workflow_dispatch:", "SHA256SUMS.txt"] {
        if !text.contains(needle) {
            return Err(format!("missing {needle}"));
        }
    }
    for target in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        if !text.contains(target) {
            return Err(format!("missing target {target}"));
        }
    }
    for line in text.lines() {
        let t = line.trim_start().trim_start_matches("- ");
        if let Some(rest) = t.strip_prefix("uses:") {
            let spec = rest.split_whitespace().next().unwrap_or("");
            let sha = spec.rsplit_once('@').map_or("", |(_, s)| s);
            if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(format!("unpinned action: {line}"));
            }
        }
    }
    let cond = release_job(text)?
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("release job has no if")?;
    if !cond.contains("github.event_name == 'push'")
        || !cond.contains("refs/tags/v")
        || !cond.contains("refs/tags/c-v")
        || cond.contains("workflow_dispatch")
    {
        return Err(format!("release condition is not tag-push only: {cond}"));
    }
    Ok(())
}

#[test]
fn workflow_is_valid() {
    assert_eq!(check_workflow(&workflow()), Ok(()));
}

#[test]
fn unpinned_action_is_rejected() {
    let text = workflow().replacen(CHECKOUT, "actions/checkout@v7", 1);
    assert!(check_workflow(&text).is_err());
}

#[test]
fn dispatch_release_is_rejected() {
    let text = workflow().replace("github.event_name == 'push' && ", "");
    assert!(check_workflow(&text).is_err());
    let text = workflow().replace(
        "github.event_name == 'push'",
        "github.event_name == 'workflow_dispatch'",
    );
    assert!(check_workflow(&text).is_err());
}

#[test]
fn docs_have_prebuilt_section() {
    let doc = read("docs/c-api.md");
    for needle in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-paraxial/releases",
        "ricemath-paraxial-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(doc.contains(needle), "missing {needle}");
    }
}

fn matrix_entries(text: &str) -> Vec<&str> {
    let start = text.find("        include:\n").unwrap_or(0);
    let end = text.find("    runs-on:").unwrap_or(text.len());
    text[start..end]
        .split("          - target:")
        .skip(1)
        .collect()
}

#[test]
fn matrix_has_ten_entries_with_levels() {
    let text = workflow();
    let entries = matrix_entries(&text);
    assert_eq!(entries.len(), 10);
    assert_eq!(
        entries
            .iter()
            .filter(|e| e.contains("level: baseline"))
            .count(),
        6
    );
    assert!(text.contains("aarch64-pc-windows-msvc"));
    assert!(text.contains("windows-11-arm"));
    for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for level in ["x86-64-v3", "x86-64-v4"] {
            let want = format!("level: {level}");
            let n = entries
                .iter()
                .filter(|e| e.trim_start().starts_with(target) && e.contains(&want))
                .count();
            assert_eq!(n, 1, "{target} {level}");
        }
    }
}

#[test]
fn level_builds_turn_fma_off() {
    let text = workflow();
    assert!(text.contains("-C target-cpu=${LEVEL} -C target-feature=-fma"));
    assert!(!text.contains("target-cpu=native"));
    assert!(text.contains("RICEMATH_PARAXIAL_LIB"));
    assert!(text.contains("built and not run"));
    assert!(text.contains("-arch=$arch -host_arch=$arch"));
}

#[test]
fn release_counts_ten_archives() {
    let text = workflow();
    let job = release_job(&text).unwrap_or_default();
    assert!(job.contains("-eq 10"));
    assert!(!job.contains("-eq 5"));
}

#[test]
fn docs_have_archive_table() {
    let doc = read("docs/c-api.md");
    let normal = doc.find("| Normal (recommended)");
    let v3 = doc.find("| x86-64-v3,");
    assert!(normal.is_some() && v3.is_some() && normal < v3);
    assert!(doc.contains("/lib64/ld-linux-x86-64.so.2 --help"));
}
