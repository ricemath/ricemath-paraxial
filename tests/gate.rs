//! Given lint results, the gate stops on either fault and continues only after both pass.

#[cfg(test)]
mod common;
#[cfg(unix)]
mod tool_present;

#[cfg(unix)]
use std::process::{Command, Output};
#[cfg(unix)]
use tool_present::tool_present;

#[cfg(unix)]
fn lint_step_output(lint_status: u8, self_test_status: u8) -> Output {
    let gate = include_str!("../tools/gate.sh");
    let lint_step = gate
        .split_once("step \"lint standard v1\"")
        .unwrap()
        .1
        .split_once("step \"C lint v1\"")
        .unwrap()
        .0;
    // Execute the real gate commands; replace Python with deterministic exit statuses.
    let script = format!(
        r#"set -euo pipefail
python3() {{
    if [ "${{3-}}" = "--self-test" ]; then
        printf 'self-test\n'
        return {self_test_status}
    fi
    printf 'lint\n'
    return {lint_status}
}}
{lint_step}
printf 'continued\n'
"#
    );
    Command::new("bash")
        .args(["-c", &script])
        .output()
        .expect("run the gate lint step")
}

#[cfg(unix)]
#[test]
fn lint_fault_stops_before_self_test_and_later_steps() {
    if !tool_present("bash", "--version") {
        return;
    }
    // Given a lint fault, when the gate lint step runs, then it exits before further checks.
    let output = lint_step_output(17, 0);
    assert_eq!(output.status.code(), Some(17));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "lint\n");
}

#[cfg(unix)]
#[test]
fn self_test_fault_stops_before_later_steps() {
    if !tool_present("bash", "--version") {
        return;
    }
    // Given a self-test fault, when the lint check passes, then the gate preserves the fault.
    let output = lint_step_output(0, 19);
    assert_eq!(output.status.code(), Some(19));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "lint\nself-test\n");
}

#[cfg(unix)]
#[test]
fn clean_lint_and_self_test_allow_later_steps() {
    if !tool_present("bash", "--version") {
        return;
    }
    // Given two passing checks, when the lint step runs, then both run and the gate continues.
    let output = lint_step_output(0, 0);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "lint\nself-test\ncontinued\n"
    );
}

#[cfg(unix)]
fn javascript_step_output(files: &str, node_installed: bool, node_status: u8) -> Output {
    let gate = include_str!("../tools/gate.sh");
    let prerequisites = gate
        .split_once("fail()")
        .unwrap()
        .1
        .split_once("for tool in")
        .unwrap()
        .0;
    let javascript_step = gate
        .split_once("step \"JavaScript lint v1\"")
        .unwrap()
        .1
        .split_once("step \"Python lint v1\"")
        .unwrap()
        .0;
    // Run the real prerequisite and step with deterministic tool and file discovery.
    let script = format!(
        r#"set -euo pipefail
find() {{
    if [ "$1" = wasm ]; then printf '%s' '{files}'; fi
}}
command() {{ {node_installed}; }}
fail(){prerequisites}
require_tool node
node() {{ printf 'checked: %s\n' "$2"; return {node_status}; }}
{javascript_step}
printf 'continued\n'
"#
    );
    Command::new("bash")
        .args(["-c", &script])
        .output()
        .expect("run the gate JavaScript step")
}

#[cfg(unix)]
#[test]
fn javascript_without_files_reports_skip() {
    if !tool_present("bash", "--version") {
        return;
    }
    // Given no JavaScript files, when lint runs, then it explains the skip and continues.
    let output = javascript_step_output("", true, 0);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "SKIPPED: no JavaScript files\ncontinued\n"
    );
}

#[cfg(unix)]
#[test]
fn javascript_without_node_reports_required_tool_failure() {
    if !tool_present("bash", "--version") {
        return;
    }
    // Given files but no Node, when prerequisites run, then the gate fails before lint.
    let output = javascript_step_output("tools/example.js", false, 0);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "gate: ERROR: required tool node is not installed\n"
    );
}

#[cfg(unix)]
#[test]
fn javascript_fault_stops_later_steps() {
    if !tool_present("bash", "--version") {
        return;
    }
    // Given a syntax fault, when Node checks a file, then the gate preserves its exit status.
    let output = javascript_step_output("tools/example.js", true, 23);
    assert_eq!(output.status.code(), Some(23));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "checked: tools/example.js\n"
    );
}

#[cfg(unix)]
#[test]
fn javascript_checks_every_discovered_file() {
    if !tool_present("bash", "--version") {
        return;
    }
    // Given valid files, when lint runs, then Node checks each before the gate continues.
    let output = javascript_step_output("tools/first.js\ntools/second.mjs", true, 0);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "checked: tools/first.js\nchecked: tools/second.mjs\ncontinued\n"
    );
}
