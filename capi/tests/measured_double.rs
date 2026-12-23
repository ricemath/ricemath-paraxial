//! Given the double-precision measured C calls, when a C99 program links the static library and
//! runs plain, measured, linked, error, warning and four-thread cases, then it exits with 0.
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[test]
fn c99_measured_double_program_passes() {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let built = Command::new(cargo)
        .args(["build", "-p", "ricemath-paraxial-capi", "--offline"])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
    let dir = std::env::temp_dir().join(format!("rm_measured_double_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let bin = dir.join("measured_double");
    let compiled = Command::new("cc")
        .args(["-std=c99", "-D_POSIX_C_SOURCE=200809L", "-Wall", "-Wextra", "-Werror", "-pedantic"])
        .arg("-I")
        .arg(root().join("capi/include"))
        .arg(root().join("capi/tests/measured_double.c"))
        .arg(root().join("target/debug/libricemath_paraxial_capi.a"))
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&bin)
        .output()
        .unwrap();
    assert!(compiled.status.success(), "{}", String::from_utf8_lossy(&compiled.stderr));
    let ran = Command::new(&bin).output().unwrap();
    assert!(ran.status.success(), "{}", String::from_utf8_lossy(&ran.stdout));
}
