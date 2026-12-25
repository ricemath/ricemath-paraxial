//! Scenarios for the Java user page: the plain call comes first, the uncertainty section shows both
//! calls, the functions page covers the Java overloads, the page check passes, and the gate and CI
//! run the Java tests. The README examples are compiled and run by `ReadmeExampleTest` (Java),
//! which `tools/gate.sh` starts through `AllTests`.

#[cfg(unix)]
mod tool_present;

const README: &str = include_str!("../java/README.md");
const FUNCTIONS: &str = include_str!("../docs/pages/functions.md");
const PARAXIAL: &str = include_str!("../java/src/main/java/com/ricemath/paraxial/Paraxial.java");
const GATE: &str = include_str!("../tools/gate.sh");
const CI: &str = include_str!("../.github/workflows/ci.yml");
const ALL_TESTS: &str = include_str!("../java/src/test/java/com/ricemath/paraxial/AllTests.java");
const HEADING: &str = "## Numbers with an uncertainty";

fn section() -> &'static str {
    let start = README.find(HEADING).expect("the uncertainty section");
    let rest = &README[start + 1..];
    let end = rest.find("\n## ").map_or(README.len(), |e| start + 1 + e);
    &README[start..end]
}

fn camel(snake: &str) -> String {
    let mut out = String::new();
    for (i, part) in snake.split('_').enumerate() {
        if i == 0 {
            out.push_str(part);
        } else {
            out.push_str(&part[..1].to_uppercase());
            out.push_str(&part[1..]);
        }
    }
    out
}

#[test]
fn the_plain_call_comes_first() {
    let start = README.find(HEADING).expect("the uncertainty section");
    let before = &README[..start];
    assert!(before.contains("Paraxial.thinLensImage"));
    assert!(before.contains("```java"));
    for word in ["uncertain", "Measured", "std_dev"] {
        assert!(
            !before.contains(word),
            "the text before the section has {word}"
        );
    }
}

#[test]
fn plain_and_uncertain_calls_are_side_by_side() {
    let s = section();
    assert!(s.contains("Paraxial.thinLensImage(a, b)"));
    assert!(s.contains("Paraxial.thinLensImage(new Measured(a, ua), new Measured(b, ub))"));
    assert!(s.contains("Plain calls do not change"));
    for item in [
        "Measured.exact(x)",
        "warnings()",
        "isAvailable()",
        "Propagate",
        "correlation",
    ] {
        assert!(s.contains(item), "the section lacks {item}");
    }
}

#[test]
fn the_examples_use_no_third_party_package() {
    let s = section();
    let block = &s[s.find("```java\n").unwrap()..];
    let block = &block[..block[8..].find("```").unwrap() + 8];
    for line in block.lines().filter(|l| l.starts_with("import ")) {
        assert!(line.starts_with("import com.ricemath.paraxial."), "{line}");
    }
    assert!(ALL_TESTS.contains("ReadmeExampleTest"));
}

#[test]
fn the_functions_page_covers_the_scope() {
    assert!(FUNCTIONS.contains("In Java, each function in this section"));
    let mut seen = 0;
    for line in FUNCTIONS.lines() {
        let Some(name) = line
            .strip_prefix("### ")
            .and_then(|n| n.strip_suffix("_propagate"))
        else {
            continue;
        };
        let java = camel(name);
        assert!(
            README.contains(&format!("### `{java}Propagate`")),
            "{java}Propagate is not on the Java page"
        );
        assert!(
            PARAXIAL.contains(&format!("Propagated {java}(")),
            "no Measured overload {java}"
        );
        seen += 1;
    }
    assert!(seen >= 40, "only {seen} propagate entries found");
}

#[cfg(unix)]
#[test]
fn pages_keep_the_standard() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_pages.py");
    if !path.exists() {
        eprintln!("SKIPPED: tools/check_pages.py does not exist");
        return;
    }
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let out = std::process::Command::new("python3")
        .arg("-I")
        .arg(path)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn gate_and_ci_run_the_java_tests() {
    assert!(GATE.contains("com.ricemath.paraxial.AllTests"));
    assert!(GATE.contains("bash java/check.sh"));
    assert!(CI.contains("tools/gate.sh"));
    for test in ["UncertainTest", "MeasuredOverloadTest", "ReadmeExampleTest"] {
        assert!(ALL_TESTS.contains(test), "AllTests lacks {test}");
    }
}
