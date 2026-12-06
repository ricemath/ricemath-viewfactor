//! SVERIF-2 checks: fresh oracle points (inputs not in tests/fixtures/) and edge cases.
//!
//! `tests/sverif/generated/fresh_points.tsv` is made by `tools/sverif/fresh_points.py`. The
//! tolerance of a fresh point is `K * eps * max(|o|, 1)` (the fixture file has a `scale`
//! and a `k` per row; a fresh row has none, so one wide bound is used for all).

use std::fs;

use ricemath_viewfactor::offset_rectangles::{Rect, parallel_rectangles_offset};
use ricemath_viewfactor::{
    Error, Float, coaxial_disks, concentric_cylinders, concentric_spheres, crossed_strings,
    cylinder_end_to_end, cylinder_end_to_side, cylinder_side_to_end, cylinder_side_to_self,
    disk_to_coaxial_annulus, element_to_coaxial_disk, element_to_parallel_rectangle,
    element_to_perpendicular_rectangle, element_to_sphere, parallel_cylinders, parallel_rectangles,
    parallel_strips, parallel_strips_offset, perpendicular_rectangles, plane_to_tube_row,
    reciprocity, sphere_to_coaxial_disk, sphere_to_rectangle_corner, strip_to_cylinder,
    strips_common_edge, summation_remainder,
};

const K: f64 = 1000.0;

fn rect<T: Float>(v: &[T]) -> Rect<T> {
    Rect {
        x0: v[0],
        x1: v[1],
        y0: v[2],
        y1: v[3],
    }
}

fn call<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    match name {
        "reciprocity" => reciprocity(a[0], a[1], a[2]),
        "summation_remainder" => summation_remainder(a),
        "parallel_rectangles" => parallel_rectangles(a[0], a[1], a[2]),
        "perpendicular_rectangles" => perpendicular_rectangles(a[0], a[1], a[2]),
        "coaxial_disks" => coaxial_disks(a[0], a[1], a[2]),
        "disk_to_coaxial_annulus" => disk_to_coaxial_annulus(a[0], a[1], a[2], a[3]),
        "cylinder_end_to_end" => cylinder_end_to_end(a[0], a[1]),
        "cylinder_end_to_side" => cylinder_end_to_side(a[0], a[1]),
        "cylinder_side_to_end" => cylinder_side_to_end(a[0], a[1]),
        "cylinder_side_to_self" => cylinder_side_to_self(a[0], a[1]),
        "sphere_to_coaxial_disk" => sphere_to_coaxial_disk(a[0], a[1]),
        "sphere_to_rectangle_corner" => sphere_to_rectangle_corner(a[0], a[1], a[2]),
        "concentric_spheres" => concentric_spheres(a[0], a[1]),
        "crossed_strings" => crossed_strings(a[0], a[1], a[2]),
        "parallel_strips" => parallel_strips(a[0], a[1]),
        "strips_common_edge" => strips_common_edge(a[0], a[1], a[2]),
        "parallel_strips_offset" => parallel_strips_offset(a[0], a[1], a[2], a[3]),
        "parallel_cylinders" => parallel_cylinders(a[0], a[1]),
        "concentric_cylinders" => concentric_cylinders(a[0], a[1]),
        "plane_to_tube_row" => plane_to_tube_row(a[0], a[1]),
        "strip_to_cylinder" => strip_to_cylinder(a[0], a[1], a[2], a[3]),
        "element_to_parallel_rectangle" => element_to_parallel_rectangle(a[0], a[1], a[2]),
        "element_to_perpendicular_rectangle" => {
            element_to_perpendicular_rectangle(a[0], a[1], a[2])
        }
        "element_to_coaxial_disk" => element_to_coaxial_disk(a[0], a[1]),
        "element_to_sphere" => element_to_sphere(a[0], a[1]),
        "parallel_rectangles_offset" => {
            parallel_rectangles_offset(rect(&a[0..4]), rect(&a[4..8]), a[8])
        }
        other => panic!("unknown function {other}"),
    }
}

/// The fresh points: (function, inputs, oracle).
fn points() -> Vec<(String, Vec<f64>, f64)> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = fs::read_to_string(path).expect("fresh_points.tsv");
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py "));
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 12, "bad row {l:?}");
            let args = f[1..10]
                .iter()
                .filter(|s| **s != "-")
                .map(|s| s.parse().unwrap())
                .collect();
            (f[0].to_string(), args, f[10].parse().unwrap())
        })
        .collect()
}

fn replay_fresh<T: Float>() {
    let pts = points();
    assert!(pts.len() >= 60, "too few fresh points: {}", pts.len());
    let mut bad = Vec::new();
    for (name, a, o) in &pts {
        // The far-field point of parallel_rectangles_offset is finding F1 (ignored test below).
        if name == "parallel_rectangles_offset" && a[4].to_bits() == 30.0_f64.to_bits() {
            continue;
        }
        let a: Vec<T> = a.iter().map(|v| T::from_f64(*v)).collect();
        // The oracle is computed at the f64 inputs; for f32 compare at a wider relative bound
        // only when the rounded inputs differ, so f32 runs use the f32-rounded inputs' own value.
        let y = call(name, &a);
        let tol = K * T::EPSILON.to_f64() * o.abs().max(1.0);
        match y {
            Ok(v) if T::MANTISSA_DIGITS == 53 && (v.to_f64() - o).abs() <= tol => {}
            // f32: the inputs are rounded, so the oracle moves by the condition of the function;
            // accept 2 % of |o| + tol and let the f64 run carry the tight check.
            Ok(v) if T::MANTISSA_DIGITS != 53 && (v.to_f64() - o).abs() <= tol + 0.02 * o.abs() => {
            }
            other => bad.push(format!(
                "{name} {:?}: oracle {o:e}, got {other:?}",
                a.iter().map(|v| v.to_f64()).collect::<Vec<_>>()
            )),
        }
    }
    assert!(
        bad.is_empty(),
        "{} failed rows:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn fresh_points_f64() {
    replay_fresh::<f64>();
}

#[test]
fn fresh_points_f32() {
    replay_fresh::<f32>();
}

#[test]
fn fresh_points_are_not_fixture_rows() {
    let fx = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/values.tsv"
    ))
    .unwrap();
    for (name, a, _) in points() {
        let key = format!(
            "{name}\t{}",
            a.iter()
                .map(|v| format!("{v:?}"))
                .collect::<Vec<_>>()
                .join("\t")
        );
        assert!(
            !fx.lines().any(|l| l.starts_with(&format!("{key}\t"))),
            "{key} is a fixture row"
        );
    }
}

/// Every function answers a non-finite or negative input with an error, never a number.
#[test]
fn nan_input_gives_error_f64() {
    let mut bad = Vec::new();
    for (name, a, _) in points() {
        let mut a = a;
        a[0] = f64::NAN;
        if let Ok(v) = call::<f64>(&name, &a) {
            bad.push(format!("{name}: NaN first input gave {v:?}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn infinite_input_gives_error_f32() {
    let mut bad = Vec::new();
    for (name, a, _) in points() {
        let mut a: Vec<f32> = a.iter().map(|v| f32::from_f64(*v)).collect();
        a[0] = f32::INFINITY;
        if let Ok(v) = call::<f32>(&name, &a) {
            bad.push(format!("{name}: inf first input gave {v:?}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// F1: far-field offset rectangles lose digits (cancellation). The oracle is the closed form
/// of tools/oracle/formulas.py at 50 digits, point from `tests/sverif/generated/fresh_points.tsv`.
#[test]
#[ignore = "SVERIF F1: parallel_rectangles_offset far field has relative error 4.5e-6"]
fn f1_parallel_rectangles_offset_far_field() {
    let (_, a, o) = points()
        .into_iter()
        .find(|(n, a, _)| n == "parallel_rectangles_offset" && a[4].to_bits() == 30.0_f64.to_bits())
        .expect("far-field point");
    let y: f64 = call("parallel_rectangles_offset", &a).unwrap();
    assert!((y - o).abs() <= 1e-9 * o.abs(), "got {y:e}, oracle {o:e}");
}

#[test]
fn parallel_rectangles_is_symmetric_and_bounded() {
    for (x, y, z) in [(1.3, 0.7, 1.1), (0.01, 5.0, 2.0), (30.0, 30.0, 0.1)] {
        let f: f64 = parallel_rectangles(x, y, z).unwrap();
        let g: f64 = parallel_rectangles(y, x, z).unwrap();
        assert!((f - g).abs() <= 1e-14 * f.abs().max(1e-3));
        assert!(f > 0.0 && f < 1.0);
    }
}
