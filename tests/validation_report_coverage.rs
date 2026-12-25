//! Every function with a section in `docs/pages/functions.md` is in `docs/validation-report.json`
//! or in `NOT_IN_REPORT` with a reason. A name in both places is an error.

/// Documented functions that have no reference rows, with the reason. A page must not say that
/// these are checked against reference values.
const NOT_IN_REPORT: [(&str, &str); 4] = [
    (
        "concentric_spheres_batch",
        "batch form; tested against the scalar function, no reference rows",
    ),
    (
        "reciprocity_batch",
        "batch form; tested against the scalar function, no reference rows",
    ),
    (
        "two_surface_exchange_batch",
        "batch form; tested against the scalar function, no reference rows",
    ),
    (
        "batch_kernel",
        "reports the code path of the batch functions; it has no numeric result",
    ),
];

fn root(path: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn documented() -> Vec<String> {
    root("docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|n| n.trim().to_string())
        .collect()
}

fn reported() -> std::collections::BTreeSet<String> {
    root("docs/validation-report.json")
        .lines()
        .filter_map(|l| l.split("\"function\": \"").nth(1))
        .map(|r| r.split('"').next().unwrap().to_string())
        .collect()
}

/// Given the pages and the report, each documented function is in exactly one of the two places.
#[test]
fn every_documented_function_is_reported_or_listed() {
    let report = reported();
    let docs = documented();
    assert!(docs.len() >= 30, "found only {} sections", docs.len());
    for name in &docs {
        let listed = NOT_IN_REPORT.iter().any(|(n, _)| n == name);
        assert!(
            report.contains(name) || listed,
            "{name}: documented, but not in the report and not in NOT_IN_REPORT"
        );
    }
}

/// A function in both places, or a list entry with no reason or no section, is an error.
#[test]
fn not_in_report_is_consistent() {
    let report = reported();
    let docs = documented();
    for (name, reason) in NOT_IN_REPORT {
        assert!(!reason.trim().is_empty(), "{name}: no reason");
        assert!(
            !report.contains(name),
            "{name}: in the report and in NOT_IN_REPORT"
        );
        assert!(
            docs.iter().any(|d| d == name),
            "{name}: no section in functions.md"
        );
    }
}

/// The report has 30 functions for `f64`; the pages that give a number must say this one.
#[test]
fn report_function_count_is_stable() {
    assert_eq!(reported().len(), 30);
}
