//! Tests of `tools/lint.sh` in a temporary git repository with a small PATH and a false linter.
//! The unpacked crate omits `tools/lint.sh`: then each test prints a message and passes.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The tools that the script itself needs, linked into the small PATH.
const BASIC_TOOLS: [&str; 13] = [
    "git", "sh", "sort", "cut", "grep", "mktemp", "dirname", "rm", "sed", "tee", "cat", "touch",
    "test",
];

struct Setup {
    repo: PathBuf,
    bin: PathBuf,
    home: PathBuf,
}

fn find_tool(name: &str) -> Option<PathBuf> {
    ["/usr/bin", "/bin", "/usr/local/bin"]
        .iter()
        .map(|d| Path::new(d).join(name))
        .find(|p| p.exists())
}

/// A temporary repository with the script, one COBOL file and one Java file, and its small PATH.
/// Returns None (after a message) when the script is not in this tree or a basic tool is absent.
fn setup(name: &str) -> Option<Setup> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/lint.sh");
    let repository = root.join(".git").exists();
    assert!(script.is_file() || !repository, "tools/lint.sh is missing");
    if !script.is_file() {
        eprintln!("lint_script: tools/lint.sh is not in this package; test skipped");
        return None;
    }
    let text = fs::read_to_string(&script).expect("tools/lint.sh is absent");
    let base = std::env::temp_dir().join(format!("lint-script-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let (repo, bin, home) = (base.join("repo"), base.join("bin"), base.join("home"));
    for dir in [
        repo.join("tools"),
        repo.join("cobol"),
        repo.join("java/src/main"),
        bin.clone(),
        home.clone(),
    ] {
        fs::create_dir_all(dir).unwrap();
    }
    for tool in BASIC_TOOLS {
        match find_tool(tool) {
            Some(path) => symlink(path, bin.join(tool)).unwrap(),
            None if tool == "test" => {}
            None => {
                assert!(
                    std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
                    "MISSING TOOL: {tool}"
                );
                eprintln!("lint_script: tool {tool} is absent; test skipped");
                return None;
            }
        }
    }
    fs::write(repo.join("tools/lint.sh"), text).unwrap();
    fs::write(repo.join("cobol/a.cob"), "x\n").unwrap();
    fs::write(repo.join("java/src/main/A.java"), "x\n").unwrap();
    let setup = Setup { repo, bin, home };
    git(&setup, &["init", "-q"]);
    git(&setup, &["add", "-A"]);
    git(
        &setup,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "commit",
            "-q",
            "-m",
            "base",
        ],
    );
    git(&setup, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    Some(setup)
}

fn git(s: &Setup, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(&s.repo)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?} failed");
}

/// A linter that ends with `code` and prints its name.
fn fake_linter(s: &Setup, name: &str, code: i32) {
    let path = s.bin.join(name);
    fs::write(&path, format!("#!/bin/sh\necho fake {name}\nexit {code}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn run(s: &Setup, args: &[&str]) -> Output {
    Command::new(s.bin.join("sh"))
        .arg("tools/lint.sh")
        .args(args)
        .current_dir(&s.repo)
        .env_clear()
        .env("PATH", &s.bin)
        .env("HOME", &s.home)
        .env("RICEMATH_JS_TOOLS", s.home.join("none"))
        .output()
        .unwrap()
}

fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

#[test]
fn clean_branch_names_no_language() {
    // Given a branch with no change, when the script runs with no argument, then it lints no language.
    let Some(s) = setup("clean") else { return };
    fake_linter(&s, "cobc", 0);
    fake_linter(&s, "javac", 0);
    let out = run(&s, &[]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(!text(&out).contains("lint:"), "{}", text(&out));
}

#[test]
fn new_file_lints_only_its_language() {
    // Given a new file that is not in git, when the script runs, then it lints this language only.
    let Some(s) = setup("new") else { return };
    fake_linter(&s, "cobc", 0);
    fake_linter(&s, "javac", 0);
    fs::write(s.repo.join("java/src/main/B.java"), "y\n").unwrap();
    let out = run(&s, &[]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("lint: java is done"), "{}", text(&out));
    assert!(!text(&out).contains("cobol"), "{}", text(&out));
}

#[test]
fn finding_exits_1_and_names_the_language() {
    // Given a change in COBOL and a linter that finds a fault, then the script exits 1 and names it.
    let Some(s) = setup("finding") else { return };
    fake_linter(&s, "cobc", 1);
    fs::write(s.repo.join("cobol/a.cob"), "changed\n").unwrap();
    let out = run(&s, &[]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("lint: cobol has findings"),
        "{}",
        text(&out)
    );
}

#[test]
fn missing_tool_is_an_error() {
    // Given a tool that is not installed, when the script needs it, then it fails.
    let Some(s) = setup("missing") else { return };
    let out = run(&s, &["cobol"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(text(&out).contains("MISSING TOOL: cobc"), "{}", text(&out));
}

#[test]
fn excel_uses_configured_javascript_tools() {
    // Given an older system ESLint, when Excel lint runs, then it uses the configured JS tools.
    let Some(s) = setup("excel-tools") else {
        return;
    };
    fs::create_dir_all(s.repo.join("excel")).unwrap();
    let js_bin = s.home.join("none/node_modules/.bin");
    fs::create_dir_all(&js_bin).unwrap();
    fake_linter(&s, "node", 0);
    fake_linter(&s, "tsc", 0);
    fake_linter(&s, "eslint", 1);
    fake_linter(&s, "configured-eslint", 0);
    symlink(s.bin.join("configured-eslint"), js_bin.join("eslint")).unwrap();
    let out = run(&s, &["excel"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("lint: excel is done"), "{}", text(&out));
}

#[test]
fn excel_gate_stops_on_strict_eslint_findings() {
    // Given an ESLint finding, when the Excel gate step runs, then it fails before formatting.
    let Some(s) = setup("excel-gate") else { return };
    let gate = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh"))
        .expect("tools/gate.sh is absent");
    let section = gate
        .split("step \"Excel: eslint (typescript-eslint strict) and prettier --check\"")
        .nth(1)
        .expect("Excel lint gate step is absent")
        .split("step \"Excel: manifest check\"")
        .next()
        .unwrap();
    fs::create_dir_all(s.home.join("node_modules/typescript-eslint")).unwrap();
    fake_linter(&s, "python3", 0);
    fake_linter(&s, "eslint", 1);
    fake_linter(&s, "prettier", 0);
    let out = Command::new(s.bin.join("sh"))
        .args([
            "-c",
            &format!(
                "set -eu\nfail() {{ echo \"$*\"; exit 1; }}\n\
                 require_tool() {{ command -v \"$1\" >/dev/null; }}\n{section}"
            ),
        ])
        .current_dir(&s.repo)
        .env_clear()
        .env("PATH", &s.bin)
        .env("JS_TOOLS", &s.home)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(text(&out).contains("fake eslint"), "{}", text(&out));
    assert!(!text(&out).contains("fake prettier"), "{}", text(&out));
}

#[test]
fn ada_lint_uses_project_rules_and_temporary_report() {
    // Given Ada, when the shared lint script runs, then GNATcheck uses the project and its rules.
    let Some(s) = setup("ada-rules") else { return };
    fs::create_dir_all(s.repo.join("ada")).unwrap();
    let checker = s.bin.join("gnatcheck");
    fs::write(
        &checker,
        "#!/bin/sh\nprintf '%s\\n' \"$@\" > ada/check-arguments\n",
    )
    .unwrap();
    fs::set_permissions(&checker, fs::Permissions::from_mode(0o755)).unwrap();
    let out = run(&s, &["ada"]);
    assert!(out.status.success(), "{}", text(&out));
    let args = fs::read_to_string(s.repo.join("ada/check-arguments")).unwrap();
    let args: Vec<_> = args.lines().collect();
    assert_eq!(args.first(), Some(&"-P"));
    assert!(args.contains(&"ada/ricemath_viewfactor.gpr"));
    assert!(args.contains(&"-U"));
    assert!(args.contains(&"-rules"));
    let rules = format!("-from={}/ada/gnatcheck.rules", s.repo.display());
    assert!(args.contains(&rules.as_str()));
    let report = args.windows(2).find(|pair| pair.first() == Some(&"-o"));
    let report = Path::new(report.unwrap().get(1).unwrap());
    assert!(report.is_absolute());
    assert!(!report.starts_with(&s.repo));
    assert!(text(&out).contains("lint: ada is done"), "{}", text(&out));
}
