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

/// Returns the text of the section that starts at the heading and ends at the next `## ` heading.
fn section(heading: &str) -> &str {
    let start = heading_offset(heading).unwrap_or_else(|| panic!("missing {heading}"));
    let text = &README[start + heading.len()..];
    text.split("\n## ").next().expect("split gives one part")
}

// Given the README, when its first line is read, then it is the crate name heading.
#[test]
fn first_line_is_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-viewfactor"));
}

// Given the README, when its start is read, then the Languages line and a plain description
// of the library come before Install.
#[test]
fn languages_line_and_description_come_before_install() {
    let mut paragraphs = README.split("\n\n");
    paragraphs.next().expect("title");
    let languages = paragraphs.next().expect("Languages line");
    assert!(
        languages.starts_with("**Languages:** [Rust]("),
        "{languages}"
    );
    let intro = paragraphs.next().expect("description");
    assert!(!intro.starts_with('#'), "the description is not a heading");
    assert!(intro.contains("view factor"), "{intro}");
    let install = heading_offset("## Install").expect("## Install");
    assert!(README.find(intro).unwrap() < install);
}

// Given the README, when the headings are read, then they come in the planned order.
#[test]
fn main_headings_are_in_order() {
    let mut previous = 0;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let at = heading_offset(heading).unwrap_or_else(|| panic!("missing {heading}"));
        assert!(at > previous, "{heading} is out of order");
        previous = at;
    }
    assert!(
        heading_offset("## Other languages").is_none(),
        "the Languages line replaces the Other languages section"
    );
}

// Given the Install section, when it is read, then it has the command, the versions and the import.
#[test]
fn install_section_has_command_versions_and_import() {
    let text = section("## Install");
    assert!(text.contains("cargo add ricemath-viewfactor"), "{text}");
    assert!(text.contains("Rust version: 1.85"), "{text}");
    assert!(text.contains("Platforms:"), "{text}");
    assert!(text.contains("use ricemath_viewfactor::"), "{text}");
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
        "not yet published",
    ] {
        assert!(!README.contains(text), "README must not contain {text:?}");
    }
}

// Given the Sources section, when it is read, then it does not say that a source was read.
#[test]
fn sources_section_claims_no_reading() {
    let text = section("## Sources");
    assert!(text.contains("PROVENANCE.md"), "{text}");
    assert!(!text.contains("read: direct"), "{text}");
    assert!(!text.contains("was read"), "{text}");
}

// Given the Release notes, when they are read, then each release has a date and the full
// changelog is linked.
#[test]
fn release_notes_have_dates_and_a_changelog_link() {
    let text = section("## Release notes");
    assert!(text.contains("**0.1.2** (2026-12-14)"), "{text}");
    assert!(text.find("0.1.2").unwrap() < text.find("0.1.1").unwrap());
    assert!(text.contains("**0.1.1** (2026-12-08)"), "{text}");
    assert!(text.contains("**0.1.0** (2026-12-08)"), "{text}");
    assert!(text.find("0.1.1").unwrap() < text.find("0.1.0").unwrap());
    assert!(text.contains("/CHANGELOG.md)"), "{text}");
}

// Given the README, when its end is read, then it has the Help link and the footer.
#[test]
fn help_section_and_footer_close_the_page() {
    assert!(section("## Help").contains("/issues"));
    assert!(README.ends_with("<!-- user-page -->\n"));
    for text in [
        "justanyone.com",
        "Copyright (c) 2026",
        "MIT licence",
        "Apache Licence",
    ] {
        assert!(README.contains(text), "footer needs {text:?}");
    }
}
