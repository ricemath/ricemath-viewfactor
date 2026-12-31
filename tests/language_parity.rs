//! Gap storage self-tests and Git three-way merging of independent language changes.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn checker(root: &Path, args: &[&str]) -> (bool, String) {
    let output = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/check_language_functions.py"))
        .args(args)
        .output()
        .unwrap();
    (
        output.status.success(),
        String::from_utf8_lossy(&[output.stdout, output.stderr].concat()).into_owned(),
    )
}

fn tree() -> Option<PathBuf> {
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_language_functions.py");
    assert!(tool.is_file() || !Path::new(env!("CARGO_MANIFEST_DIR")).join(".git").exists());
    if !tool.is_file() {
        return None;
    }
    let root =
        std::env::temp_dir().join(format!("viewfactor_language_gaps_{}", std::process::id()));
    fs::create_dir_all(root.join("tools")).unwrap();
    fs::copy(tool, root.join("tools/check_language_functions.py")).unwrap();
    fs::create_dir_all(root.join("capi/include")).unwrap();
    fs::write(
        root.join("capi/include/demo.h"),
        "void rm_demo_alpha(void);\nvoid rm_demo_zeta(void);\n",
    )
    .unwrap();
    for language in ["go", "python"] {
        fs::create_dir_all(root.join(language)).unwrap();
    }
    Some(root)
}

#[test]
fn gap_storage_self_test() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/check_language_functions.py").is_file() {
        assert!(!root.join(".git").exists());
        return;
    }
    let (ok, text) = checker(root, &["--self-test"]);
    assert!(ok, "{text}");
}

#[test]
fn independent_language_changes_merge_with_git() {
    // Merge file snapshots directly so the test never writes repository metadata.
    let git = Command::new("git").arg("--version").output();
    if git.is_err() {
        return;
    }
    assert!(git.unwrap().status.success());
    let Some(root) = tree() else {
        return;
    };
    let (ok, text) = checker(&root, &["--write"]);
    assert!(ok, "{text}");
    let gaps = root.join("tools/language_gaps");
    assert!(gaps.join("python.txt").is_file());
    assert!(gaps.join("go.txt").is_file());
    let original = fs::read(gaps.join("python.txt")).unwrap();
    assert_eq!(original, fs::read(gaps.join("go.txt")).unwrap());
    fs::write(root.join("python/api.py"), "def alpha(): pass\n").unwrap();
    let (ok, text) = checker(&root, &[]);
    assert!(
        !ok && text.contains("python: alpha is there: run --write"),
        "{text}"
    );
    let (ok, text) = checker(&root, &["--write"]);
    assert!(ok, "{text}");
    let shortened = fs::read(gaps.join("python.txt")).unwrap();
    assert_eq!(original, fs::read(gaps.join("go.txt")).unwrap());
    fs::write(root.join("go/api.go"), "func alpha() {}\n").unwrap();
    fs::write(gaps.join("python.txt"), &original).unwrap();
    fs::write(root.join("python/api.py"), "").unwrap();
    let (ok, text) = checker(&root, &["--write"]);
    assert!(ok, "{text}");
    assert_eq!(shortened, fs::read(gaps.join("go.txt")).unwrap());
    assert_eq!(original, fs::read(gaps.join("python.txt")).unwrap());
    for language in ["python", "go"] {
        let ours = if language == "python" {
            &shortened
        } else {
            &original
        };
        let theirs = if language == "go" {
            &shortened
        } else {
            &original
        };
        for (name, bytes) in [("ours", ours), ("base", &original), ("theirs", theirs)] {
            fs::write(root.join(name), bytes).unwrap();
        }
        let merge = Command::new("git")
            .args(["merge-file", "-p", "ours", "base", "theirs"])
            .current_dir(&root)
            .output()
            .unwrap();
        assert!(
            merge.status.success(),
            "{}",
            String::from_utf8_lossy(&merge.stderr)
        );
        assert_eq!(merge.stdout, shortened);
        fs::write(gaps.join(format!("{language}.txt")), merge.stdout).unwrap();
    }
    fs::write(root.join("python/api.py"), "def alpha(): pass\n").unwrap();
    let (ok, text) = checker(&root, &[]);
    assert!(ok, "{text}");
    fs::remove_dir_all(root).unwrap();
}
