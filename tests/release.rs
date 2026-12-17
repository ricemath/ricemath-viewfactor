//! Release metadata checks for version 0.1.2.

use std::fs;
use std::path::Path;

#[test]
fn version_and_readme_list_every_public_function() {
    assert_eq!(ricemath_viewfactor::VERSION, "0.1.2");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = fs::read_to_string(root.join("README.md")).expect("README.md must be readable");
    let functions = [
        "reciprocity",
        "summation_remainder",
        "parallel_rectangles",
        "perpendicular_rectangles",
        "coaxial_disks",
        "disk_to_coaxial_annulus",
        "cylinder_end_to_end",
        "cylinder_end_to_side",
        "cylinder_side_to_end",
        "cylinder_side_to_self",
        "sphere_to_coaxial_disk",
        "sphere_to_rectangle_corner",
        "concentric_spheres",
        "crossed_strings",
        "parallel_strips",
        "strips_common_edge",
        "parallel_strips_offset",
        "parallel_cylinders",
        "concentric_cylinders",
        "plane_to_tube_row",
        "strip_to_cylinder",
        "element_to_parallel_rectangle",
        "element_to_perpendicular_rectangle",
        "element_to_coaxial_disk",
        "element_to_sphere",
        "parallel_rectangles_offset",
    ];
    let table = readme
        .split("## Functions")
        .nth(1)
        .expect("Functions section must exist");
    for function in functions {
        assert!(
            table
                .lines()
                .any(|line| line.starts_with("- [") && line.contains(function)),
            "function table must name {function}"
        );
    }
}
