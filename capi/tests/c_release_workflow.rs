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
