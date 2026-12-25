//! Scenarios of `tests/features/ada_uncertainty_forms.feature`.
//! The check program is `tools/ada/check_uncertain_forms.py`. It reads both trees on each run.

use std::fs;
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rm_ada_forms_{}_{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[cfg(unix)]
fn run(header: &Path, ada: &Path) -> Vec<String> {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/ada/check_uncertain_forms.py"))
        .arg("--header")
        .arg(header)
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

const HEADER: &str = "int32_t rm_viewfactor_alpha_u(rm_measured a, rm_measured_out *out);\n\
int32_t rm_viewfactor_beta_propagate(const double *v, double *g);\n";

#[test]
#[cfg(unix)]
fn missing_function_is_printed() {
    if !tool_present("python3", "--version") {
        return;
    }
    let dir = temp_dir("missing");
    let header = dir.join("h.h");
    fs::write(&header, HEADER).unwrap();
    let ada = dir.join("ada");
    fs::create_dir_all(&ada).unwrap();
    fs::write(
        ada.join("p.ads"),
        "package P is\n   function Alpha (A : Measured) return Uncertain_Result;\nend P;\n",
    )
    .unwrap();
    assert_eq!(run(&header, &ada), ["beta"]);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
#[cfg(unix)]
fn f32_and_f64_count_once() {
    if !tool_present("python3", "--version") {
        return;
    }
    let dir = temp_dir("f32");
    let header = dir.join("h.h");
    fs::write(
        &header,
        "int rm_viewfactor_gamma_u(int a);\nint rm_viewfactor_gamma_f32_u(int a);\n\
         int rm_viewfactor_gamma_f64_propagate(int a);\n",
    )
    .unwrap();
    let ada = dir.join("ada");
    fs::create_dir_all(&ada).unwrap();
    assert_eq!(run(&header, &ada), ["gamma"]);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
#[cfg(unix)]
fn first_half_is_written() {
    if !tool_present("python3", "--version") {
        return;
    }
    // The first half (name order, rounded up) of the 41 functions that lacked an Ada form.
    let printed = run(&root().join("capi/include"), &root().join("ada"));
    let written = [
        "annulus_to_coaxial_annulus",
        "annulus_to_coaxial_disk",
        "coaxial_disks",
        "concentric_spheres",
        "cone_lateral_to_base",
        "cone_lateral_to_lateral",
        "crossed_strings",
        "cylinder_end_to_end",
        "cylinder_end_to_side",
        "cylinder_side_to_end",
        "cylinder_side_to_self",
        "disk_to_coaxial_annulus",
        "element_to_coaxial_disk",
        "element_to_parallel_annulus_offset",
        "element_to_parallel_disk_offset",
        "element_to_parallel_rectangle",
        "element_to_parallel_rectangle_offset",
    ];
    for name in written {
        assert!(
            !printed.iter().any(|p| p == name),
            "{name} is still missing"
        );
    }
}

#[test]
#[cfg(unix)]
fn no_function_remains() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Every C function with an uncertainty form has an Ada form, including the four
    // coaxial cylinder functions that now have a plain Ada call too.
    let printed = run(&root().join("capi/include"), &root().join("ada"));
    assert!(printed.is_empty(), "still missing: {printed:?}");
}
