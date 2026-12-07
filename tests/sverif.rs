//! SVERIF-2 checks: fresh oracle points (inputs not in tests/fixtures/) and edge cases.
//!
//! `tests/sverif/generated/fresh_points.tsv` is made by `tools/sverif/fresh_points.py`. The
//! bounds follow the fixture headers: `k * eps * scale`. Both types use
//! independently rounded inputs, including component scales and numpy mirror bounds.
mod common;
use ricemath_viewfactor::cylinder_enclosure::{
    coaxial_cylinders_inner_to_outer, coaxial_cylinders_outer_to_end,
    coaxial_cylinders_outer_to_inner, coaxial_cylinders_outer_to_self,
};
use ricemath_viewfactor::disk_pairs::{annulus_to_coaxial_annulus, annulus_to_coaxial_disk};
use ricemath_viewfactor::element_views::{
    element_to_parallel_annulus_offset, element_to_parallel_disk_offset,
    element_to_parallel_rectangle_offset, element_to_perpendicular_rectangle_offset,
};
use ricemath_viewfactor::offset_rectangles::perpendicular_rectangles_offset;
use ricemath_viewfactor::offset_rectangles::{Rect, parallel_rectangles_offset};
use ricemath_viewfactor::relations::{
    gray_enclosure_heat_flows, reradiating_exchange, shielded_plates_exchange, two_surface_exchange,
};
use ricemath_viewfactor::sphere_views::{
    sphere_to_coaxial_annulus, sphere_to_parallel_rectangle_offset, sphere_to_triangle,
};
use ricemath_viewfactor::tubes_2d::parallel_cylinders_unequal;
use ricemath_viewfactor::{
    Error, Float, coaxial_disks, concentric_cylinders, concentric_spheres, crossed_strings,
    cylinder_end_to_end, cylinder_end_to_side, cylinder_side_to_end, cylinder_side_to_self,
    disk_to_coaxial_annulus, element_to_coaxial_disk, element_to_parallel_rectangle,
    element_to_perpendicular_rectangle, element_to_sphere, parallel_cylinders, parallel_rectangles,
    parallel_strips, parallel_strips_offset, perpendicular_rectangles, plane_to_tube_row,
    reciprocity, sphere_to_coaxial_disk, sphere_to_rectangle_corner, strip_to_cylinder,
    strips_common_edge, summation_remainder,
};
use std::fs;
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
        "annulus_to_coaxial_disk" => annulus_to_coaxial_disk(a[0], a[1], a[2], a[3]),
        "annulus_to_coaxial_annulus" => annulus_to_coaxial_annulus(a[0], a[1], a[2], a[3], a[4]),
        "coaxial_cylinders_outer_to_inner" => coaxial_cylinders_outer_to_inner(a[0], a[1], a[2]),
        "coaxial_cylinders_inner_to_outer" => coaxial_cylinders_inner_to_outer(a[0], a[1], a[2]),
        "coaxial_cylinders_outer_to_self" => coaxial_cylinders_outer_to_self(a[0], a[1], a[2]),
        "coaxial_cylinders_outer_to_end" => coaxial_cylinders_outer_to_end(a[0], a[1], a[2]),
        "element_to_parallel_rectangle_offset" => {
            element_to_parallel_rectangle_offset(a[0], a[1], a[2], a[3], a[4])
        }
        "element_to_perpendicular_rectangle_offset" => {
            element_to_perpendicular_rectangle_offset(a[0], a[1], a[2], a[3], a[4])
        }
        "element_to_parallel_disk_offset" => element_to_parallel_disk_offset(a[0], a[1], a[2]),
        "element_to_parallel_annulus_offset" => {
            element_to_parallel_annulus_offset(a[0], a[1], a[2], a[3])
        }
        "sphere_to_parallel_rectangle_offset" => {
            sphere_to_parallel_rectangle_offset(a[0], a[1], a[2], a[3], a[4])
        }
        "sphere_to_coaxial_annulus" => sphere_to_coaxial_annulus(a[0], a[1], a[2]),
        "sphere_to_triangle" => {
            sphere_to_triangle([a[0], a[1], a[2]], [a[3], a[4], a[5]], [a[6], a[7], a[8]])
        }
        "perpendicular_rectangles_offset" => {
            perpendicular_rectangles_offset(rect(&a[0..4]), rect(&a[4..8]))
        }
        "parallel_cylinders_unequal" => parallel_cylinders_unequal(a[0], a[1], a[2]),
        "two_surface_exchange" => two_surface_exchange(a[0], a[1], a[2], a[3], a[4]),
        "reradiating_exchange" => reradiating_exchange(a[0], a[1], a[2], a[3], a[4]),
        "shielded_plates_exchange" => {
            shielded_plates_exchange(a[0], a[1], a[2], a[3].to_f64().to_string().parse().unwrap())
        }
        other => panic!("unknown function {other}"),
    }
}
/// One generated reference, with exact type-rounded arguments and per-component bounds.
struct Point {
    name: String,
    args: Vec<f64>,
    oracle: Vec<f64>,
    scale: f64,
    k: f64,
    cross: Vec<f64>,
}
fn numbers(text: &str) -> Vec<f64> {
    text.split(',').map(|s| s.parse().unwrap()).collect()
}
fn points<T: Float>() -> Vec<Point> {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py v2 "));
    let tag = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .filter_map(|l| {
            let f: Vec<_> = l.split('\t').collect();
            assert_eq!(f.len(), 7, "bad row {l:?}");
            (f[1] == tag).then(|| Point {
                name: f[0].into(),
                args: numbers(f[2]),
                oracle: numbers(f[3]),
                scale: f[4].parse().unwrap(),
                k: f[5].parse().unwrap(),
                cross: if f[6] == "-" {
                    Vec::new()
                } else {
                    numbers(f[6])
                },
            })
        })
        .collect()
}
fn outputs<T: Float>(name: &str, a: &[T]) -> Result<Vec<T>, Error> {
    if name == "gray_enclosure_heat_flows" {
        let mut work = [T::ZERO; 6];
        let mut q = [T::ZERO; 2];
        gray_enclosure_heat_flows(2, &a[..4], &a[4..6], &a[6..8], &a[8..10], &mut work, &mut q)?;
        Ok(q.to_vec())
    } else {
        call(name, a).map(|v| vec![v])
    }
}
fn replay_fresh<T: Float>() {
    let mut counts = std::collections::BTreeMap::new();
    let mut crosses = 0;
    for p in points::<T>() {
        let a: Vec<T> = p.args.iter().map(|v| T::from_f64(*v)).collect();
        for (&x, y) in p.args.iter().zip(&a) {
            assert_eq!(
                x.to_bits(),
                y.to_f64().to_bits(),
                "oracle must use rounded inputs"
            );
        }
        assert!(p.scale.is_finite() && p.scale > 0.0 && p.k >= 16.0);
        let y = outputs(&p.name, &a).unwrap();
        assert_eq!(y.len(), p.oracle.len());
        let bound = p.k * T::EPSILON.to_f64() * p.scale;
        for (i, (&y, &o)) in y.iter().zip(&p.oracle).enumerate() {
            assert!(
                (y.to_f64() - o).abs() <= bound,
                "{} {:?}: got {:e}, oracle {o:e}, bound {bound:e}",
                p.name,
                a,
                y.to_f64()
            );
            if !p.cross.is_empty() {
                assert_eq!(p.cross.len(), p.oracle.len());
                let x = p.cross[i];
                assert!((x - o).abs() <= 1e-6 * p.scale);
                assert!((y.to_f64() - x).abs() <= bound + (x - o).abs());
                crosses += 1;
            }
        }
        *counts.entry(p.name).or_insert(0) += 1;
    }
    assert_eq!(counts.len(), 45);
    for (name, count) in counts {
        assert!(count >= 3, "{name}: only {count} fresh points");
    }
    assert!(crosses >= 30, "independent integral/solve routes must run");
    // Replay the original fixtures too, using the shared helper required by AGENTS.md.
    for name in ["parallel_rectangles", "coaxial_disks", "reciprocity"] {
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

fn fresh_inputs<T: Float>() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut paths = vec![root.join("fixtures").join(if T::MANTISSA_DIGITS == 53 {
        "values.tsv"
    } else {
        "values_f32.tsv"
    })];
    paths.extend(
        fs::read_dir(root.join("data"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| {
                let name = p.file_name().unwrap().to_str().unwrap();
                name.ends_with(".tsv") && name.ends_with("_f32.tsv") == (T::MANTISSA_DIGITS == 24)
            }),
    );
    let bits = |v: f64| T::from_f64(v).to_f64().to_bits();
    let mut existing = std::collections::BTreeSet::new();
    for path in paths {
        let text = fs::read_to_string(path).unwrap();
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let header: Vec<_> = lines.next().unwrap().split('\t').collect();
        let col = |key| header.iter().position(|&v| v == key).unwrap();
        for line in lines {
            let row: Vec<_> = line.split('\t').collect();
            let name = row[col("function")];
            let columns: Vec<usize> = if name == "gray_enclosure_heat_flows" {
                ["f", "area", "emissivity", "eb"].map(col).to_vec()
            } else if header.contains(&"r_inner") {
                ["r_inner", "r_outer", "l"].map(col).to_vec()
            } else {
                header
                    .iter()
                    .enumerate()
                    .filter_map(|(i, key)| {
                        key.strip_prefix('a')
                            .and_then(|v| v.parse::<usize>().ok())
                            .map(|_| i)
                    })
                    .collect()
            };
            let mut args: Vec<_> = columns
                .iter()
                .flat_map(|&i| row[i].split(','))
                .filter(|&v| v != "-" && !v.is_empty())
                .map(|v| bits(v.parse().unwrap()))
                .collect();
            if name == "annulus_to_coaxial_disk" {
                args.truncate(4);
            }
            existing.insert((name.to_string(), args));
        }
    }
    let mut seen = std::collections::BTreeSet::new();
    for p in points::<T>() {
        let key = (p.name.clone(), p.args.iter().map(|&v| bits(v)).collect());
        assert!(!existing.contains(&key), "{}: fixture input", p.name);
        assert!(seen.insert(key), "duplicate fresh point");
    }
}
#[test]
fn fresh_points_are_not_fixture_rows() {
    fresh_inputs::<f64>();
    fresh_inputs::<f32>();
}
#[test]
fn all_functions_have_three_fresh_points() {
    for pts in [points::<f64>(), points::<f32>()] {
        let mut counts = std::collections::BTreeMap::new();
        for p in pts {
            *counts.entry(p.name).or_insert(0) += 1;
        }
        assert_eq!(counts.len(), 45);
        assert!(counts.values().all(|count| *count >= 3));
    }
}
fn nonfinite_inputs<T: Float>() {
    let mut seen = std::collections::BTreeSet::new();
    for p in points::<T>() {
        if !seen.insert(p.name.clone()) {
            continue;
        }
        for i in 0..p.args.len() {
            // The shield count is an integer rather than a float API argument; a5 is padding.
            if p.name == "shielded_plates_exchange" && i >= 3 {
                continue;
            }
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut a: Vec<_> = p.args.iter().map(|&v| T::from_f64(v)).collect();
                a[i] = T::from_f64(bad);
                assert!(
                    matches!(outputs(&p.name, &a), Err(Error::InvalidInput { .. })),
                    "{} argument {i}",
                    p.name
                );
            }
        }
    }
}
#[test]
fn every_float_argument_rejects_nonfinite_inputs() {
    nonfinite_inputs::<f64>();
    nonfinite_inputs::<f32>();
}
