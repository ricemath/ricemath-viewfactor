//! Linux only: the built shared library has the SONAME lib<name>.so, and a program linked with
//! its full path needs only the short name. The gate builds the release library before the tests.
#![cfg(target_os = "linux")]
use std::{io::Write, path::PathBuf, process::Command};

const SHORT_NAME: &str = "libricemath_viewfactor_capi.so";

fn built_library() -> Option<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or(root.join("target"), PathBuf::from);
    let triple = env!("CARGO_TEST_TARGET");
    [
        target.join("release").join(SHORT_NAME),
        target.join(triple).join("release").join(SHORT_NAME),
        target.join("debug").join(SHORT_NAME),
        target.join(triple).join("debug").join(SHORT_NAME),
        root.join("release").join(SHORT_NAME),
    ]
    .into_iter()
    .find(|path| path.is_file())
}

fn may_skip_missing_library() -> bool {
    if cfg!(target_env = "musl") {
        return true;
    }
    env!("CARGO_TEST_HOST") != env!("CARGO_TEST_TARGET")
}

fn library_or_skip() -> Option<PathBuf> {
    let library = built_library();
    if library.is_none() && may_skip_missing_library() {
        let _ = writeln!(
            std::io::stdout(),
            "shared library absent for musl or cross target; SONAME checks skipped"
        );
        return None;
    }
    library
}

fn needed_and_soname(file: &std::path::Path) -> String {
    let output = Command::new("readelf").arg("-d").arg(file).output();
    output
        .map(|out| String::from_utf8_lossy(&out.stdout).into_owned())
        .unwrap_or_default()
}

#[test]
fn soname_is_the_short_name() {
    let Some(library) = library_or_skip() else {
        if may_skip_missing_library() {
            return;
        }
        panic!("build the library first: cargo build --release -p ricemath-viewfactor-capi");
    };
    let text = needed_and_soname(&library);
    let soname = text
        .lines()
        .find(|line| line.contains("Library soname:"))
        .unwrap_or_default();
    assert!(
        soname.contains(&format!("[{SHORT_NAME}]")),
        "SONAME is not {SHORT_NAME}: {soname}"
    );
}

#[test]
fn program_linked_by_full_path_needs_only_the_short_name() {
    let Some(library) = library_or_skip() else {
        if may_skip_missing_library() {
            return;
        }
        panic!("build the library first: cargo build --release -p ricemath-viewfactor-capi");
    };
    let dir = std::env::temp_dir().join(format!("soname-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap_or_default();
    let source = dir.join("main.c");
    let exe = dir.join("main");
    std::fs::write(&source, "int main(void) { return 0; }\n").unwrap_or_default();
    let status = Command::new("cc")
        .arg(&source)
        .arg("-Wl,--no-as-needed")
        .arg(&library)
        .arg("-o")
        .arg(&exe)
        .status();
    assert!(
        status.is_ok_and(|s| s.success()),
        "cc failed to link with the full path"
    );
    let text = needed_and_soname(&exe);
    let _ = std::fs::remove_dir_all(&dir);
    let needed: Vec<&str> = text
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .collect();
    assert!(
        needed
            .iter()
            .any(|line| line.contains(&format!("[{SHORT_NAME}]"))),
        "NEEDED lacks {SHORT_NAME}: {needed:?}"
    );
    assert!(
        needed.iter().all(|line| !line.contains('/')),
        "NEEDED has a path: {needed:?}"
    );
}
