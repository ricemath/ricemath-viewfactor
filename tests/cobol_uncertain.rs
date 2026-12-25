//! COBOL uncertain entries (`-U`): coverage of the scope list, the page order and the generated files.
//!
//! The COBOL programs (table test, example, old examples) run in `tools/cobol_uncertain.sh`, which
//! `tools/gate.sh` calls. These tests check what needs no COBOL compiler.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

/// Functions with a C `_propagate` form (double), from the generated header.
fn propagate_names() -> BTreeSet<String> {
    let header = read("capi/include/ricemath_viewfactor_propagate.h");
    header
        .split("rm_viewfactor_")
        .skip(1)
        .filter_map(|s| {
            let name = s.split('(').next()?;
            let name = name.strip_suffix("_propagate")?;
            Some(name.to_owned())
        })
        .collect()
}

/// Functions the scope list marks "in scope" (the name after `::`).
fn scope_names() -> BTreeSet<String> {
    read("docs/uncertainty-scope.md")
        .lines()
        .filter(|l| l.starts_with("| `") && l.contains("| in scope |"))
        .filter_map(|l| l.split('`').nth(1)?.split("::").nth(1).map(str::to_owned))
        .collect()
}

#[test]
fn every_propagate_function_is_in_the_scope_list() {
    let scope = scope_names();
    let missing: Vec<_> = propagate_names().difference(&scope).cloned().collect();
    assert!(missing.is_empty(), "not in the scope list: {missing:?}");
}

#[test]
fn cobol_has_an_entry_for_every_propagate_function() {
    let entries = read("cobol/copy/RMVFUP.cpy");
    let propagate = propagate_names();
    assert!(propagate.len() >= 47);
    for name in &propagate {
        let paragraph = format!("\n{}-U.\n", name.to_uppercase().replace('_', "-"));
        assert!(entries.contains(&paragraph), "no COBOL entry for {name}");
        assert!(
            entries.contains(&format!("\"rm_viewfactor_{name}_propagate\"")),
            "{name}"
        );
    }
    assert_eq!(entries.matches("_propagate\"").count(), propagate.len());
}

#[test]
fn fortran_has_a_generic_interface_for_every_propagate_function() {
    let module = read("fortran/src/ricemath_viewfactor_uncertain.f90");
    for name in &propagate_names() {
        assert!(
            module.contains(&format!("interface rm_viewfactor_{name}\n")),
            "{name}"
        );
    }
}

#[test]
fn ada_covers_the_tubes_and_reports_the_rest_as_a_gap() {
    // The Ada overloads exist for the functions of Tubes_2D only (task of the Ada part of this
    // split). The gap is counted here so that a change of the Ada part is noticed.
    let tubes = read("ada/src/ricemath_viewfactor-generic_real-tubes_2d.ads");
    let covered: BTreeSet<String> = propagate_names()
        .into_iter()
        .filter(|n| {
            let ada = n
                .split('_')
                .map(|w| w[..1].to_uppercase() + &w[1..])
                .collect::<Vec<_>>()
                .join("_");
            tubes.contains(&format!("function {ada} ")) && tubes.contains("Uncertain_Result")
        })
        .collect();
    let five = [
        "parallel_cylinders",
        "concentric_cylinders",
        "plane_to_tube_row",
        "strip_to_cylinder",
        "parallel_cylinders_unequal",
    ];
    assert_eq!(
        covered,
        five.iter()
            .map(|s| (*s).to_owned())
            .collect::<BTreeSet<_>>()
    );
    assert_eq!(propagate_names().len() - covered.len(), 42);
}

#[test]
#[cfg(unix)]
fn generated_cobol_files_match_the_headers() {
    if !tool_present("python3", "--version") {
        return;
    }
    let status = Command::new("python3")
        .args(["-I", "cobol/gen_uncertain.py", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
fn the_page_shows_the_plain_call_first() {
    let page = read("cobol/README.md");
    let (head, later) = page.split_once("## Uncertain numbers").unwrap();
    assert!(!head.to_lowercase().contains("uncertain") && !head.contains("std_dev"));
    assert!(head.contains("rm_viewfactor_parallel_rectangles"));
    for need in [
        "PARALLEL-RECTANGLES-U",
        "plain: ",
        "uncertain: ",
        "How to read the note",
        "near_limit",
        "Plain calls do not change.",
    ] {
        assert!(later.contains(need), "the uncertain section lacks {need}");
    }
    assert!(later.contains("```cobol\n") && later.contains("PERFORM PARALLEL-RECTANGLES-U"));
}

#[test]
fn the_example_program_tests_the_note_field() {
    let code = read("cobol/example/uncertain.cob");
    assert!(
        code.contains("rm_viewfactor_parallel_rectangles\"")
            && code.contains("PERFORM PARALLEL-RECTANGLES-U")
    );
    assert!(code.contains("RM-U-OUT-NOTE NOT = 0") && code.contains("PERFORM RM-NOTE-TEXT-U"));
}
