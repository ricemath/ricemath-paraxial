//! Given the double-precision measured C calls, when a C99 program links the static library and
//! runs plain, measured, linked, error, warning and four-thread cases, then it exits with 0.
#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), Box<dyn core::error::Error>>;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[cfg(all(unix, not(target_env = "musl")))]
fn build_library() -> TestResult {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let built = Command::new(cargo)
        .args(["build", "-p", "ricemath-paraxial-capi", "--offline"])
        .current_dir(root())
        .output()?;
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    Ok(())
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn c99_measured_double_program_passes() -> TestResult {
    if !tool_present::tool_present("cc", "--version") {
        return Ok(());
    }
    build_library()?;
    let dir = std::env::temp_dir().join(format!("rm_measured_double_{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let bin = dir.join("measured_double");
    let compiled = Command::new("cc")
        .args([
            "-std=c99",
            "-D_POSIX_C_SOURCE=200809L",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
        ])
        .arg("-I")
        .arg(root().join("capi/include"))
        .arg(root().join("capi/tests/measured_double.c"))
        .arg(root().join("target/debug/libricemath_paraxial_capi.a"))
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&bin)
        .output()?;
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let ran = Command::new(&bin).output()?;
    assert!(
        ran.status.success(),
        "{}",
        String::from_utf8_lossy(&ran.stdout)
    );
    Ok(())
}

/// Given the optional header, when a C99 program takes the address of every declared `_u` and
/// `_propagate` function, then all 94 (47 functions, two forms) link.
#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn every_declared_measured_function_links() -> TestResult {
    if !tool_present::tool_present("cc", "--version") {
        return Ok(());
    }
    build_library()?;
    let header =
        std::fs::read_to_string(root().join("capi/include/ricemath_paraxial_uncertain.h"))?;
    let names: Vec<&str> = header
        .lines()
        .filter_map(|l| l.strip_prefix("int32_t "))
        .filter_map(|l| l.split('(').next())
        .filter(|n| !n.contains("_f32_"))
        .filter(|n| n.ends_with("_u") || n.ends_with("_propagate"))
        .collect();
    assert_eq!(names.len(), 94);
    let mut source = String::from(
        "#include \"ricemath_paraxial_uncertain.h\"\nint main(void) {\n  void (*p[])(void) = {\n",
    );
    for n in &names {
        source += &["    (void (*)(void))", n, ",\n"].concat();
    }
    source.push_str("  };\n  return p[0] == 0;\n}\n");
    let dir = std::env::temp_dir().join(format!("rm_measured_link_{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let src = dir.join("link.c");
    std::fs::write(&src, source)?;
    let out = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-I"])
        .arg(root().join("capi/include"))
        .arg(&src)
        .arg(root().join("target/debug/libricemath_paraxial_capi.a"))
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(dir.join("link"))
        .output()?;
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(())
}
