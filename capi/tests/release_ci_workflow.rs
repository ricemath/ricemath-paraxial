//! Check that `.github/workflows/release-ci.yml` tests the unpacked crate package on each system.
use std::fs;

fn workflow() -> String {
    let full = format!(
        "{}/../.github/workflows/release-ci.yml",
        env!("CARGO_MANIFEST_DIR")
    );
    fs::read_to_string(full).unwrap_or_default()
}

/// The text of one job: from its `  name:` line to the next job or the end of the file.
fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let Some(start) = text.find(&format!("\n  {name}:\n")) else {
        return "";
    };
    let rest = &text[start + 1..];
    let is_job_line = |line: &str| {
        line.strip_prefix("  ")
            .is_some_and(|l| l.ends_with(':') && !l.starts_with(' '))
    };
    let mut end = rest.len();
    let mut offset = 0;
    for (n, line) in rest.split_inclusive('\n').enumerate() {
        if n > 0 && is_job_line(line.trim_end()) {
            end = offset;
            break;
        }
        offset += line.len();
    }
    &rest[..end]
}

/// Given the workflow, when each job is read, then it unpacks the .crate file and tests there.
#[test]
fn three_jobs_test_the_unpacked_package() {
    let text = workflow();
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(!body.is_empty(), "no job {name}");
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(body.contains("tar -xzf"), "{name}");
        assert!(body.contains("unpacked"), "{name}");
        assert!(body.contains("\"$LIB_CRATE\"-*"), "{name}");
    }
    assert!(job(&text, "emulated").contains("cross test --release --target ${{ matrix.target }}"));
    assert!(job(&text, "emulated").contains("CROSS_CONFIG"));
    assert!(!text.contains("cargo test --release --locked --workspace\n"));
}

/// Given the native and the Alpine job, when read, then each checks for exactly one .crate file.
#[test]
fn native_and_alpine_check_for_one_crate_file() {
    let text = workflow();
    for name in ["native", "musl"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

/// Given the native job, when read, then the Windows path goes through cygpath.
#[test]
fn windows_path_goes_through_cygpath() {
    let text = workflow();
    let body = job(&text, "native");
    assert!(body.contains(
        "if [ \"$RUNNER_OS\" = Windows ]; then pkg_dir=\"$(cygpath -u \"$pkg_dir\")\"; fi"
    ));
}

/// Given the cross file, when read, then the two targets with the old QEMU use the native runner.
#[test]
fn cross_file_uses_native_runner_for_s390x_and_powerpc() {
    let path = format!("{}/../.github/cross.toml", env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(path).expect("cross.toml");
    for target in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let table = text
            .split("[target.")
            .find(|t| t.starts_with(target))
            .unwrap_or_else(|| panic!("no table {target}"));
        assert!(table.contains("runner = \"native\""), "{target}");
    }
}
