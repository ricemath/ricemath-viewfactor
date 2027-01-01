//! Regression tests for the gate: JavaScript lint coverage and the Python package version.
#![cfg(unix)]

use std::process::Command;

mod tool_present;
use tool_present::tool_present;

fn javascript_step(setup: &str) -> std::process::Output {
    let gate = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh"),
    )
    .unwrap();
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
    if !tool_present("bash", "--version") {
        return;
    }
    // Given no JavaScript files, when the gate step runs, then it explains the skip.
    let output = javascript_step("find() { return 0; }");
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("No input: no JavaScript files"));
}

#[test]
fn javascript_lint_requires_node() {
    if !tool_present("bash", "--version") {
        return;
    }
    // Given a JavaScript file without Node, when lint runs, then the step fails.
    let output = javascript_step(
        "find() { case \"$*\" in wasm\\ js\\ tools*) echo probe.js;; esac; }\n\
         node() { echo \"node: command not found\" >&2; return 127; }",
    );
    assert_eq!(output.status.code(), Some(127), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("node: command not found"));
    assert!(!String::from_utf8_lossy(&output.stdout).contains("SKIPPED"));
}

/// True when `python3` runs. The tests of the gate tools skip with a reason when it does not.
fn python_available() -> bool {
    tool_present("bash", "--version") && tool_present("python3", "--version")
}

fn python_version_step(name: &str, python_version: &str) -> std::process::Output {
    let gate = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh"),
    )
    .unwrap();
    let section = gate
        .split("step \"Python version equals the crate version\"")
        .nth(1)
        .unwrap()
        .split("step \"release files")
        .next()
        .unwrap();
    let dir = std::env::temp_dir().join(format!("rm-vf-gate-{name}-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("python")).unwrap();
    std::fs::write(dir.join("Cargo.toml"), "[package]\nversion = \"1.2.3\"\n").unwrap();
    std::fs::write(
        dir.join("python/pyproject.toml"),
        format!("[project]\nversion = \"{python_version}\"\n"),
    )
    .unwrap();
    let output = Command::new("bash")
        .args(["-c", &format!("set -euo pipefail\n{section}")])
        .current_dir(&dir)
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    output
}

#[test]
fn python_version_check_accepts_the_crate_version() {
    // Given equal versions, when the gate step runs, then it passes.
    if !python_available() {
        return;
    }
    let output = python_version_step("equal", "1.2.3");
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn python_version_check_rejects_another_version() {
    // Given a Python version unlike the crate version, when the gate step runs, then it fails.
    if !python_available() {
        return;
    }
    let output = python_version_step("differs", "1.2.4");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("version 1.2.4 differs"));
}
