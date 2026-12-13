//! The C user page covers the header and its examples reproduce the displayed output.
use core::fmt::Write as _;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const PAGE: &str = include_str!("../../docs/c-api.md");
const HEADER: &str = include_str!("../include/ricemath_paraxial.h");

/// Given the C page, when read, then its user sections precede technical notes.
#[test]
fn user_sections_and_function_contracts() {
    let mut previous = 0;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Release notes",
        "## Help",
        "## Technical notes",
    ] {
        let at = PAGE
            .find(heading)
            .unwrap_or_else(|| panic!("missing {heading}"));
        assert!(at > previous, "out of order: {heading}");
        previous = at;
    }
    assert!(PAGE.ends_with("<!-- user-page -->\n"));
    for line in HEADER.lines().filter(|line| {
        line.starts_with("int32_t rm_paraxial_") || line.starts_with("const char *rm_paraxial_")
    }) {
        let name = line
            .split('(')
            .next()
            .unwrap()
            .trim_start_matches("int32_t ")
            .trim_start_matches("const char *");
        let short = name
            .trim_start_matches("rm_paraxial_")
            .trim_end_matches("_f32");
        let heading = format!("### {short}\n");
        let section = PAGE
            .split_once(&heading)
            .unwrap_or_else(|| panic!("missing {heading}"))
            .1
            .split("\n### ")
            .next()
            .unwrap();
        for label in [
            "In plain words",
            "Call",
            "Inputs",
            "Result",
            "Errors",
            "Example",
            "Method",
        ] {
            assert!(
                section.contains(&format!("**{label}:**")),
                "{short}: {label}"
            );
        }
        assert!(section.contains(line), "declaration differs: {short}");
        assert!(
            section.contains("```c example\n"),
            "no runnable example: {short}"
        );
        assert!(section.contains(&format!("{name}(")), "no call: {name}");
    }
}

/// Given every executable page block, when compiled and run, then its output matches the page.
#[test]
fn page_examples_compile_and_match() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let directory = root.join(format!("target/capi-user-page-{}", std::process::id()));
    fs::create_dir_all(&directory).unwrap();
    let (source, expected) = example_source().unwrap();
    let input = directory.join("examples.c");
    let binary = directory.join("examples");
    fs::write(&input, source).unwrap();
    let archive = static_library().unwrap();
    let compile = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root.join("capi/include"))
        .arg(&input)
        .arg(archive)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&binary)
        .output()
        .unwrap();
    assert!(
        compile.status.success(),
        "{}",
        String::from_utf8_lossy(&compile.stderr)
    );
    let run = Command::new(binary).output().unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(String::from_utf8(run.stdout).unwrap(), expected);
}

fn static_library() -> Result<PathBuf, Box<dyn core::error::Error>> {
    let executable = std::env::current_exe()?;
    let profile = executable
        .ancestors()
        .find(|path| {
            matches!(
                path.file_name().and_then(|n| n.to_str()),
                Some("debug" | "release")
            )
        })
        .ok_or("test executable is outside a Cargo profile")?;
    let mut folders = vec![profile.to_path_buf()];
    let mut archive = None;
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder)? {
            let path = entry?.path();
            if path
                .file_name()
                .is_some_and(|name| name == "libricemath_paraxial_capi.a")
            {
                archive = Some(path);
                break;
            }
            if path.is_dir() {
                folders.push(path);
            }
        }
        if archive.is_some() {
            break;
        }
    }
    archive.ok_or_else(|| "cargo did not build the C static library alongside the test".into())
}

fn example_source() -> Result<(String, String), Box<dyn core::error::Error>> {
    let mut source = String::from(
        "#include <stdio.h>\n#include <inttypes.h>\n#include \"ricemath_paraxial.h\"\n",
    );
    let mut expected = String::new();
    let mut count = 0;
    let mut blocks = PAGE.split("```");
    while let Some(block) = blocks.next() {
        let Some((kind, code)) = block.split_once('\n') else {
            continue;
        };
        if !["c example", "c program"].contains(&kind) {
            continue;
        }
        blocks.next().ok_or("text between code and output")?;
        let output = blocks.next().ok_or("output block")?;
        let output = output
            .strip_prefix("text\n")
            .ok_or("example needs text output")?;
        if kind == "c program" {
            source.push_str(&code.replace(
                "int main(void)",
                &format!("static int example_{count}(void)"),
            ));
        } else {
            writeln!(
                source,
                "static int example_{count}(void) {{\n{code}\nreturn 0;\n}}"
            )?;
        }
        expected.push_str(output);
        count += 1;
    }
    assert!(
        count >= 52,
        "each function and both quick starts need executable examples"
    );
    source.push_str("int main(void) {\n");
    for index in 0..count {
        writeln!(source, "if (example_{index}() != 0) return 1;")?;
    }
    source.push_str("return 0;\n}\n");
    Ok((source, expected))
}

/// Given the C page, when followed, then navigation and install instructions stand alone.
#[test]
fn navigation_and_install_are_standalone() {
    assert_eq!(PAGE.lines().next(), Some("# ricemath-paraxial, for C"));
    assert!(PAGE.lines().nth(2).unwrap().starts_with("**Languages:** "));
    let install = PAGE
        .split_once("## Install\n")
        .unwrap()
        .1
        .split("## Quick start")
        .next()
        .unwrap();
    for required in [
        "Rust 1.85",
        "C99",
        "C++",
        "Linux",
        "cargo build --release -p ricemath-paraxial-capi",
        "#include",
        "cc -std=c99",
    ] {
        assert!(
            install.contains(required),
            "missing install detail: {required}"
        );
    }
    for link in PAGE.split("](").skip(1) {
        let target = link.split(')').next().unwrap();
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "relative or invalid link: {target}"
        );
        if let Some(anchor) = target.strip_prefix('#') {
            assert!(
                PAGE.lines().any(|line| line
                    .strip_prefix("## ")
                    .or_else(|| line.strip_prefix("### "))
                    .is_some_and(|heading| heading.to_lowercase().replace(' ', "-") == anchor)),
                "missing anchor: {target}"
            );
        }
    }
}
