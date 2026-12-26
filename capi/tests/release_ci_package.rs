//! Offline check: release-ci.yml tests the core crate from the unpacked package.
#![cfg(test)]
use std::{fs, path::PathBuf};

fn read(relative: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(relative);
    fs::read_to_string(&path).unwrap_or_default()
}

/// The text of one job: from its `  name:` line to the next blank line before a job key.
fn job<'a>(workflow: &'a str, name: &str) -> &'a str {
    let start = workflow.find(&format!("\n  {name}:\n")).unwrap_or(0);
    let rest = &workflow[start..];
    rest.get(1..)
        .and_then(|tail| tail.find("\n\n  ").map(|i| &rest[..=i + 1]))
        .unwrap_or(rest)
}

#[test]
fn every_job_tests_the_unpacked_package() {
    let workflow = read(".github/workflows/release-ci.yml");
    assert!(!workflow.is_empty(), "release-ci.yml is missing");
    for name in ["native", "musl", "emulated"] {
        let text = job(&workflow, name);
        assert!(
            text.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}: package step"
        );
        assert!(
            text.contains("LIB_CORE_PATCH"),
            "{name}: patch of the core crate"
        );
        assert!(
            text.contains("exactly one .crate file"),
            "{name}: one .crate file check"
        );
        assert!(
            text.contains("vendor/generated/num-core"),
            "{name}: copy of the core"
        );
        assert!(text.contains("--release"), "{name}: release test");
    }
}

#[test]
fn native_and_alpine_keep_function_tests_of_the_other_crates() {
    let workflow = read(".github/workflows/release-ci.yml");
    assert_eq!(
        workflow
            .matches("cargo test --release --locked --workspace --exclude \"$LIB_CRATE\"")
            .count(),
        2
    );
}

#[test]
fn windows_path_and_emulated_config() {
    let workflow = read(".github/workflows/release-ci.yml");
    assert!(workflow.contains("cygpath -u"));
    assert!(workflow.contains("${CARGO_TARGET_DIR:-target}"));
    assert!(workflow.contains("CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml"));
    assert!(workflow.contains("cross test --release --target ${{ matrix.target }}"));
    let cross = read(".github/cross.toml");
    for target in [
        "i686-unknown-linux-gnu",
        "armv7-unknown-linux-gnueabihf",
        "s390x-unknown-linux-gnu",
        "riscv64gc-unknown-linux-gnu",
        "powerpc64le-unknown-linux-gnu",
    ] {
        assert!(cross.contains(&format!("[target.{target}]")), "{target}");
        assert!(workflow.contains(&format!("- {target}")), "{target}");
    }
    assert_eq!(cross.matches("runner = \"native\"").count(), 2);
}
