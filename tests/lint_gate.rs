//! Regression tests for optional JavaScript lint coverage in the gate.

use std::process::Command;

fn javascript_step(setup: &str) -> std::process::Output {
    let gate = include_str!("../tools/gate.sh");
    let section = gate
        .split("step \"JavaScript lint v1\"")
        .nth(1)
        .unwrap()
        .split("step \"Python lint v1\"")
        .next()
        .unwrap();
    Command::new("bash")
        .args(["-c", &format!("set -euo pipefail\n{setup}\n{section}")])
        .output()
        .unwrap()
}

#[test]
fn javascript_lint_reports_absent_files() {
    // Given no JavaScript files, when the gate step runs, then it explains the skip.
    let output = javascript_step("find() { return 0; }");
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("SKIPPED: no JavaScript files"));
}

#[test]
fn javascript_lint_skips_missing_node() {
    // Given a JavaScript file without Node, when lint runs, then the optional step succeeds.
    let output = javascript_step(
        "find() { case \"$*\" in wasm\\ js\\ tools*) echo probe.js;; esac; }\n\
         have() { echo \"SKIPPED: $1 is not installed\"; return 1; }",
    );
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("SKIPPED: node is not installed"));
}
