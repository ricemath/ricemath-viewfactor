//! Executable README examples and documentation acceptance checks.

use std::{fs, path::Path};

// Given README task groups, when the index is read, then every group links to a guide.
#[test]
fn guide_index_covers_readme_task_groups() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    assert!(index.contains("## Which function do I need?"));
    let readme = include_str!("../README.md");
    let groups = readme.split("## What you can compute").nth(1).unwrap();
    let groups = groups.split("## Install").next().unwrap();
    for line in groups.lines().filter(|line| line.starts_with("- ")) {
        let link = line.split_once("](docs/guide/").unwrap().1;
        let target = link.split(')').next().unwrap();
        assert!(root.join("docs/guide").join(target).is_file(), "{target}");
        assert!(index.contains(&format!("]({target})")), "{target}");
    }
    for entry in fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "md") {
            let name = path.file_name().unwrap().to_str().unwrap();
            if name != "index.md" {
                assert!(index.contains(&format!("]({name})")), "{name}");
            }
        }
    }
}

// Given README and guides, when local Markdown links are followed, then all targets exist.
#[test]
fn readme_and_guide_links_resolve() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut paths = vec![root.join("README.md")];
    paths.extend(
        fs::read_dir(root.join("docs/guide"))
            .unwrap()
            .map(|entry| entry.unwrap().path()),
    );
    for path in paths {
        if path.extension().is_none_or(|ext| ext != "md") {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().unwrap();
            let file = target.split('#').next().unwrap();
            assert!(!file.contains("://"), "external link in {}", path.display());
            let resolved = if file.is_empty() {
                path.clone()
            } else {
                path.parent().unwrap().join(file)
            };
            assert!(resolved.is_file(), "{}: {target}", path.display());
            assert!(resolved.canonicalize().unwrap().starts_with(root));
        }
    }
}

#[test]
fn readme_quick_start_block_1() {
    use ricemath_viewfactor::{parallel_rectangles, reciprocity, summation_remainder};

    // Two directly opposed unit squares, one unit apart.
    let f12 = parallel_rectangles(1.0_f64, 1.0, 1.0).unwrap();
    let f21 = reciprocity(f12, 1.0, 1.0).unwrap();
    assert_eq!(f12, f21);
    // In a cube, the four adjacent faces share the remaining view factor.
    let side = summation_remainder(&[f12]).unwrap() / 4.0;
    assert!(side > 0.0);
    assert!((f12 + 4.0 * side - 1.0).abs() <= f64::EPSILON);
}

// Given the README, when its examples change, then each Rust block must match a tested body.
#[test]
fn readme_rust_blocks_match_test_bodies() {
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs");
    let blocks: Vec<_> = readme.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), 1);
    for block in blocks {
        let body = block.split("```").next().unwrap();
        let indented: String = body
            .lines()
            .map(|line| {
                if line.is_empty() {
                    "\n".to_owned()
                } else {
                    format!("    {line}\n")
                }
            })
            .collect();
        assert!(
            tests.contains(&indented),
            "README block must be copied verbatim"
        );
    }
}

// Given root exports, when the README is read, then each function has one table row with units.
#[test]
fn readme_indexes_root_functions_and_orders_sections() {
    let readme = include_str!("../README.md");
    let mut remaining = readme;
    for heading in [
        "# ricemath-viewfactor",
        "## What you can compute",
        "## Install and compute rectangle view factors",
        "## Functions",
        "## Handle errors and choose float types",
        "## Check accuracy and validation",
        "## Citations and licence",
    ] {
        remaining = remaining.split_once(heading).unwrap().1;
    }
    let exports = include_str!("../src/lib.rs");
    let mut count = 0;
    for export in exports.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap();
        if let Some((_, names)) = declaration.split_once('{') {
            for name in names.trim_end_matches('}').split(',').map(str::trim) {
                if name.is_empty() || name == "Rect" {
                    continue;
                }
                let prefix = format!("| `{name}` |");
                let rows: Vec<_> = readme
                    .lines()
                    .filter(|line| line.starts_with(&prefix))
                    .collect();
                assert_eq!(rows.len(), 1, "index row for {name}");
                assert!(rows.iter().all(|row| row.contains("dimensionless")));
                count += 1;
            }
        }
    }
    assert!(count > 0);
}

// Given package metadata, when read by a registry or host, then search fields stay within limits.
#[test]
fn metadata_search_fields_have_valid_sizes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let package = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    let metadata = fs::read_to_string(root.join("docs/metadata.toml")).unwrap();
    for (text, limit) in [(&package, 200), (&metadata, 350)] {
        let description = text
            .lines()
            .find(|line| line.starts_with("description = "))
            .unwrap();
        let value = description.split('"').nth(1).unwrap();
        assert!(!value.is_empty() && value.chars().count() <= limit);
    }
    for (text, key, min, max) in [
        (&package, "keywords", 1, 5),
        (&metadata, "topics", 1, 20),
        (&metadata, "search_phrases", 10, 20),
    ] {
        let values = text.split_once(&format!("{key} = [")).unwrap().1;
        let values = values.split(']').next().unwrap();
        let count = values.matches('"').count() / 2;
        assert!((min..=max).contains(&count), "{key}: {count}");
    }
}

// Given the guide page rectangle-view-factors.md, when its example runs, then it compiles and passes.
#[test]
fn guide_rectangle_view_factors_block_1() {
    use ricemath_viewfactor::{Error, parallel_rectangles, perpendicular_rectangles};

    // Opposed 1 m x 1 m squares, 1 m apart. Inputs are lengths in one unit (here metres).
    let opposed = parallel_rectangles(1.0_f64, 1.0, 1.0).unwrap();
    // Two 1 m x 1 m squares in perpendicular planes with a common 1 m edge.
    let corner = perpendicular_rectangles(1.0_f64, 1.0, 1.0).unwrap();
    println!("opposed F12 = {opposed}, corner F12 = {corner}");
    assert!(opposed > 0.15 && opposed < 0.25);
    assert!(corner > 0.15 && corner < 0.25);
    // A zero length is rejected, not returned as a number.
    assert!(matches!(
        parallel_rectangles(0.0_f64, 1.0, 1.0),
        Err(Error::InvalidInput { name: "a", .. })
    ));
}

// Given the guide page disk-and-cylinder-view-factors.md, when its example runs, then it compiles and passes.
#[test]
fn guide_disk_and_cylinder_view_factors_block_1() {
    use ricemath_viewfactor::{
        Error, coaxial_disks, cylinder_end_to_end, cylinder_end_to_side, cylinder_side_to_self,
    };

    // Closed cylinder, radius 1 m, height 1 m.
    let end_end = cylinder_end_to_end(1.0_f64, 1.0).unwrap();
    let end_side = cylinder_end_to_side(1.0_f64, 1.0).unwrap();
    let side_self = cylinder_side_to_self(1.0_f64, 1.0).unwrap();
    println!("end-end {end_end}, end-side {end_side}, side-self {side_self}");
    // Summation rule for one end: the two parts add to one.
    assert!((end_end + end_side - 1.0).abs() < 1e-12);
    // Equal coaxial disks with r = h are the same geometry as the cylinder ends.
    let disks = coaxial_disks(1.0_f64, 1.0, 1.0).unwrap();
    assert!((disks - end_end).abs() < 1e-12);
    assert!(side_self > 0.0 && side_self < 1.0);
    assert!(matches!(
        cylinder_end_to_end(-1.0_f64, 1.0),
        Err(Error::InvalidInput { name: "r", .. })
    ));
}

// Given the guide page sphere-view-factors.md, when its example runs, then it compiles and passes.
#[test]
fn guide_sphere_view_factors_block_1() {
    use ricemath_viewfactor::{
        Error, concentric_spheres, sphere_to_coaxial_disk, sphere_to_rectangle_corner,
    };

    // Disk of radius 1 m, sphere centre 1 m from the disk plane.
    let disk = sphere_to_coaxial_disk(1.0_f64, 1.0).unwrap();
    // Rectangle 1 m x 1 m, centre 1 m from the plane, over one corner.
    let rect = sphere_to_rectangle_corner(1.0_f64, 1.0, 1.0).unwrap();
    // Outer sphere to inner sphere: (r_inner / r_outer)^2.
    let shell = concentric_spheres(1.0_f64, 2.0).unwrap();
    println!("disk {disk}, rectangle {rect}, shell {shell}");
    assert!(disk > 0.0 && disk < 0.5);
    assert!(rect > 0.0 && rect < 0.25);
    assert!((shell - 0.25).abs() < 1e-12);
    assert!(matches!(
        concentric_spheres(2.0_f64, 1.0),
        Err(Error::InvalidInput { .. })
    ));
}

// Given the guide page strip-and-tube-view-factors.md, when its example runs, then it compiles and passes.
#[test]
fn guide_strip_and_tube_view_factors_block_1() {
    use ricemath_viewfactor::{Error, parallel_cylinders, parallel_strips, strips_common_edge};

    // Equal strips 1 m wide, 1 m apart: sqrt(1 + H^2) - H with H = h / w.
    let strips = parallel_strips(1.0_f64, 1.0).unwrap();
    assert!((strips - (2.0_f64.sqrt() - 1.0)).abs() < 1e-12);
    // Two strips of width 1 m sharing an edge, angle in radians (pi / 2).
    let edge = strips_common_edge(1.0_f64, 1.0, core::f64::consts::FRAC_PI_2).unwrap();
    // Equal cylinders of radius 0.1 m, axes 0.5 m apart.
    let tubes = parallel_cylinders(0.1_f64, 0.5).unwrap();
    println!("strips {strips}, edge {edge}, tubes {tubes}");
    assert!(edge > 0.0 && edge < 1.0 && tubes > 0.0 && tubes < 1.0);
    // An angle of zero is outside (0, pi).
    assert!(matches!(
        strips_common_edge(1.0_f64, 1.0, 0.0),
        Err(Error::InvalidInput { .. })
    ));
}

// Given the guide pages, when an example changes, then each Rust block must match a tested body.
#[test]
fn guide_rust_blocks_match_test_bodies() {
    let tests = include_str!("doc_examples.rs");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for entry in fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "md") {
            continue;
        }
        let page = fs::read_to_string(&path).unwrap();
        let blocks: Vec<_> = page.split("```rust\n").skip(1).collect();
        for block in blocks {
            let body = block.split("```").next().unwrap();
            let indented: String = body
                .lines()
                .map(|line| {
                    if line.is_empty() {
                        "\n".to_owned()
                    } else {
                        format!("    {line}\n")
                    }
                })
                .collect();
            assert!(
                tests.contains(&indented),
                "guide block must be copied verbatim"
            );
        }
    }
}

// Given the guide example, when it runs, then public API results and domain errors match.
#[test]
fn guide_differential_element_view_factors_block_1() {
    use ricemath_viewfactor::{
        Error, element_to_coaxial_disk, element_to_parallel_rectangle,
        element_to_perpendicular_rectangle, element_to_sphere,
    };

    // One consistent length unit, here metres. The element normal passes through a corner.
    let parallel = element_to_parallel_rectangle(1.0_f64, 1.0, 1.0).unwrap();
    let perpendicular = element_to_perpendicular_rectangle(1.0_f64, 1.0, 1.0).unwrap();
    assert!(parallel > 0.0 && parallel < 1.0);
    assert!(perpendicular > 0.0 && perpendicular < 1.0);
    // Disk radius equals axial distance: R^2 / (1 + R^2) = 1/2.
    assert_eq!(element_to_coaxial_disk(1.0_f64, 1.0), Ok(0.5));
    // Sphere radius 1 m, centre 2 m along the normal: (r / d)^2 = 1/4.
    assert_eq!(element_to_sphere(1.0_f64, 2.0), Ok(0.25));
    // Touching the element is outside the sphere function's domain.
    assert!(matches!(
        element_to_sphere(1.0_f64, 1.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        element_to_coaxial_disk(f64::NAN, 1.0),
        Err(Error::InvalidInput { name: "r", .. })
    ));
}

// Given the guide example, when it runs, then public API results and domain errors match.
#[test]
fn guide_reciprocity_and_summation_rule_block_1() {
    use ricemath_viewfactor::{Error, reciprocity, summation_remainder};

    // Inner sphere area 1 m², outer sphere area 4 m². Inner to outer is one.
    let outer_to_inner = reciprocity(1.0_f64, 1.0, 4.0).unwrap();
    assert_eq!(outer_to_inner, 0.25);
    // The concave outer sphere sees the inner sphere and itself.
    let outer_to_self = summation_remainder(&[outer_to_inner]).unwrap();
    assert_eq!(outer_to_self, 0.75);
    assert_eq!(summation_remainder::<f32>(&[]), Ok(1.0));
    assert_eq!(summation_remainder(&[1.0_f64]), Ok(0.0));
    // Valid individual inputs can still imply an impossible enclosure.
    assert!(matches!(
        reciprocity(1.0_f64, 4.0, 1.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        summation_remainder(&[0.75_f64, 0.5]),
        Err(Error::NoValue { .. })
    ));
}
