//! Given lint results, the gate stops on either fault and continues only after both pass.

#[cfg(test)]
mod common;

use std::process::{Command, Output};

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

#[test]
fn lint_fault_stops_before_self_test_and_later_steps() {
    // Given a lint fault, when the gate lint step runs, then it exits before further checks.
    let output = lint_step_output(17, 0);
    assert_eq!(output.status.code(), Some(17));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "lint\n");
}

#[test]
fn self_test_fault_stops_before_later_steps() {
    // Given a self-test fault, when the lint check passes, then the gate preserves the fault.
    let output = lint_step_output(0, 19);
    assert_eq!(output.status.code(), Some(19));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "lint\nself-test\n");
}

#[test]
fn clean_lint_and_self_test_allow_later_steps() {
    // Given two passing checks, when the lint step runs, then both run and the gate continues.
    let output = lint_step_output(0, 0);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "lint\nself-test\ncontinued\n"
    );
}
