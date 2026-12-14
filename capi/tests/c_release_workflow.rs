//! Check `.github/workflows/c-release.yml` and the prebuilt-archive section of `docs/c-api.md`.
use std::fs;

const CHECKOUT: &str = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1";

fn read(path: &str) -> String {
    let full = format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(full).expect("file is readable")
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
