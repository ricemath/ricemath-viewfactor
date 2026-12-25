//! Scenarios of `tests/features/ada_uncertainty_coverage.feature`.
//! The coverage check uses `tools/ada/check_uncertain_forms.py`; it has no second parser.
//! `cargo test --workspace` in `tools/gate.sh` runs this file, so a failure stops the gate.

use std::fs;
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;

/// Functions that cannot have an Ada uncertainty form: (name, reason). Empty today.
const EXEMPT: &[(&str, &str)] = &[];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[cfg(unix)]
fn names(ada: &Path) -> Vec<String> {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/ada/check_uncertain_forms.py"))
        .arg("--header")
        .arg(root().join("capi/include"))
        .arg("--ada")
        .arg(ada)
        .output()
        .unwrap();
    assert!(out.status.success(), "check program failed");
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// Err with a message that names each bad entry or missing function.
#[cfg(unix)]
fn coverage(ada: &Path, exempt: &[(&str, &str)]) -> Result<(), String> {
    let mut problems = Vec::new();
    for (name, reason) in exempt {
        let r = reason.trim();
        if r.is_empty() || r.eq_ignore_ascii_case("not written yet") {
            problems.push(format!("list entry {name} has no valid reason"));
        }
    }
    for name in names(ada) {
        if !exempt.iter().any(|(n, _)| *n == name) {
            problems.push(format!("no Ada uncertainty form: {name}"));
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("; "))
    }
}

#[cfg(unix)]
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let p = e.path();
        if p.is_dir() {
            copy_tree(&p, &to.join(e.file_name()));
        } else if p.extension().is_some_and(|x| x == "ads") {
            fs::copy(&p, to.join(e.file_name())).unwrap();
        }
    }
}

#[test]
#[cfg(unix)]
fn every_form_is_in_ada_or_listed() {
    if !tool_present("python3", "--version") {
        return;
    }
    coverage(&root().join("ada"), EXEMPT).unwrap();
}

#[test]
#[cfg(unix)]
fn removed_form_is_named() {
    if !tool_present("python3", "--version") {
        return;
    }
    let dir = std::env::temp_dir().join(format!("rm_ada_cov_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    copy_tree(&root().join("ada"), &dir);
    let spec = dir.join("src/ricemath_viewfactor-generic_real-offset_rectangles.ads");
    let text = fs::read_to_string(&spec).unwrap();
    let cut = text
        .replace(
            "function Perpendicular_Rectangles_Offset\n     (R1, R2 : Measured_Rect) return Uncertain_Result;",
            "",
        );
    assert_ne!(cut, text, "the form was not found in the copy");
    fs::write(&spec, cut).unwrap();
    let err = coverage(&dir, EXEMPT).unwrap_err();
    fs::remove_dir_all(&dir).unwrap();
    assert!(err.contains("perpendicular_rectangles_offset"), "{err}");
}

#[test]
#[cfg(unix)]
fn bad_reason_is_named() {
    if !tool_present("python3", "--version") {
        return;
    }
    let ada = root().join("ada");
    for bad in ["", "  ", "Not written yet", "not written yet"] {
        let err = coverage(&ada, &[("some_function", bad)]).unwrap_err();
        assert!(err.contains("some_function"), "{err}");
    }
}

#[test]
fn exempt_entries_have_reasons() {
    for (name, reason) in EXEMPT {
        assert!(!reason.trim().is_empty(), "{name}");
    }
}

#[test]
#[cfg(unix)]
fn user_page_has_each_function_and_both_examples() {
    if !tool_present("python3", "--version") {
        return;
    }
    let page = fs::read_to_string(root().join("docs/ada.md")).unwrap();
    let all = names(Path::new("/nonexistent-ada-dir"));
    assert!(all.len() > 40);
    for n in all {
        let pascal: Vec<String> = n
            .split('_')
            .map(|w| w[..1].to_uppercase() + &w[1..])
            .collect();
        let pascal = pascal.join("_");
        assert!(
            page.contains(&format!("### {pascal}")),
            "page lacks {pascal}"
        );
        assert!(
            page.contains(&format!("{pascal} (")) && page.contains("Measured"),
            "{pascal}"
        );
    }
    assert!(page.contains("Plain call:") && page.contains("Uncertain call:"));
}

#[test]
#[cfg(unix)]
fn generators_agree_with_committed_files() {
    if !tool_present("python3", "--version") {
        return;
    }
    for tool in [
        "gen_capi.py",
        "gen_capi_propagate.py",
        "gen_capi_measured.py",
    ] {
        let st = Command::new("python3")
            .arg("-I")
            .arg(root().join("tools").join(tool))
            .arg("--check")
            .current_dir(root())
            .status()
            .unwrap();
        assert!(st.success(), "{tool} --check failed");
    }
}
