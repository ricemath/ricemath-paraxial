//! Linux: the shared library names itself by its SONAME, so a program linked with the full
//! path of the file needs only the short name. Uses `readelf -d` and `cc` (both on the runner).
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_paraxial_capi.so";

/// The built shared library, in the `debug` or `release` folder of the target folder of this checkout.
fn shared_library() -> Result<PathBuf, String> {
    let target = match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("target"),
    };
    ["debug", "release"]
        .iter()
        .map(|profile| target.join(profile).join(SHORT))
        .find(|p| p.is_file())
        .ok_or_else(|| {
            "shared library not built: run cargo build -p ricemath-paraxial-capi first".to_string()
        })
}

fn run(program: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("{program}: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "{program} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The `Library soname` value that `readelf -d` prints for `file`, if any.
fn soname_of(file: &Path) -> Result<Option<String>, String> {
    let text = run("readelf", &["-d", &file.to_string_lossy()])?;
    Ok(text.lines().find_map(|l| {
        let rest = l.split("Library soname: [").nth(1)?;
        Some(rest.trim_end().trim_end_matches(']').to_string())
    }))
}

/// The `NEEDED` entries that `readelf -d` prints for `file`.
fn needed_of(file: &Path) -> Result<Vec<String>, String> {
    let text = run("readelf", &["-d", &file.to_string_lossy()])?;
    Ok(text
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| l.split("Shared library: [").nth(1))
        .map(|rest| rest.trim_end().trim_end_matches(']').to_string())
        .collect())
}

#[test]
fn linux_shared_library_has_short_soname() -> Result<(), String> {
    let lib = shared_library()?;
    assert_eq!(soname_of(&lib)?.as_deref(), Some(SHORT));
    Ok(())
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() -> Result<(), String> {
    let lib = shared_library()?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let smoke = root.join("capi/tests/smoke.c");
    let out_dir = std::env::temp_dir().join(format!("paraxial-soname-{}", std::process::id()));
    std::fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
    let exe = out_dir.join("smoke-full-path");
    let include = root.join("capi/include");
    run(
        "cc",
        &[
            "-std=c99",
            "-I",
            &include.to_string_lossy(),
            &smoke.to_string_lossy(),
            &lib.to_string_lossy(),
            "-lm",
            "-ldl",
            "-lpthread",
            "-o",
            &exe.to_string_lossy(),
        ],
    )?;
    let needed = needed_of(&exe)?;
    let _ = std::fs::remove_dir_all(&out_dir);
    assert!(needed.iter().any(|n| n == SHORT), "NEEDED is {needed:?}");
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED has a path: {needed:?}"
    );
    Ok(())
}
