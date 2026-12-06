//! SVERIF-2 checks: fresh oracle points (inputs not in tests/fixtures/) and edge cases.
//!
//! `tests/sverif/generated/fresh_points.tsv` is made by `tools/sverif/fresh_points.py`. The
//! bounds follow the fixture header: `16 * eps * scale`. Fresh f32 checks use only
//! exactly representable inputs; rounded-input oracle regeneration is reported as unavailable.

mod common;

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

const K: f64 = 16.0;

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

fn scale(name: &str, a: &[f64], o: f64) -> f64 {
    match name {
        "summation_remainder" => 1.0 + a.iter().map(|x| x.abs()).sum::<f64>(),
        "crossed_strings" => (a[0] + a[1]) / (2.0 * a[2]),
        "disk_to_coaxial_annulus" => {
            coaxial_disks(a[0], a[2], a[3]).unwrap() + coaxial_disks(a[0], a[1], a[3]).unwrap()
        }
        "parallel_strips_offset" => {
            let [w, v, s, h] = [a[0], a[1], a[2], a[3]];
            ((s + v).hypot(h) + (s - w).hypot(h) + s.hypot(h) + (s + v - w).hypot(h)) / (2.0 * w)
        }
        "parallel_rectangles_offset" => {
            let mut sum = 0.0;
            for x in &a[0..2] {
                for y in &a[2..4] {
                    for u in &a[4..6] {
                        for v in &a[6..8] {
                            let (x, y) = ((u - x) / a[8], (v - y) / a[8]);
                            let (hx, hy) = (x.hypot(1.0), y.hypot(1.0));
                            sum += (x * hy * (x / hy).atan() + y * hx * (y / hx).atan()
                                - 0.5 * (x * x + y * y).ln_1p())
                            .abs();
                        }
                    }
                }
            }
            sum / (2.0 * core::f64::consts::PI * (a[1] - a[0]) * (a[3] - a[2]) / a[8].powi(2))
        }
        _ => o.abs(),
    }
}

fn replay_fresh<T: Float>() {
    let pts = points();
    assert!(pts.len() >= 60);
    let mut checked = 0;
    for (name, a, o) in &pts {
        let rounded: Vec<T> = a.iter().map(|v| T::from_f64(*v)).collect();
        if a.iter()
            .zip(&rounded)
            .any(|(x, y)| x.to_bits() != y.to_f64().to_bits())
        {
            continue;
        }
        let y = call(name, &rounded).unwrap().to_f64();
        let bound = K * T::EPSILON.to_f64() * scale(name, a, *o);
        assert!(
            (y - o).abs() <= bound,
            "{name}: got {y:e}, oracle {o:e}, bound {bound:e}"
        );
        checked += 1;
    }
    assert!(checked > 10);
    for name in pts
        .iter()
        .map(|p| &p.0)
        .collect::<std::collections::BTreeSet<_>>()
    {
        common::replay::<T, _>(name, |a| call(name, a));
    }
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
    for file in ["values.tsv", "values_f32.tsv"] {
        let fx = fs::read_to_string(format!(
            "{}/tests/fixtures/{file}",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        for (name, a, _) in points() {
            let round = |v| {
                if file == "values_f32.tsv" {
                    f32::from_f64(v).to_f64()
                } else {
                    v
                }
            };
            for row in fx.lines().filter(|l| !l.starts_with('#')).skip(1) {
                let f: Vec<_> = row.split('\t').collect();
                if f[0] != name {
                    continue;
                }
                let inputs: Vec<_> = f[1..10]
                    .iter()
                    .filter(|s| **s != "-")
                    .map(|s| round(s.parse().unwrap()).to_bits())
                    .collect();
                assert_ne!(
                    inputs,
                    a.iter().map(|v| round(*v).to_bits()).collect::<Vec<_>>(),
                    "{name}: fixture input"
                );
            }
        }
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

/// Cancellation uses the sum of absolute corner contributions, as the fixture header requires.
#[test]
fn parallel_rectangles_offset_far_field_component_bound() {
    let (_, a, o) = points()
        .into_iter()
        .find(|(n, a, _)| n == "parallel_rectangles_offset" && a[4].to_bits() == 30.0_f64.to_bits())
        .expect("far-field point");
    let y: f64 = call("parallel_rectangles_offset", &a).unwrap();
    assert!(
        (y - o).abs() <= K * f64::EPSILON * scale("parallel_rectangles_offset", &a, o),
        "got {y:e}, oracle {o:e}"
    );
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
