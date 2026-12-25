//! Builds and runs the C99 propagation test against the static library, and checks the generated header.
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
#[path = "tool_present/mod.rs"]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;

type Fallible = Result<(), Box<dyn core::error::Error>>;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[test]
#[cfg(unix)]
fn propagate_header_is_current() -> Fallible {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let status = Command::new("python3")
        .args(["-I", "tools/gen_capi_propagate.py", "--check"])
        .current_dir(root())
        .status()?;
    assert!(
        status.success(),
        "capi/include/ricemath_viewfactor_propagate.h is stale"
    );
    Ok(())
}

#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn c99_propagation_replay_covariance_errors_and_threads() -> Fallible {
    // A separate target folder keeps the static library at a known place.
    let target = std::env::temp_dir().join(format!("rm_propagate_target_{}", std::process::id()));
    let build = Command::new(env!("CARGO"))
        .args([
            "build",
            "--offline",
            "-p",
            "ricemath-viewfactor-capi",
            "--target-dir",
        ])
        .arg(&target)
        .current_dir(root())
        .status()?;
    assert!(build.success(), "cargo build failed");
    let library = target.join("debug/libricemath_viewfactor_capi.a");
    let program = std::env::temp_dir().join(format!("rm_propagate_{}", std::process::id()));
    let r = root();
    if !tool_present("cc", "--version") {
        return Ok(());
    }
    let compile = Command::new("cc")
        .args([
            "-std=c99",
            "-D_POSIX_C_SOURCE=200112L",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
        ])
        .arg("-I")
        .arg(r.join("capi/include"))
        .arg(r.join("capi/tests/propagate.c"))
        .arg(&library)
        .args(["-lpthread", "-ldl", "-lm", "-o"])
        .arg(&program)
        .status()?;
    assert!(compile.success(), "cc failed");
    let run = Command::new(&program)
        .arg(r.join("tests/data/uncertain_reference.tsv"))
        .output()?;
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    Ok(())
}
