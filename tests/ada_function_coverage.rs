//! Coverage test: every C function in `capi/include/ricemath_viewfactor.h` must have
//! a function of the same name in the Ada folder `ada/src/`, or be in the reasoned
//! exception list below. A function with an `_f32` suffix is the single-precision
//! instance of a generic Ada function and is checked by its base name.

use std::fs;
use std::path::{Path, PathBuf};

/// Names that have no Ada function, with the reason a user can accept.
const EXCEPTIONS: &[(&str, &str)] = &[
    (
        "error_kind",
        "Ada reports errors as exceptions that carry the error kind; there is no separate query function.",
    ),
    (
        "version",
        "The Ada crate states its version in alire.toml; a function would only repeat that number.",
    ),
    (
        "error_kind_name",
        "Ada reports errors as exceptions with the exception name; there is no separate name query function.",
    ),
];

const PREFIX: &str = "rm_viewfactor_";

fn repo_file(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)
}

/// Function names in the C header, without the prefix, in order, without duplicates.
fn c_function_names(header: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let mut rest = header;
    while let Some(pos) = rest.find(PREFIX) {
        let after = &rest[pos + PREFIX.len()..];
        let name: String = after
            .chars()
            .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_')
            .collect();
        if after[name.len()..].starts_with('(') && !name.is_empty() && !names.contains(&name) {
            names.push(name.clone());
        }
        rest = after;
    }
    names
}

/// Returns the C names that have no function of the same name in the Ada source text.
fn missing_in_ada(header: &str, ada_source: &str) -> Vec<String> {
    let ada_lower = ada_source.to_ascii_lowercase();
    c_function_names(header)
        .into_iter()
        .filter(|name| {
            // The forms of this language come with its own task.
            if ["_ratio", "_i64"].iter().any(|suffix| {
                name.strip_suffix(suffix).is_some_and(|base| {
                    header.contains(&format!("{PREFIX}{base}("))
                })
            }) {
                return false;
            }
            let base = name.strip_suffix("_f32").unwrap_or(name);
            if EXCEPTIONS.iter().any(|(e, _)| *e == name.as_str()) {
                return false;
            }
            !ada_lower.contains(&format!("function {base}"))
        })
        .collect()
}

fn read_ada_sources() -> String {
    let mut text = String::new();
    let mut stack = vec![repo_file("ada/src")];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).expect("ada/src is readable") {
            let path = entry.expect("directory entry").path();
            if path.is_dir() {
                stack.push(path);
            } else if matches!(
                path.extension().and_then(|e| e.to_str()),
                Some("ads" | "adb")
            ) {
                text.push_str(&fs::read_to_string(&path).expect("Ada file is UTF-8"));
                text.push('\n');
            }
        }
    }
    text
}

#[test]
fn every_c_function_has_an_ada_function_or_a_reasoned_exception() {
    let header = fs::read_to_string(repo_file("capi/include/ricemath_viewfactor.h"))
        .expect("C header is readable");
    let ada = read_ada_sources();
    let missing = missing_in_ada(&header, &ada);
    assert!(
        missing.is_empty(),
        "C functions with no Ada function: {missing:?}"
    );
    for (name, reason) in EXCEPTIONS {
        assert!(!reason.is_empty(), "exception {name} has no reason");
    }
}

#[test]
fn a_folder_without_one_function_names_that_function() {
    let header = "int rm_viewfactor_fake_thing(double x);\nint rm_viewfactor_gray_enclosure_heat_flows(int n);\n";
    let ada_without_gray = "function Fake_Thing return Real;\n";
    let missing = missing_in_ada(header, ada_without_gray);
    assert_eq!(missing, vec!["gray_enclosure_heat_flows".to_string()]);
}

#[test]
fn an_f32_name_is_checked_by_its_base_name() {
    let header = "int rm_viewfactor_gray_enclosure_heat_flows_f32(int n);\n";
    let ada = "function Gray_Enclosure_Heat_Flows (N : Natural) return Real;\n";
    assert_eq!(missing_in_ada(header, ada), Vec::<String>::new());
    assert_eq!(
        missing_in_ada(header, "function Other return Real;"),
        vec!["gray_enclosure_heat_flows_f32".to_string()]
    );
}

#[test]
fn an_exception_is_not_reported() {
    let header = "int rm_viewfactor_error_kind(int e);\n";
    assert_eq!(missing_in_ada(header, ""), Vec::<String>::new());
}
