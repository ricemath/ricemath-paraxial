//! Given the double-precision measured C calls, when a C99 program links the static library and
//! runs plain, measured, linked, error, warning and four-thread cases, then it exits with 0.
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn build_library() {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let built = Command::new(cargo)
        .args(["build", "-p", "ricemath-paraxial-capi", "--offline"])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
}

#[test]
fn c99_measured_double_program_passes() {
    build_library();
    let dir = std::env::temp_dir().join(format!("rm_measured_double_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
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
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let ran = Command::new(&bin).output().unwrap();
    assert!(
        ran.status.success(),
        "{}",
        String::from_utf8_lossy(&ran.stdout)
    );
}

/// Given the optional header, when a C99 program takes the address of every declared `_u` and
/// `_propagate` function, then all 94 (47 functions, two forms) link.
#[test]
fn every_declared_measured_function_links() {
    build_library();
    let header =
        std::fs::read_to_string(root().join("capi/include/ricemath_paraxial_uncertain.h")).unwrap();
    let names: Vec<&str> = header
        .lines()
        .filter_map(|l| l.strip_prefix("int32_t "))
        .filter_map(|l| l.split('(').next())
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
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("link.c");
    std::fs::write(&src, source).unwrap();
    let out = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-I"])
        .arg(root().join("capi/include"))
        .arg(&src)
        .arg(root().join("target/debug/libricemath_paraxial_capi.a"))
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(dir.join("link"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
