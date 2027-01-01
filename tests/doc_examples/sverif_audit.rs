//! Regression checks for the remaining independent-verification documentation findings.
use std::{fs, path::Path};

#[test]
fn every_spec_has_a_route_and_property_audit() {
    // Given the specs, when reading the audit, then every spec names executable evidence.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let report = fs::read_to_string(root.join("docs/sverif/report.md")).unwrap();
    for entry in fs::read_dir(root.join("spec")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "yaml") {
            continue;
        }
        let name = path.file_stem().unwrap().to_str().unwrap();
        let prefix = format!("| `{name}` | ");
        let row = report.lines().find(|line| line.starts_with(&prefix));
        let row = row.unwrap_or_else(|| panic!("missing route audit for {name}"));
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        assert_eq!(cells.len(), 7, "spec, test target, O, X, P: {row}");
        let target = cells[2].trim_matches('`');
        let source = fs::read_to_string(root.join("tests").join(format!("{target}.rs"))).unwrap();
        for column in [3, 5] {
            assert_ne!(cells[column], "");
            for test in cells[column].split('`').skip(1).step_by(2) {
                assert!(
                    source.contains(&format!("fn {test}(")),
                    "{name}: missing {test}"
                );
            }
            assert!(cells[column].contains('`'), "{name}: name the test");
        }
        assert!(cells[4].contains("present") || cells[4].contains("unavailable"));
    }
}

#[test]
fn public_numeric_helpers_document_units_domains_and_basis() {
    // Given helper rustdoc, when inspected, then numerical domains and API basis are explicit.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for (path, phrases) in [
        (
            "src/float.rs",
            &[
                "API-contract basis",
                "Units:",
                "Domain:",
                "negative input",
                "[-1, 1]",
                "Overflow",
            ][..],
        ),
        (
            "src/lib.rs",
            &[
                "Units: unitless package metadata",
                "Domain: the package's semantic-version string",
            ][..],
        ),
        (
            "src/error.rs",
            &["API-contract basis", "Units:", "Domain:", "arithmetic"][..],
        ),
        (
            "src/offset_rectangles.rs",
            &[
                "API-contract basis",
                "Units:",
                "Domain:",
                "finite coordinates",
            ][..],
        ),
    ] {
        let text = fs::read_to_string(root.join(path)).unwrap();
        for phrase in phrases {
            assert!(text.contains(phrase), "{path}: missing {phrase}");
        }
        assert!(
            !text.contains("exact also for small"),
            "{path}: small arguments do not make libm results exact"
        );
    }
}
