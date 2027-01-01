//! Executable README examples and documentation acceptance checks.

use core::{cell::RefCell, fmt::Write as _};
use std::{fs, path::Path};

/// The start of every link to a file of this repository, as the README writes it.
const BLOB: &str = "https://github.com/ricemath/ricemath-viewfactor/blob/main/";

thread_local! {
    /// The text that a README example printed in this thread.
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Returns and clears the text that a README example printed in this thread.
fn take_output() -> String {
    OUTPUT.with(RefCell::take)
}

/// Replaces `println!` in the README examples, so that a test can read what they print.
macro_rules! println {
    ($($arg:tt)*) => {
        OUTPUT.with(|out| writeln!(out.borrow_mut(), $($arg)*).unwrap())
    };
}

// Given the guide folder, when the index is read, then every guide is linked from it.
#[test]
fn guide_index_links_every_guide() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    assert!(index.contains("## Which function do I need?"));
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
        // The Languages line links to the pages of the other languages. Another row makes them.
        let text: String = text
            .lines()
            .filter(|line| !line.starts_with("**Languages:**"))
            .flat_map(|line| [line, "\n"])
            .collect();
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().unwrap();
            let file = target.split('#').next().unwrap();
            if let Some(local) = file.strip_prefix(BLOB) {
                assert!(root.join(local).is_file(), "{}: {target}", path.display());
                continue;
            }
            if file == "https://justanyone.com" {
                // The page footer that tools/check_pages.py requires.
                continue;
            }
            if file.starts_with("https://") {
                assert!(
                    path.ends_with("README.md"),
                    "external link in {}",
                    path.display()
                );
                continue;
            }
            assert!(!file.contains("://"), "external link in {}", path.display());
            assert!(
                !path.ends_with("README.md") || file.is_empty(),
                "relative link {target}"
            );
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

/// Returns the text of each fenced code block that has the tag, without the indent of the fence.
fn code_blocks(readme: &str, tag: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut current: Option<(usize, String)> = None;
    for line in readme.lines() {
        let fence = line.trim_start();
        let indent = line.len() - fence.len();
        match current.take() {
            None => {
                if fence == format!("```{tag}") {
                    current = Some((indent, String::new()));
                }
            }
            Some((cut, text)) => {
                if fence == "```" {
                    blocks.push(text);
                } else {
                    let line = if line.len() >= cut {
                        &line[cut..]
                    } else {
                        line
                    };
                    current = Some((cut, format!("{text}{line}\n")));
                }
            }
        }
    }
    blocks
}

// Given the README examples, when each one runs, then it prints the result that the README shows.
#[test]
fn readme_examples_run_and_print_the_shown_result() {
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs");
    let programs = code_blocks(readme, "rust");
    let shown = code_blocks(readme, "text");
    assert_eq!(programs.len(), EXAMPLES.len());
    assert_eq!(shown.len(), EXAMPLES.len());
    for ((program, shown), run) in programs.iter().zip(&shown).zip(EXAMPLES) {
        let indented: String = program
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
            "README block must be copied verbatim: {program}"
        );
        assert_eq!(run(), *shown, "printed result of {program}");
    }
}

// Given root exports, when the README is read, then each function has an index row and a section.
#[test]
fn readme_has_a_full_section_for_each_root_function() {
    let readme = include_str!("../README.md");
    let exports = include_str!("../src/lib.rs");
    let mut count = 0;
    for export in exports.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap();
        let Some((_, names)) = declaration.split_once('{') else {
            continue;
        };
        for name in names.trim_end_matches('}').split(',').map(str::trim) {
            // This README table documents functions; these root exports are input types.
            if name.is_empty() || matches!(name, "Rect" | "ExactNumber" | "Fraction") {
                continue;
            }
            let prefix = format!("- [`{name}`](#{name}):");
            let rows: Vec<_> = readme.lines().filter(|l| l.starts_with(&prefix)).collect();
            assert_eq!(rows.len(), 1, "index row for {name}");
            assert!(rows.iter().all(|row| row.contains("dimensionless")));
            let header = format!("\n### `{name}`\n");
            let section = readme.split_once(&header).unwrap().1;
            let section = section.split("\n## ").next().unwrap();
            let section = section.split("\n### ").next().unwrap();
            let mut from = 0;
            for label in [
                "- **In plain words:** ",
                "- **Call:**",
                "- **Inputs:**",
                "- `",
                "- **Result:** ",
                "- **Errors:**",
                "- **Example:**",
                "- **Method:** ",
            ] {
                let at = section[from..]
                    .find(label)
                    .unwrap_or_else(|| panic!("{name}: {label} missing or out of order"));
                from += at + label.len();
            }
            count += 1;
        }
    }
    assert_eq!(count, 26);
}

// BEGIN GENERATED README EXAMPLES: a verbatim copy of each README example

#[rustfmt::skip]
fn example_0() -> String {
    use ricemath_viewfactor::{
        parallel_rectangles, reciprocity, summation_remainder,
    };

    fn main() {
        // Two directly opposed squares. Each side is 1 m.
        // They are 1 m apart.
        let f12 = parallel_rectangles(1.0_f64, 1.0, 1.0).unwrap();
        // The two squares are equal, so the view factor is the
        // same in both directions.
        let f21 = reciprocity(f12, 1.0, 1.0).unwrap();
        // In a cube, the four side faces share what is left.
        let side = summation_remainder(&[f12]).unwrap() / 4.0;
        println!("F12 = {f12:.6}");
        println!("F21 = {f21:.6}");
        println!("each side face = {side:.6}");
    }
    main();
    take_output()
}

#[rustfmt::skip]
fn example_1() -> String {
    use ricemath_viewfactor::{Error, parallel_rectangles};

    fn main() {
        // A negative side is not a length, so the call gives an error.
        match parallel_rectangles(-1.0_f64, 1.0, 1.0) {
            Ok(f12) => println!("F12 = {f12:.6}"),
            Err(error @ Error::InvalidInput { .. }) => {
                println!("bad input: {error}");
            }
            Err(error) => println!("no value: {error}"),
        }
    }
    main();
    take_output()
}

fn example_2() -> String {
    use ricemath_viewfactor::reciprocity;

    let f = reciprocity(0.2_f64, 1.0, 2.0).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_3() -> String {
    use ricemath_viewfactor::summation_remainder;

    let f = summation_remainder(&[0.2_f64, 0.3]).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_4() -> String {
    use ricemath_viewfactor::parallel_rectangles;

    let f = parallel_rectangles(1.0_f64, 2.0, 1.5).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_5() -> String {
    use ricemath_viewfactor::perpendicular_rectangles;

    let f = perpendicular_rectangles(1.0_f64, 2.0, 3.0).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_6() -> String {
    use ricemath_viewfactor::coaxial_disks;

    let f = coaxial_disks(1.0_f64, 1.5, 2.0).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_7() -> String {
    use ricemath_viewfactor::disk_to_coaxial_annulus;

    let f = disk_to_coaxial_annulus(1.0_f64, 0.5, 2.0, 1.0).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_8() -> String {
    use ricemath_viewfactor::cylinder_end_to_end;

    let f = cylinder_end_to_end(0.5_f64, 1.0).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_9() -> String {
    use ricemath_viewfactor::cylinder_end_to_side;

    let f = cylinder_end_to_side(0.5_f64, 1.0).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_10() -> String {
    use ricemath_viewfactor::cylinder_side_to_end;

    let f = cylinder_side_to_end(0.5_f64, 1.0).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_11() -> String {
    use ricemath_viewfactor::cylinder_side_to_self;

    let f = cylinder_side_to_self(0.5_f64, 1.0).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_12() -> String {
    use ricemath_viewfactor::sphere_to_coaxial_disk;

    let f = sphere_to_coaxial_disk(1.0_f64, 2.0).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_13() -> String {
    use ricemath_viewfactor::sphere_to_rectangle_corner;

    let f = sphere_to_rectangle_corner(1.0_f64, 2.0, 1.5).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_14() -> String {
    use ricemath_viewfactor::concentric_spheres;

    let f = concentric_spheres(1.0_f64, 2.0).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_15() -> String {
    use ricemath_viewfactor::crossed_strings;

    let f = crossed_strings(5.0_f64, 4.0, 1.0).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_16() -> String {
    use ricemath_viewfactor::parallel_strips;

    let f = parallel_strips(1.0_f64, 1.0).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_17() -> String {
    use ricemath_viewfactor::strips_common_edge;

    let f = strips_common_edge(1.0_f64, 1.0, core::f64::consts::FRAC_PI_2).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_18() -> String {
    use ricemath_viewfactor::parallel_strips_offset;

    let f = parallel_strips_offset(1.0_f64, 1.0, 0.5, 1.0).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_19() -> String {
    use ricemath_viewfactor::parallel_cylinders;

    let f = parallel_cylinders(1.0_f64, 3.0).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_20() -> String {
    use ricemath_viewfactor::concentric_cylinders;

    let f = concentric_cylinders(1.0_f64, 2.0).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_21() -> String {
    use ricemath_viewfactor::plane_to_tube_row;

    let f = plane_to_tube_row(0.05_f64, 0.1).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_22() -> String {
    use ricemath_viewfactor::strip_to_cylinder;

    let f = strip_to_cylinder(1.0_f64, -1.0, 1.0, 3.0).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_23() -> String {
    use ricemath_viewfactor::element_to_parallel_rectangle;

    let f = element_to_parallel_rectangle(1.0_f64, 2.0, 1.5).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_24() -> String {
    use ricemath_viewfactor::element_to_perpendicular_rectangle;

    let f = element_to_perpendicular_rectangle(1.0_f64, 2.0, 1.5).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_25() -> String {
    use ricemath_viewfactor::element_to_coaxial_disk;

    let f = element_to_coaxial_disk(1.0_f64, 2.0).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_26() -> String {
    use ricemath_viewfactor::element_to_sphere;

    let f = element_to_sphere(1.0_f64, 3.0).unwrap();
    println!("{f:.6}");
    take_output()
}

fn example_27() -> String {
    use ricemath_viewfactor::{Rect, parallel_rectangles_offset};

    let a = Rect {
        x0: 0.0_f64,
        x1: 1.0,
        y0: 0.0,
        y1: 1.0,
    };
    let b = Rect {
        x0: 0.5,
        x1: 1.5,
        y0: 0.0,
        y1: 1.0,
    };
    let f = parallel_rectangles_offset(a, b, 1.0).unwrap();
    println!("{f:.6}");
    take_output()
}

/// The README examples, in the order of the README.
const EXAMPLES: [fn() -> String; 28] = [
    example_0, example_1, example_2, example_3, example_4, example_5, example_6, example_7,
    example_8, example_9, example_10, example_11, example_12, example_13, example_14, example_15,
    example_16, example_17, example_18, example_19, example_20, example_21, example_22, example_23,
    example_24, example_25, example_26, example_27,
];

// END GENERATED README EXAMPLES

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

#[path = "doc_examples/sverif_audit.rs"]
mod sverif_audit;
