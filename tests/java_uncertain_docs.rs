//! Java pages for uncertain numbers. The README examples are compiled and run by
//! `java/src/test/java/DocsExampleTest.java` in `tools/gate.sh`.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{}", env!("CARGO_MANIFEST_DIR"), path)).expect("page exists")
}

/// A joined file: its text comes from `tools/parts.py`, because a fresh clone has only the parts.
fn joined(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs");
    assert!(out.status.success(), "parts.py --show {name} failed");
    String::from_utf8(out.stdout).expect("utf-8 text")
}

const HEADING: &str = "## Numbers with an uncertainty";

fn section(text: &str) -> &str {
    let at = text.find(HEADING).expect("uncertainty section");
    text[at + HEADING.len()..].split("\n## ").next().unwrap()
}

#[test]
fn plain_call_comes_first() {
    // Given java/README.md, when read in order, then no text before the section names uncertainty.
    let text = read("java/README.md");
    assert_eq!(text.matches(HEADING).count(), 1);
    let at = text.find(HEADING).unwrap();
    let before = &text[..at];
    assert!(before.contains("ViewFactor.parallelRectangles(1.0, 1.0, 1.0)"));
    let lower = before.to_lowercase();
    assert!(!lower.contains("uncertain"));
    assert!(!lower.contains("std_dev") && !before.contains("stdDev"));
    assert!(!before.contains("Measured"));
}

#[test]
fn two_calls_side_by_side() {
    // Given the section, when read, then it has both calls and the sentence.
    let text = read("java/README.md");
    let sec = section(&text);
    assert!(sec.contains("ViewFactor.parallelRectangles(1.0, 1.0, 1.0)"));
    assert!(sec.contains("new Measured(1.0, 0.01)"));
    assert!(sec.contains("Plain calls do not change"));
    for word in [
        "Measured.exact(x)",
        "warnings()",
        "isAvailable()",
        "Propagate",
        "correlation matrix",
        "difference of temperature",
    ] {
        assert!(sec.contains(word), "{word}");
    }
}

#[test]
fn function_page_and_changelog() {
    // Given the function page, then the Java section links the README that shows the plain call first.
    let pages = read("docs/pages/functions.md");
    let at = pages
        .find("## Uncertain numbers (Java)")
        .expect("Java section");
    assert!(pages[at..].contains("shows the plain call first"));
    assert!(joined("CHANGELOG.md").contains("## Java (unreleased)"));
    assert!(read("tools/gate.sh").contains("DocsExampleTest"));
}
