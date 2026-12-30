//! User pages for uncertain numbers (`tests/features/docs_uncertainty.feature`).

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
const PAGES: [&str; 3] = ["python/README.md", "docs/python.md", "r/README.md"];

fn section(text: &str) -> &str {
    let at = text.find(HEADING).expect("uncertainty section");
    text[at + HEADING.len()..].split("\n## ").next().unwrap()
}

#[test]
fn plain_call_comes_first() {
    for page in PAGES {
        let text = read(page);
        assert_eq!(text.matches(HEADING).count(), 1, "{page}: one section");
        let before = text[..text.find(HEADING).unwrap()].to_lowercase();
        assert!(
            !before.contains("uncertain"),
            "{page}: word before the section"
        );
        assert!(
            !before.contains("std_dev"),
            "{page}: std_dev before the section"
        );
    }
}

#[test]
fn section_shows_both_calls() {
    for page in PAGES {
        let text = read(page);
        let sec = section(&text);
        assert!(sec.contains("side by side"), "{page}");
        assert!(
            sec.contains("cylinder_end_to_end(1.0, 2.5)"),
            "{page}: plain call"
        );
        assert!(
            sec.contains("cylinder_end_to_end(1.0, h)"),
            "{page}: uncertain call"
        );
        assert!(
            sec.contains("plain call does not change") || sec.contains("Plain calls do not change"),
            "{page}: sentence"
        );
    }
}

#[test]
fn scope_and_changelog_match() {
    let scope = read("docs/uncertainty-scope.md");
    let pages = read("docs/pages/functions.md");
    assert!(scope.contains("Python and R"));
    assert!(pages.contains("## Uncertain numbers (Python)"));
    assert!(pages.contains("## Uncertain numbers (R)"));
    let r = read("r/R/viewfactor.R");
    let key = ".vf_uncertain(\"";
    let mut count = 0;
    for line in r.lines().filter(|l| l.contains(key)) {
        let name = line.split(key).nth(1).unwrap().split('"').next().unwrap();
        assert!(
            scope.contains(name),
            "{name} missing from docs/uncertainty-scope.md"
        );
        count += 1;
    }
    assert!(count > 0);
    let log = joined("CHANGELOG.md");
    assert!(log.contains("## Python (unreleased)") && log.contains("## R (unreleased)"));
}
