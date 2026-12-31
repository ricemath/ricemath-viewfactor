//! Reads the release workflows: each program a job calls is installed in that job, each `$LIB_`
//! name is defined, and the tag check of the CPAN workflow accepts and rejects the right tags.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn workflows_dir() -> Option<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        eprintln!("skipped: .github/workflows is not in this package");
        None
    }
}

fn read(dir: &Path, name: &str) -> String {
    fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// Splits a workflow into (job name, job text) at the two-space keys under `jobs:`.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_key =
            line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':');
        if is_key {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn workflow_files(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .expect("workflow folder")
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| {
            Path::new(n)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("yml"))
        })
        .collect();
    names.sort();
    names
}

fn lib_names(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let bytes: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i + 4 < bytes.len() {
        if bytes[i..i + 4].iter().collect::<String>() == "LIB_"
            && (i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == '_'))
        {
            let mut j = i;
            while j < bytes.len()
                && (bytes[j].is_ascii_uppercase() || bytes[j].is_ascii_digit() || bytes[j] == '_')
            {
                j += 1;
            }
            found.push(bytes[i..j].iter().collect());
            i = j;
        } else {
            i += 1;
        }
    }
    found
}

fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for name in lib_names(text) {
        let defined = text
            .lines()
            .any(|l| l.trim_start().starts_with(&format!("{name}:")));
        if !defined && !bad.contains(&name) {
            bad.push(name);
        }
    }
    bad
}

fn uses_word(text: &str, word: &str) -> bool {
    text.lines().any(|l| {
        let t = l.trim_start();
        !t.starts_with('#')
            && t.split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_'))
                .any(|w| w == word)
            && (t.starts_with(word)
                || t.contains(&format!(" {word} "))
                || t.contains(&format!("run: {word}"))
                || t.contains(&format!("-m {word}")))
    })
}

#[test]
fn undefined_lib_name_is_found_and_named() {
    let bad = undefined_lib_names("env:\n  LIB_A: x\nsteps:\n  - run: echo \"$LIB_A $LIB_B\"\n");
    assert_eq!(bad, vec!["LIB_B".to_string()]);
}

#[test]
fn every_lib_name_is_defined() {
    let Some(dir) = workflows_dir() else { return };
    for name in workflow_files(&dir) {
        let bad = undefined_lib_names(&read(&dir, &name));
        assert!(bad.is_empty(), "{name}: undefined names {bad:?}");
    }
}

#[test]
fn cpanm_is_installed_before_use_with_perl5lib() {
    let Some(dir) = workflows_dir() else { return };
    for name in workflow_files(&dir) {
        for (job, text) in jobs(&read(&dir, &name)) {
            let Some(first) = text.find("cpanm --") else {
                continue;
            };
            let install = text.find("apt-get install -y cpanminus");
            assert!(
                install.is_some_and(|i| i < first),
                "{name}/{job}: cpanm is not installed first"
            );
            assert!(
                text.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\""),
                "{name}/{job}: no PERL5LIB"
            );
        }
    }
}

#[test]
fn pytest_is_installed_in_the_same_job() {
    let Some(dir) = workflows_dir() else { return };
    for name in workflow_files(&dir) {
        for (job, text) in jobs(&read(&dir, &name)) {
            let Some(first) = text.find("-m pytest") else {
                continue;
            };
            let install = text.find("pip install").filter(|&i| {
                text[i..]
                    .lines()
                    .next()
                    .is_some_and(|l| l.contains("pytest"))
            });
            assert!(
                install.is_some_and(|i| i < first),
                "{name}/{job}: pytest is not installed first"
            );
        }
    }
}

#[test]
fn java_jobs_have_the_setup_java_step() {
    let Some(dir) = workflows_dir() else { return };
    for name in workflow_files(&dir) {
        let whole = read(&dir, &name);
        assert!(
            !whole.contains("JAVA_HOME_"),
            "{name}: names a JAVA_HOME with an architecture"
        );
        for (job, text) in jobs(&whole) {
            let first = ["javac", "java", "mvn"]
                .iter()
                .filter_map(|w| {
                    text.lines()
                        .scan(0usize, |pos, l| {
                            let p = *pos;
                            *pos += l.len() + 1;
                            Some((p, l))
                        })
                        .find(|(_, l)| uses_word(l, w))
                        .map(|(p, _)| p)
                })
                .min();
            let Some(first) = first else { continue };
            let setup = text.find("actions/setup-java@b6effb05e454b25005698d916606bdc6ffcbf961");
            assert!(
                setup.is_some_and(|i| i < first),
                "{name}/{job}: no setup-java step before Java is used"
            );
            assert!(
                text.contains("java-version: '25'"),
                "{name}/{job}: Java 25 is not set"
            );
        }
    }
}

fn step_script(workflow: &str, step_name: &str) -> String {
    let lines: Vec<&str> = workflow.lines().collect();
    let start = lines
        .iter()
        .position(|l| l.trim() == format!("- name: {step_name}"))
        .expect("step");
    let run = (start..lines.len())
        .find(|&i| lines[i].trim() == "run: |")
        .expect("run block");
    let indent = lines[run + 1].len() - lines[run + 1].trim_start().len();
    let mut out = String::new();
    for l in &lines[run + 1..] {
        if !l.trim().is_empty() && l.len() - l.trim_start().len() < indent {
            break;
        }
        out.push_str(l.get(indent..).unwrap_or(""));
        out.push('\n');
    }
    out
}

fn run_tag_check(script: &str, tag: &str) -> Option<bool> {
    if Command::new("bash").arg("--version").output().is_err() {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: bash"
        );
        eprintln!("skipped: bash is not installed");
        return None;
    }
    let tmp = std::env::temp_dir().join(format!(
        "wf-tag-{}-{}",
        std::process::id(),
        tag.replace('/', "_")
    ));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("dist")).unwrap();
    fs::create_dir_all(tmp.join("bin")).unwrap();
    fs::write(tmp.join("dist/Math-RiceMath-Viewfactor-v0.2.0.tar.gz"), "").unwrap();
    // A stand-in for curl: the test is offline and MetaCPAN answers "not found".
    fs::write(tmp.join("bin/curl"), "#!/bin/sh\nprintf 404\n").unwrap();
    let path = format!(
        "{}:{}",
        tmp.join("bin").display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let status = Command::new("bash")
        .arg("-c")
        .arg(script)
        .current_dir(&tmp)
        .env("PATH", path)
        .env("GITHUB_REF_NAME", tag)
        .status()
        .expect("bash starts");
    let _ = fs::remove_dir_all(&tmp);
    Some(status.success())
}

#[test]
fn cpan_tag_check_compares_the_version_with_its_v_on_both_sides() {
    let Some(dir) = workflows_dir() else { return };
    let script = step_script(
        &read(&dir, "cpan.yml"),
        "Check tag version and CPAN duplicate",
    );
    let Some(a) = run_tag_check(&script, "v0.2.0") else {
        return;
    };
    assert!(a, "tag v0.2.0 must pass");
    assert_eq!(
        run_tag_check(&script, "perl-v0.2.0"),
        Some(true),
        "tag perl-v0.2.0 must pass"
    );
    assert_eq!(
        run_tag_check(&script, "v0.2.1"),
        Some(false),
        "tag v0.2.1 must fail"
    );
}
