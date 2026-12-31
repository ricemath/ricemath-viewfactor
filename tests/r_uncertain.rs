//! Numbers with an uncertainty in the R functions (features `r_*.feature`).
//!
//! The test builds the generated C source of the R package with `R CMD SHLIB` against the C
//! library, then runs `tests/r/uncertain_test.R` with `Rscript`. That script holds the scenarios:
//! the reference rows of `tests/data/uncertain_reference.tsv`, the x - x case, near limit, seam,
//! error and plain-call checks. A machine without R skips the run and says so.

use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(unix)]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn has_r() -> bool {
    Command::new("Rscript").arg("--version").output().is_ok()
        && Command::new("R").arg("--version").output().is_ok()
}

fn lib_dir() -> PathBuf {
    let dir = root().join("target/release");
    if !dir.join("libricemath_viewfactor_capi.so").is_file() {
        let status = Command::new("cargo")
            .args([
                "build",
                "--release",
                "--offline",
                "--manifest-path",
                "capi/Cargo.toml",
            ])
            .current_dir(root())
            .status()
            .expect("cargo runs");
        assert!(status.success(), "the C library builds");
    }
    dir
}

fn build_shared_object(out: &Path) -> PathBuf {
    let dir = lib_dir();
    std::fs::create_dir_all(out).expect("work folder");
    let source = out.join("ricemathviewfactor.c");
    std::fs::copy(root().join("r/src/ricemathviewfactor.c"), &source).expect("copy the C source");
    let so = out.join("ricemathviewfactor.so");
    let libs = format!(
        "-L{} -lricemath_viewfactor_capi -Wl,-rpath,{}",
        dir.display(),
        dir.display()
    );
    let status = Command::new("R")
        .args(["CMD", "SHLIB", "-o"])
        .arg(&so)
        .arg(&source)
        .env(
            "PKG_CPPFLAGS",
            format!("-I{}", root().join("capi/include").display()),
        )
        .env("PKG_LIBS", libs)
        .current_dir(out)
        .status()
        .expect("R CMD SHLIB runs");
    assert!(status.success(), "the R package C source builds");
    so
}

#[test]
#[cfg(unix)]
fn generated_files_match_the_generator() {
    if !tool_present("python3", "--version") {
        return;
    }
    let status = Command::new("python3")
        .args(["-I", "r/gen.py", "--check"])
        .current_dir(root())
        .status()
        .expect("python3 runs");
    assert!(
        status.success(),
        "r/gen.py --check: a generated file differs"
    );
}

#[test]
fn r_scenarios_pass() {
    if !has_r() {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: R or Rscript"
        );
        eprintln!("R is not installed: the R scenarios are skipped");
        return;
    }
    let out = root().join("target/r-uncertain");
    let so = build_shared_object(&out);
    let output = Command::new("Rscript")
        .arg(root().join("tests/r/uncertain_test.R"))
        .arg(root())
        .arg(&so)
        .output()
        .expect("Rscript runs");
    let text = String::from_utf8_lossy(&output.stdout).into_owned()
        + &String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "R scenarios failed:\n{text}");
    assert!(text.contains("R UNCERTAIN OK"), "no success line:\n{text}");
}

#[test]
fn description_has_no_new_import() {
    // The R package folder has no DESCRIPTION file with an Imports entry; the helpers use base R.
    for file in ["r/R/uncertain.R", "r/R/viewfactor.R"] {
        let text = std::fs::read_to_string(root().join(file)).expect("read");
        assert!(!text.contains("library("), "{file} loads no package");
        assert!(
            !text.contains("requireNamespace"),
            "{file} needs no other package"
        );
        assert!(!text.contains("::"), "{file} calls no other package");
    }
    assert!(
        !root().join("r/DESCRIPTION").exists()
            || !std::fs::read_to_string(root().join("r/DESCRIPTION"))
                .expect("read")
                .contains("Imports")
    );
}
