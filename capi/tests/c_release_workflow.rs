//! Offline checks for C archive release permissions, targets, and documentation.
use std::{fs, path::PathBuf};

const RELEASE_GUARD: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn read(relative: &str) -> std::io::Result<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(relative);
    fs::read_to_string(path)
}

fn actions_pinned(workflow: &str) -> bool {
    let actions: Vec<_> = workflow
        .lines()
        .filter_map(|line| {
            line.trim()
                .strip_prefix("- uses:")
                .or_else(|| line.trim().strip_prefix("uses:"))
        })
        .collect();
    !actions.is_empty()
        && actions.iter().all(|action| {
            action
                .split_whitespace()
                .next()
                .and_then(|value| value.split_once('@'))
                .is_some_and(|(_, sha)| {
                    sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit())
                })
        })
}

fn release_guarded(workflow: &str) -> bool {
    let Some((build, release)) = workflow.split_once("\n  release:\n") else {
        return false;
    };
    let guards: Vec<_> = release
        .lines()
        .filter(|line| line.starts_with("    if:"))
        .collect();
    guards == [RELEASE_GUARD]
        && !build.contains("gh release")
        && release.contains("    needs: build\n")
        && release.contains("      contents: write\n")
}

#[test]
fn tag_builds_have_pinned_actions_targets_and_checksums() -> Result<(), Box<dyn core::error::Error>>
{
    let workflow = read(".github/workflows/c-release.yml")?;
    assert!(workflow.contains("on:\n  push:\n    tags: ['v*', 'c-v*']\n  workflow_dispatch:\n"));
    assert!(workflow.contains("permissions:\n  contents: read\n"));
    assert!(workflow.contains("      fail-fast: false\n"));
    assert!(actions_pinned(&workflow));
    for target in TARGETS {
        assert!(
            workflow.contains(&format!("target: {target}\n")),
            "missing {target}"
        );
    }
    for required in [
        "SHA256SUMS.txt",
        "sha256sum -c",
        "sha256sum *.tar.gz *.zip",
        "gh release view",
        "gh release create",
        "gh release upload",
        "--clobber",
        "secrets.GITHUB_TOKEN",
        "capi/Cargo.toml",
        "Cargo.toml",
        "--locked --release --target",
        "ricemath_viewfactor.h",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "NOTICE",
        "smoke",
        ".tar.gz",
        ".zip",
    ] {
        assert!(workflow.contains(required), "missing {required}");
    }
    assert!(release_guarded(&workflow));
    Ok(())
}

#[test]
fn manual_release_and_removed_action_pins_are_rejected() -> Result<(), Box<dyn core::error::Error>>
{
    let workflow = read(".github/workflows/c-release.yml")?;
    assert!(release_guarded(&workflow));
    for unsafe_guard in [
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "    if: false || true",
        "",
    ] {
        assert!(!release_guarded(
            &workflow.replace(RELEASE_GUARD, unsafe_guard)
        ));
    }
    assert!(actions_pinned(&workflow));
    for line in workflow
        .lines()
        .filter(|line| line.trim().starts_with("- uses:"))
    {
        let action = line.split_whitespace().nth(2).expect("action reference");
        let (name, _) = action.split_once('@').expect("action pin");
        assert!(!actions_pinned(
            &workflow.replace(action, &format!("{name}@main"))
        ));
        assert!(!actions_pinned(&workflow.replace(action, name)));
    }
    Ok(())
}

#[test]
fn archive_documentation_names_downloads_targets_and_verification()
-> Result<(), Box<dyn core::error::Error>> {
    let docs = read("docs/c-api.md")?;
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-viewfactor/releases",
        "ricemath-viewfactor-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
        ".tar.gz",
        ".zip",
    ] {
        assert!(docs.contains(required), "missing {required}");
    }
    for target in TARGETS {
        assert!(docs.contains(target), "missing {target}");
    }
    Ok(())
}

#[test]
fn matrix_has_ten_entries_with_levels_flags_and_count() -> Result<(), Box<dyn core::error::Error>> {
    let workflow = read(".github/workflows/c-release.yml")?;
    let matrix = workflow
        .split_once("        include:\n")
        .and_then(|(_, rest)| rest.split_once("    runs-on:"))
        .map(|(matrix, _)| matrix)
        .ok_or("no matrix")?;
    let entries: Vec<_> = matrix.split("          - target: ").skip(1).collect();
    assert_eq!(entries.len(), 10);
    let level_of = |entry: &str| {
        entry
            .lines()
            .find_map(|line| line.trim().strip_prefix("level: ").map(str::to_owned))
    };
    let baseline = entries
        .iter()
        .filter(|entry| level_of(entry).as_deref() == Some("baseline"))
        .count();
    assert_eq!(baseline, 6);
    for level in ["x86-64-v3", "x86-64-v4"] {
        let leveled: Vec<_> = entries
            .iter()
            .filter(|entry| level_of(entry).as_deref() == Some(level))
            .map(|entry| entry.lines().next().unwrap_or_default())
            .collect();
        assert_eq!(
            leveled,
            ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"]
        );
    }
    assert!(workflow.contains("target: aarch64-pc-windows-msvc\n            os: windows-11-arm\n"));
    for required in [
        "RUSTFLAGS=-C target-cpu=$LEVEL -C target-feature=-fma",
        "-arch=$arch -host_arch=$arch",
        "Microsoft.VisualStudio.Component.VC.Tools.ARM64",
        "RICEMATH_VIEWFACTOR_LIB",
        "python/tests/test_replay.py",
        "built and not run",
        "-eq 10",
        "tests/c-archives/cpu.rs",
    ] {
        assert!(workflow.contains(required), "missing {required}");
    }
    assert!(!workflow.contains("target-cpu=native"));
    assert!(!workflow.contains("-eq 5"));
    Ok(())
}

#[test]
fn archive_table_lists_normal_archive_first() -> Result<(), Box<dyn core::error::Error>> {
    let docs = read("docs/c-api.md")?;
    let table = docs.split_once("| Archive |").ok_or("no archive table")?.1;
    let first_row = table.lines().nth(2).ok_or("no first row")?;
    assert!(first_row.contains("x86_64-unknown-linux-gnu") && first_row.contains("normal"));
    for required in [
        "aarch64-pc-windows-msvc",
        "x86-64-v3",
        "x86-64-v4",
        "/lib64/ld-linux-x86-64.so.2 --help",
    ] {
        assert!(docs.contains(required), "missing {required}");
    }
    Ok(())
}
