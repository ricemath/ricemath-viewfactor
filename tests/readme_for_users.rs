//! Checks that README.md, the crates.io page, is written for users of the crate.

const README: &str = include_str!("../README.md");

/// Returns the byte offset of a heading line that is exactly `heading`.
fn heading_offset(heading: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == heading {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

// Given the README, when its first line is read, then it is the crate name heading.
#[test]
fn first_line_is_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-viewfactor"));
}

// Given the README, when the first paragraph is read, then it describes what the crate calculates.
#[test]
fn introduction_describes_the_crate() {
    let intro = README
        .split("\n\n")
        .nth(1)
        .expect("an introduction paragraph must follow the title");
    assert!(
        !intro.starts_with('#'),
        "the introduction must not be a heading"
    );
    assert!(intro.contains("view factor"), "{intro}");
}

// Given the README, when the headings are read, then Install, Example and Citations come in order.
#[test]
fn main_headings_are_in_order() {
    let install = heading_offset("## Install").expect("## Install");
    let example = heading_offset("## Example").expect("## Example");
    let citations = heading_offset("## Citations and licence").expect("## Citations and licence");
    assert!(install < example, "Install must come before Example");
    assert!(example < citations, "Example must come before Citations");
    if let Some(other) = heading_offset("## Other languages") {
        assert!(example < other, "Other languages must come after Example");
    }
}

// Given the Install section, when it is read, then it has the cargo add command.
#[test]
fn install_section_has_cargo_add() {
    let install = heading_offset("## Install").expect("## Install");
    let example = heading_offset("## Example").expect("## Example");
    let section = &README[install..example];
    assert!(
        section.contains("cargo add ricemath-viewfactor"),
        "{section}"
    );
}

// Given the README, when it is searched, then no repository-work text occurs.
#[test]
fn no_repository_work_text() {
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README must not contain {text:?}");
    }
}

// Given the Other languages section, when it is read, then each language has a status and a link.
#[test]
fn each_language_has_status_and_link() {
    let other = heading_offset("## Other languages").expect("## Other languages");
    let section = &README[other..];
    let section = section
        .split("\n## ")
        .next()
        .expect("split gives at least one part");
    let mut previous = 0;
    for (header, document) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let start = section
            .find(&format!("\n{header}\n"))
            .unwrap_or_else(|| panic!("missing {header}"));
        assert!(start >= previous, "{header} is out of order");
        previous = start;
        let body = section[start + header.len() + 2..]
            .split("\n### ")
            .next()
            .expect("split gives at least one part");
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{header} needs a status"
        );
        assert!(
            body.contains(&format!("]({document})")),
            "{header} needs a link to {document}"
        );
    }
}
