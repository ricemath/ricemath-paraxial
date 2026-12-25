//! Given the optional C uncertainty header, when probed with C99 and C++ compilers, then the plain
//! header stays plain and the measured layouts are frozen.

#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap_or_default()
}

/// Compile one probe in a scratch folder; return the compiler's success flag and messages.
#[cfg(all(unix, not(target_env = "musl")))]
fn build(tag: &str, compiler: &str, standard: &str, source: &str, run: bool) -> Result<(), String> {
    if !tool_present::tool_present(compiler, "--version") {
        return Ok(());
    }
    let dir = std::env::temp_dir().join(format!("rm_c_abi_{}_{tag}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let ext = if compiler == "cc" { "c" } else { "cpp" };
    let src = dir.join(format!("probe.{ext}"));
    let bin = dir.join("probe");
    std::fs::write(&src, source).map_err(|e| e.to_string())?;
    let inc = root().join("capi/include");
    let out = Command::new(compiler)
        .args([standard, "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(&inc)
        .arg(&src)
        .arg("-o")
        .arg(&bin)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    if run {
        let ran = Command::new(&bin).status().map_err(|e| e.to_string())?;
        if !ran.success() {
            return Err(format!("probe exited with {ran}"));
        }
    }
    Ok(())
}

const OTHER_HEADER: &str = "#ifndef RICEMATH_MEASURED_F64_DEFINED\n\
#define RICEMATH_MEASURED_F64_DEFINED\n\
typedef struct rm_measured { double value; double std_dev; } rm_measured;\n\
typedef struct rm_measured_out { double value; double std_dev; int32_t note; } rm_measured_out;\n\
#endif\n\
#ifndef RICEMATH_MEASURED_F32_DEFINED\n\
#define RICEMATH_MEASURED_F32_DEFINED\n\
typedef struct rm_measured_f32 { float value; float std_dev; } rm_measured_f32;\n\
typedef struct rm_measured_out_f32 { float value; float std_dev; int32_t note; } rm_measured_out_f32;\n\
#endif\n";

/// Given the plain header, when read, then it has no uncertainty types and no note function.
#[test]
fn plain_header_has_no_uncertainty_names() {
    let plain = read("capi/include/ricemath_paraxial.h");
    assert_ne!(plain, "");
    for name in [
        "rm_measured",
        "RICEMATH_MEASURED",
        "note_text",
        "_uncertain",
    ] {
        assert!(!plain.contains(name), "plain header names {name}");
    }
    assert!(plain.contains("#define RM_PARAXIAL_UNKNOWN_ERROR 5\n"));
    assert!(!plain.contains("#define RM_PARAXIAL_UNKNOWN_ERROR 6"));
}

/// Given a plain-only consumer, when compiled in C99, then the measured types are absent.
#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn plain_only_consumer_sees_no_measured_type() {
    let ok = "#include \"ricemath_paraxial.h\"\nint main(void) { return 0; }\n";
    if !tool_present::tool_present("cc", "--version") {
        return;
    }
    assert_eq!(build("plain_ok", "cc", "-std=c99", ok, true), Ok(()));
    let bad =
        "#include \"ricemath_paraxial.h\"\nint main(void) { rm_measured m; (void)m; return 0; }\n";
    assert!(build("plain_bad", "cc", "-std=c99", bad, false).is_err());
}

/// Given a second header with the same guarded types, when both orders compile in C99 and C++,
/// then no definition is duplicated and a value passes between the headers.
#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn shared_measured_types_compile_in_both_orders() {
    let dir = std::env::temp_dir().join(format!("rm_c_abi_other_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let other = format!("#include <stdint.h>\n{OTHER_HEADER}");
    for (order, tag) in [(true, "a"), (false, "b")] {
        let (first, second) = if order {
            ("ricemath_paraxial_uncertain.h", "other.h")
        } else {
            ("other.h", "ricemath_paraxial_uncertain.h")
        };
        let body = format!(
            "#include <stdint.h>\n#include \"{first}\"\n#include \"{second}\"\n\
int main(void) {{ rm_measured m = {{1.5, 0.25}}; rm_measured_out o = {{m.value, m.std_dev, 0}};\n\
rm_measured_f32 f = {{1.5f, 0.25f}}; rm_measured_out_f32 g = {{f.value, f.std_dev, 0}};\n\
return (o.value == 1.5 && g.std_dev == 0.25f && o.note == 0) ? 0 : 1; }}\n"
        );
        let other_path = dir.join("other.h");
        std::fs::write(&other_path, &other).unwrap();
        // The probe includes other.h by an include folder of its own.
        for (compiler, standard) in [("cc", "-std=c99"), ("c++", "-std=c++11")] {
            let source = body.clone();
            let dir_flag = dir.display();
            let source = source.replace("\"other.h\"", &format!("\"{dir_flag}/other.h\""));
            let result = build(
                &format!("shared_{tag}_{compiler}"),
                compiler,
                standard,
                &source,
                true,
            );
            assert_eq!(result, Ok(()), "order {tag} with {compiler}");
        }
    }
}

/// Given the frozen ABI, when a C99 probe checks sizes and offsets, then all four layouts match.
#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn frozen_measured_layouts() {
    let probe = "#include <stddef.h>\n#include \"ricemath_paraxial_uncertain.h\"\n\
#define CHECK(c) typedef char check_##__LINE__[(c) ? 1 : -1]\n\
typedef char a1[offsetof(rm_measured, value) == 0 ? 1 : -1];\n\
typedef char a2[offsetof(rm_measured, std_dev) == 8 ? 1 : -1];\n\
typedef char a3[sizeof(rm_measured) == 16 ? 1 : -1];\n\
typedef char a4[offsetof(rm_measured_out, std_dev) == 8 ? 1 : -1];\n\
typedef char a5[offsetof(rm_measured_out, note) == 16 ? 1 : -1];\n\
typedef char a6[sizeof(rm_measured_out) == 24 ? 1 : -1];\n\
typedef char b1[offsetof(rm_measured_f32, std_dev) == 4 ? 1 : -1];\n\
typedef char b2[sizeof(rm_measured_f32) == 8 ? 1 : -1];\n\
typedef char b3[offsetof(rm_measured_out_f32, std_dev) == 4 ? 1 : -1];\n\
typedef char b4[offsetof(rm_measured_out_f32, note) == 8 ? 1 : -1];\n\
typedef char b5[sizeof(rm_measured_out_f32) == 12 ? 1 : -1];\n\
int main(void) { rm_measured_out o; int32_t *n = &o.note; (void)n; return 0; }\n";
    let probe = probe.replace(
        "#define CHECK(c) typedef char check_##__LINE__[(c) ? 1 : -1]\n",
        "",
    );
    assert_eq!(build("layout", "cc", "-std=c99", &probe, true), Ok(()));
}

/// Given the optional header, when read, then it documents the layout and the note requirement.
#[test]
fn header_documents_layout_and_note() {
    let text = read("capi/include/ricemath_paraxial_uncertain.h");
    assert!(text.contains("#include \"ricemath_paraxial.h\""));
    assert!(text.contains("MUST inspect note"));
    assert!(text.contains("const char *rm_paraxial_note_text(int32_t note);"));
    assert!(text.contains("RICEMATH_MEASURED_F64_DEFINED"));
    assert!(text.contains("RICEMATH_MEASURED_F32_DEFINED"));
}

/// Given the release workflow, when read, then both headers ship in the archive.
#[test]
fn archive_ships_both_headers() {
    let flow = read(".github/workflows/c-release.yml");
    assert!(flow.contains("LIB_HEADER_UNCERTAIN: ricemath_paraxial_uncertain.h"));
    assert!(flow.contains("capi/include/\"$LIB_HEADER_UNCERTAIN\""));
    assert!(flow.contains("grep -q \"include/$LIB_HEADER_UNCERTAIN\" listing.txt"));
}

/// Given the symbol collector, when read, then it reads both headers.
#[test]
fn symbol_check_reads_both_headers() {
    let support = read("tests/data/plain_support.rs");
    assert!(support.contains("ricemath_paraxial_uncertain.h"));
    assert!(support.contains("\"ricemath_paraxial.h\""));
}
