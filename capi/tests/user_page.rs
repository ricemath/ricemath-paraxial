//! The C user page covers the header and its examples reproduce the displayed output.
use std::{fmt::Write as _, fs, path::Path, process::Command};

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
    for line in HEADER
        .lines()
        .filter(|line| line.starts_with("int32_t rm_paraxial_"))
    {
        let name = line
            .split('(')
            .next()
            .unwrap()
            .trim_start_matches("int32_t ");
        if name.ends_with("_f32") || name == "rm_paraxial_error_kind" {
            continue;
        }
        let short = name.trim_start_matches("rm_paraxial_");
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
    }
}

/// Given every executable page block, when compiled and run, then its output matches the page.
#[test]
fn page_examples_compile_and_match() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let directory = root.join("target/capi-user-page");
    fs::create_dir_all(&directory).unwrap();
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
        blocks.next().expect("text between code and output");
        let output = blocks.next().expect("output block");
        let output = output
            .strip_prefix("text\n")
            .expect("example needs text output");
        if kind == "c program" {
            source.push_str(&code.replace(
                "int main(void)",
                &format!("static int example_{count}(void)"),
            ));
        } else {
            writeln!(
                source,
                "static int example_{count}(void) {{\n{code}\nreturn 0;\n}}"
            )
            .unwrap();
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
        writeln!(source, "if (example_{index}() != 0) return 1;").unwrap();
    }
    source.push_str("return 0;\n}\n");
    let input = directory.join("examples.c");
    let binary = directory.join("examples");
    fs::write(&input, source).unwrap();
    let dependencies = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    let compile = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root.join("capi/include"))
        .arg(&input)
        .arg(dependencies.join("libricemath_paraxial_capi.a"))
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
