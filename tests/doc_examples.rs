//! Executable README examples and documentation acceptance checks.

use std::{fs, path::Path};

#[test]
fn readme_quick_start_block_1() {
    use ricemath_viewfactor::{parallel_rectangles, reciprocity, summation_remainder};

    // Two directly opposed unit squares, one unit apart.
    let f12 = parallel_rectangles(1.0_f64, 1.0, 1.0).unwrap();
    let f21 = reciprocity(f12, 1.0, 1.0).unwrap();
    assert_eq!(f12, f21);
    // In a cube, the four adjacent faces share the remaining view factor.
    let side = summation_remainder(&[f12]).unwrap() / 4.0;
    assert!(side > 0.0);
    assert!((f12 + 4.0 * side - 1.0).abs() <= f64::EPSILON);
}

// Given the README, when its examples change, then each Rust block must match a tested body.
#[test]
fn readme_rust_blocks_match_test_bodies() {
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs");
    let blocks: Vec<_> = readme.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), 1);
    for block in blocks {
        let body = block.split("```").next().unwrap();
        let indented: String = body
            .lines()
            .map(|line| {
                if line.is_empty() {
                    "\n".to_owned()
                } else {
                    format!("    {line}\n")
                }
            })
            .collect();
        assert!(
            tests.contains(&indented),
            "README block must be copied verbatim"
        );
    }
}

// Given root exports, when the README is read, then each function has one table row with units.
#[test]
fn readme_indexes_root_functions_and_orders_sections() {
    let readme = include_str!("../README.md");
    let mut remaining = readme;
    for heading in [
        "# ricemath-viewfactor",
        "## What you can compute",
        "## Install and compute rectangle view factors",
        "## Functions",
        "## Handle errors and choose float types",
        "## Check accuracy and validation",
        "## Citations and licence",
    ] {
        remaining = remaining.split_once(heading).unwrap().1;
    }
    let exports = include_str!("../src/lib.rs");
    let mut count = 0;
    for export in exports.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap();
        if let Some((_, names)) = declaration.split_once('{') {
            for name in names.trim_end_matches('}').split(',').map(str::trim) {
                if name.is_empty() || name == "Rect" {
                    continue;
                }
                let prefix = format!("| `{name}` |");
                let rows: Vec<_> = readme
                    .lines()
                    .filter(|line| line.starts_with(&prefix))
                    .collect();
                assert_eq!(rows.len(), 1, "index row for {name}");
                assert!(rows.iter().all(|row| row.contains("dimensionless")));
                count += 1;
            }
        }
    }
    assert!(count > 0);
}

// Given package metadata, when read by a registry or host, then search fields stay within limits.
#[test]
fn metadata_search_fields_have_valid_sizes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let package = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    let metadata = fs::read_to_string(root.join("docs/metadata.toml")).unwrap();
    for (text, limit) in [(&package, 200), (&metadata, 350)] {
        let description = text
            .lines()
            .find(|line| line.starts_with("description = "))
            .unwrap();
        let value = description.split('"').nth(1).unwrap();
        assert!(!value.is_empty() && value.chars().count() <= limit);
    }
    for (text, key, min, max) in [
        (&package, "keywords", 1, 5),
        (&metadata, "topics", 1, 20),
        (&metadata, "search_phrases", 10, 20),
    ] {
        let values = text.split_once(&format!("{key} = [")).unwrap().1;
        let values = values.split(']').next().unwrap();
        let count = values.matches('"').count() / 2;
        assert!((min..=max).contains(&count), "{key}: {count}");
    }
}
