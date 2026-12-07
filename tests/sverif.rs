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
                p.extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("tsv"))
                    && name.ends_with("_f32.tsv") == (T::MANTISSA_DIGITS == 24)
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

/// Adjacent values are constructed in the tested type before widening to the table format.
fn neighbor<T: Float>(x: f64, up: bool) -> f64 {
    if T::MANTISSA_DIGITS == 53 {
        if x == 0.0 {
            return if up {
                f64::from_bits(1)
            } else {
                -f64::from_bits(1)
            };
        }
        let bits = x.to_bits();
        f64::from_bits(if up == (x > 0.0) { bits + 1 } else { bits - 1 })
    } else {
        let x = f32::from_f64(x);
        if x == 0.0 {
            return f64::from(if up {
                f32::from_bits(1)
            } else {
                -f32::from_bits(1)
            });
        }
        let bits = x.to_bits();
        f64::from(f32::from_bits(if up == (x > 0.0) {
            bits + 1
        } else {
            bits - 1
        }))
    }
}
fn invalid<T: Float>(name: &str, a: &[f64], field: &str) {
    let a: Vec<T> = a.iter().map(|&v| T::from_f64(v)).collect();
    assert!(
        matches!(outputs(name, &a), Err(Error::InvalidInput { name, .. }) if name == field),
        "{name} {a:?}: expected InvalidInput:{field}, got {:?}",
        outputs(name, &a)
    );
}
fn accepted<T: Float>(name: &str, a: &[f64]) {
    let a: Vec<T> = a.iter().map(|&v| T::from_f64(v)).collect();
    let y = outputs(name, &a).unwrap_or_else(|e| panic!("{name} {a:?}: {e}"));
    assert!(y.iter().all(|v| v.is_finite()));
}
type Endpoint = (&'static str, &'static [f64], usize, f64, bool, &'static str);
const ENDPOINTS: &[Endpoint] = &[
    (
        "disk_to_coaxial_annulus",
        &[1., 0.5, 0.5, 1.],
        2,
        0.5,
        false,
        "r_outer",
    ),
    (
        "annulus_to_coaxial_disk",
        &[0.5, 0.5, 1., 1.],
        1,
        0.5,
        false,
        "r_outer",
    ),
    (
        "annulus_to_coaxial_annulus",
        &[0.5, 0.5, 0.25, 1., 1.],
        1,
        0.5,
        false,
        "r1_outer",
    ),
    (
        "annulus_to_coaxial_annulus",
        &[0.25, 1., 0.5, 0.5, 1.],
        3,
        0.5,
        false,
        "r2_outer",
    ),
    ("concentric_spheres", &[0.5, 0.5], 1, 0.5, false, "r_outer"),
    (
        "concentric_cylinders",
        &[0.5, 0.5],
        1,
        0.5,
        false,
        "r_outer",
    ),
    ("element_to_sphere", &[0.5, 0.5], 1, 0.5, false, "d"),
    ("parallel_cylinders", &[0.5, 1.], 1, 1., true, "d"),
    (
        "parallel_cylinders_unequal",
        &[0.25, 0.75, 1.],
        2,
        1.,
        true,
        "d",
    ),
    ("plane_to_tube_row", &[1., 1.], 1, 1., true, "s"),
    (
        "strip_to_cylinder",
        &[0.5, -0.5, -0.5, 1.],
        2,
        -0.5,
        false,
        "b2",
    ),
    (
        "strip_to_cylinder",
        &[0.5, -0.5, 0.5, 0.5],
        3,
        0.5,
        false,
        "c",
    ),
    (
        "element_to_parallel_annulus_offset",
        &[0.5, 0.5, 1., 0.25],
        1,
        0.5,
        false,
        "r_outer",
    ),
    (
        "sphere_to_coaxial_annulus",
        &[0.5, 0.5, 1.],
        1,
        0.5,
        false,
        "r_outer",
    ),
    (
        "coaxial_cylinders_outer_to_inner",
        &[0.5, 0.5, 1.],
        1,
        0.5,
        false,
        "r_outer",
    ),
    (
        "coaxial_cylinders_inner_to_outer",
        &[0.5, 0.5, 1.],
        1,
        0.5,
        false,
        "r_outer",
    ),
    (
        "coaxial_cylinders_outer_to_self",
        &[0.5, 0.5, 1.],
        1,
        0.5,
        false,
        "r_outer",
    ),
    (
        "coaxial_cylinders_outer_to_end",
        &[0.5, 0.5, 1.],
        1,
        0.5,
        false,
        "r_outer",
    ),
    (
        "parallel_rectangles_offset",
        &[0.5, 0.5, 0., 1., 0., 1., 0., 1., 1.],
        1,
        0.5,
        false,
        "r1",
    ),
    (
        "parallel_rectangles_offset",
        &[0., 1., 0.5, 0.5, 0., 1., 0., 1., 1.],
        3,
        0.5,
        false,
        "r1",
    ),
    (
        "parallel_rectangles_offset",
        &[0., 1., 0., 1., 0.5, 0.5, 0., 1., 1.],
        5,
        0.5,
        false,
        "r2",
    ),
    (
        "parallel_rectangles_offset",
        &[0., 1., 0., 1., 0., 1., 0.5, 0.5, 1.],
        7,
        0.5,
        false,
        "r2",
    ),
    (
        "perpendicular_rectangles_offset",
        &[0.5, 0.5, 0., 1., 0., 1., 0., 1.],
        1,
        0.5,
        false,
        "r1",
    ),
    (
        "perpendicular_rectangles_offset",
        &[0., 1., 0.5, 0.5, 0., 1., 0., 1.],
        3,
        0.5,
        false,
        "r1",
    ),
    (
        "perpendicular_rectangles_offset",
        &[0., 1., 0., 1., 0.5, 0.5, 0., 1.],
        5,
        0.5,
        false,
        "r2",
    ),
    (
        "perpendicular_rectangles_offset",
        &[0., 1., 0., 1., 0., 1., 0.5, 0.5],
        7,
        0.5,
        false,
        "r2",
    ),
    (
        "element_to_parallel_rectangle_offset",
        &[0.5, 0.5, 0., 1., 1.],
        1,
        0.5,
        false,
        "x1",
    ),
    (
        "element_to_parallel_rectangle_offset",
        &[0., 1., 0.5, 0.5, 1.],
        3,
        0.5,
        false,
        "y1",
    ),
    (
        "element_to_perpendicular_rectangle_offset",
        &[1., 0.5, 0.5, 0., 1.],
        2,
        0.5,
        false,
        "y1",
    ),
    (
        "element_to_perpendicular_rectangle_offset",
        &[1., 0., 1., 0.5, 0.5],
        4,
        0.5,
        false,
        "z1",
    ),
    (
        "sphere_to_parallel_rectangle_offset",
        &[0.5, 0.5, 0., 1., 1.],
        1,
        0.5,
        false,
        "x1",
    ),
    (
        "sphere_to_parallel_rectangle_offset",
        &[0., 1., 0.5, 0.5, 1.],
        3,
        0.5,
        false,
        "y1",
    ),
];

/// Probe every radius-order, contact and coordinate-order predicate at three adjacent values.
fn ordered_endpoints<T: Float>() {
    for &(name, args, index, endpoint, inclusive, field) in ENDPOINTS {
        let mut a = args.to_vec();
        a[index] = neighbor::<T>(endpoint, false);
        invalid::<T>(name, &a, field);
        a[index] = endpoint;
        if inclusive {
            accepted::<T>(name, &a);
        } else {
            invalid::<T>(name, &a, field);
        }
        a[index] = neighbor::<T>(endpoint, true);
        accepted::<T>(name, &a);
    }
}
#[test]
fn range_predicates_and_adjacent_endpoints() {
    ordered_endpoints::<f64>();
    ordered_endpoints::<f32>();
}

fn scalar_rules(name: &str) -> &str {
    match name {
        "reciprocity" => "UPP",
        "summation_remainder" => "UUUU",
        "disk_to_coaxial_annulus" => "PNRP",
        "annulus_to_coaxial_disk" => "NRPP",
        "annulus_to_coaxial_annulus" => "NRNRP",
        "concentric_spheres"
        | "concentric_cylinders"
        | "element_to_sphere"
        | "parallel_cylinders"
        | "plane_to_tube_row" => "PR",
        "parallel_cylinders_unequal" => "PPR",
        "coaxial_cylinders_outer_to_inner"
        | "coaxial_cylinders_inner_to_outer"
        | "coaxial_cylinders_outer_to_self"
        | "coaxial_cylinders_outer_to_end" => "PRP",
        "strips_common_edge" => "PPA",
        "parallel_strips_offset" => "PPFP",
        "strip_to_cylinder" => "PFFR",
        "element_to_parallel_rectangle_offset" | "sphere_to_parallel_rectangle_offset" => "FFFFP",
        "element_to_perpendicular_rectangle_offset" => "PFFNR",
        "element_to_parallel_disk_offset" => "PPN",
        "element_to_parallel_annulus_offset" => "PRPN",
        "sphere_to_coaxial_annulus" => "NRP",
        "sphere_to_triangle" => "FFFFFFFFF",
        "parallel_rectangles_offset" => "FFFFFFFFP",
        "perpendicular_rectangles_offset" => "NFFFNFFF",
        "two_surface_exchange" | "reradiating_exchange" => "EEPPE",
        "shielded_plates_exchange" => "EEERR",
        "gray_enclosure_heat_flows" => "RRRRPPEENN",
        _ => "PPP",
    }
}

fn scalar_neighbors<T: Float>(p: &Point, i: usize, rule: char) {
    let mut a = p.args.clone();
    a[i] = neighbor::<T>(0., false);
    let values: Vec<_> = a.iter().map(|&v| T::from_f64(v)).collect();
    assert!(matches!(
        outputs(&p.name, &values),
        Err(Error::InvalidInput { .. })
    ));
    a[i] = neighbor::<T>(0., true);
    let values: Vec<_> = a.iter().map(|&v| T::from_f64(v)).collect();
    assert!(
        !matches!(outputs(&p.name, &values), Err(Error::InvalidInput { .. })),
        "{} tiny {i}",
        p.name
    );
    if matches!(rule, 'E' | 'U') {
        for endpoint in [1., neighbor::<T>(1., false)] {
            a[i] = endpoint;
            let values: Vec<_> = a.iter().map(|&v| T::from_f64(v)).collect();
            assert!(!matches!(
                outputs(&p.name, &values),
                Err(Error::InvalidInput { .. })
            ));
        }
    }
}

fn check_scalar_rules<T: Float>(p: &Point, rules: &str) {
    for (i, rule) in rules.chars().take(p.args.len()).enumerate() {
        if matches!(rule, 'R' | 'F') {
            continue;
        }
        scalar_neighbors::<T>(p, i, rule);
        let mut a = p.args.clone();
        a[i] = -1.;
        let values: Vec<_> = a.iter().map(|&v| T::from_f64(v)).collect();
        assert!(
            matches!(outputs(&p.name, &values), Err(Error::InvalidInput { .. })),
            "{} negative {i}",
            p.name
        );
        for zero in [0.0, -0.0] {
            a[i] = zero;
            let values: Vec<_> = a.iter().map(|&v| T::from_f64(v)).collect();
            let result = outputs(&p.name, &values);
            if matches!(rule, 'P' | 'E' | 'A') {
                assert!(
                    matches!(result, Err(Error::InvalidInput { .. })),
                    "{} zero {i}",
                    p.name
                );
            } else {
                assert!(
                    !matches!(result, Err(Error::InvalidInput { .. })),
                    "{} zero {i}: {result:?}",
                    p.name
                );
            }
        }
        if matches!(rule, 'E' | 'U') {
            a[i] = neighbor::<T>(1., true);
            let values: Vec<_> = a.iter().map(|&v| T::from_f64(v)).collect();
            assert!(matches!(
                outputs(&p.name, &values),
                Err(Error::InvalidInput { .. })
            ));
        }
    }
}

fn scalar_endpoints<T: Float>() {
    // P: positive; N: nonnegative; E: (0,1]; U: [0,1]; F: signed coordinate.
    // Ordered coordinates/radii are tested separately above.
    for p in points::<T>() {
        let rules = scalar_rules(&p.name);
        check_scalar_rules::<T>(&p, rules);
    }
    let pi = T::PI.to_f64();
    invalid::<T>("strips_common_edge", &[1., 1., pi], "angle");
    invalid::<T>(
        "strips_common_edge",
        &[1., 1., neighbor::<T>(pi, true)],
        "angle",
    );
    accepted::<T>("strips_common_edge", &[1., 1., neighbor::<T>(pi, false)]);
    accepted::<T>("strips_common_edge", &[1., 1., neighbor::<T>(0., true)]);
    // Both variants are observable publicly; range failure and valid-input arithmetic differ.
    assert!(matches!(
        reciprocity(T::ONE, T::TWO, T::ONE),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        crossed_strings(T::ONE, T::TWO, T::ONE),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        summation_remainder(&[T::ONE, T::ONE]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        two_surface_exchange(T::ONE, T::ONE, T::TWO, T::ONE, T::ONE),
        Err(Error::NoValue { .. })
    ));
}
#[test]
fn scalar_bounds_and_both_error_variants() {
    scalar_endpoints::<f64>();
    scalar_endpoints::<f32>();
}

fn network_result<T: Float>(
    n: usize,
    f: &[T],
    area: &[T],
    e: &[T],
    eb: &[T],
    work_len: usize,
    q_len: usize,
) -> Result<Vec<T>, Error> {
    let mut work = vec![T::ZERO; work_len];
    let mut q = vec![T::ZERO; q_len];
    gray_enclosure_heat_flows(n, f, area, e, eb, &mut work, &mut q)?;
    Ok(q)
}
fn network_boundaries<T: Float>() {
    let one = T::ONE;
    for (n, f, area, e, eb, work, q, field) in [
        (0, vec![], vec![], vec![], vec![], 0, 0, "n"),
        (usize::MAX, vec![], vec![], vec![], vec![], 0, 0, "f"),
        (1, vec![], vec![one], vec![one], vec![one], 2, 1, "f"),
        (1, vec![one], vec![], vec![one], vec![one], 2, 1, "area"),
        (
            1,
            vec![one],
            vec![one],
            vec![],
            vec![one],
            2,
            1,
            "emissivity",
        ),
        (1, vec![one], vec![one], vec![one], vec![], 2, 1, "eb"),
        (1, vec![one], vec![one], vec![one], vec![one], 1, 1, "work"),
        (1, vec![one], vec![one], vec![one], vec![one], 2, 0, "q"),
        (1, vec![one], vec![one], vec![one], vec![one], 2, 2, "q"),
    ] {
        assert!(matches!(network_result(n, &f, &area, &e, &eb, work, q),
            Err(Error::InvalidInput { name, .. }) if name == field));
    }
    let endpoint = 1. - 1. / 1024.;
    for (f, valid) in [
        (neighbor::<T>(endpoint, false), false),
        (endpoint, true),
        (neighbor::<T>(endpoint, true), true),
        (1., true),
    ] {
        let result = network_result(1, &[T::from_f64(f)], &[one], &[one], &[one], 2, 1);
        assert_eq!(
            result.is_ok(),
            valid,
            "network row endpoint {f}: {result:?}"
        );
    }
    // Row sums above one use two individually admissible entries.
    let endpoint = 1. / 1024.;
    for (extra, valid) in [
        (neighbor::<T>(endpoint, false), true),
        (endpoint, true),
        (neighbor::<T>(endpoint, true), true),
        (endpoint + T::EPSILON.to_f64() * 4., false),
    ] {
        let f = [one, T::from_f64(extra), T::ZERO, one];
        let result = network_result(2, &f, &[one; 2], &[one; 2], &[one; 2], 6, 2);
        assert_eq!(result.is_ok(), valid, "rounded row sum {extra}: {result:?}");
    }
    let tiny = T::from_f64(neighbor::<T>(0., true));
    assert!(matches!(
        network_result(1, &[one], &[one], &[tiny], &[one], 2, 1),
        Err(Error::NoValue { .. })
    ));
    let huge = T::MAX;
    assert!(matches!(
        network_result(
            2,
            &[T::ZERO, one, one, T::ZERO],
            &[huge; 2],
            &[one; 2],
            &[huge, T::ZERO],
            6,
            2
        ),
        Err(Error::NoValue { .. })
    ));
    network_properties::<T>();
}

fn network_properties<T: Float>() {
    for (powers, e) in [
        ([713., 219.], [0.73, 0.61]),
        ([713., 219.], [1., 1.]),
        ([219., 219.], [0.73, 0.61]),
    ] {
        let f = [T::HALF, T::HALF, T::from_f64(0.25), T::from_f64(0.75)];
        let a = [T::from_f64(1.21), T::from_f64(2.42)];
        let emissivity = e.map(T::from_f64);
        let eb = powers.map(T::from_f64);
        let q = network_result(2, &f, &a, &emissivity, &eb, 7, 2).unwrap();
        let bound = 64. * T::EPSILON.to_f64() * a[1].to_f64() * powers[0];
        assert!((q[0] + q[1]).abs().to_f64() <= bound);
        if powers[0].to_bits() == powers[1].to_bits() {
            assert!(q.iter().all(|v| v.abs().to_f64() <= bound));
        }
        if e[0].to_bits() == 1_f64.to_bits() {
            assert!((q[0] - a[0] * T::HALF * (eb[0] - eb[1])).abs().to_f64() <= bound);
        }
    }
}
#[test]
fn network_sizes_row_bounds_singular_and_conservation() {
    network_boundaries::<f64>();
    network_boundaries::<f32>();
}

fn relation_and_triangle_endpoints<T: Float>() {
    accepted::<T>("reciprocity", &[1., 1., 1.]);
    let eps = T::EPSILON.to_f64();
    assert_eq!(
        reciprocity(T::ONE, T::from_f64(1. + 2. * eps), T::ONE),
        Ok(T::ONE)
    );
    assert!(matches!(
        reciprocity(T::ONE, T::from_f64(1. + 3. * eps), T::ONE),
        Err(Error::NoValue { .. })
    ));
    assert_eq!(summation_remainder::<T>(&[]), Ok(T::ONE));
    assert_eq!(summation_remainder(&[T::HALF, T::HALF]), Ok(T::ZERO));
    assert_eq!(
        summation_remainder(&[T::ONE, T::from_f64(2. * eps)]),
        Ok(T::ZERO)
    );
    assert!(matches!(
        summation_remainder(&[T::ONE, T::from_f64(4. * eps)]),
        Err(Error::NoValue { .. })
    ));
    for args in [
        [0., 0., 0., 1., 0., 1., 0., 1., 1.],
        [1., 0., 1., 0., 1., 1., 1., 1., 2.],
    ] {
        invalid::<T>("sphere_to_triangle", &args, "p0");
    }
    accepted::<T>(
        "sphere_to_triangle",
        &[1., 0., 1., 0., 1., 1., 1., 1., neighbor::<T>(2., true)],
    );
    // No shield path still validates shield emissivity, including both endpoint neighbors.
    invalid::<T>(
        "shielded_plates_exchange",
        &[1., 1., 0., 0., 0.],
        "e_shield",
    );
    accepted::<T>(
        "shielded_plates_exchange",
        &[1., 1., neighbor::<T>(0., true), 0., 0.],
    );
    assert!(shielded_plates_exchange(T::ONE, T::ONE, T::ONE, u32::MAX).is_ok());
}
#[test]
fn relation_clamps_and_degenerate_triangle_endpoints() {
    relation_and_triangle_endpoints::<f64>();
    relation_and_triangle_endpoints::<f32>();
}

/// D3.1 extremes: `MIN_POSITIVE` and `MAX` in every sign-ruled argument; a value is finite or an error.
fn extreme_inputs<T: Float>() {
    for p in points::<T>() {
        let rules = scalar_rules(&p.name);
        for (i, rule) in rules.chars().take(p.args.len()).enumerate() {
            if matches!(rule, 'R' | 'F') {
                continue;
            }
            for extreme in [T::MIN_POSITIVE, T::MAX] {
                let mut a: Vec<_> = p.args.iter().map(|&v| T::from_f64(v)).collect();
                a[i] = extreme;
                if let Ok(y) = outputs(&p.name, &a) {
                    assert!(
                        y.iter().all(|v| v.to_f64().is_finite()),
                        "{} argument {i} = {:e}: {:?}",
                        p.name,
                        extreme.to_f64(),
                        y.iter().map(|v| v.to_f64()).collect::<Vec<_>>()
                    );
                }
            }
        }
    }
}
#[test]
fn min_positive_and_max_give_finite_value_or_error() {
    extreme_inputs::<f64>();
    extreme_inputs::<f32>();
}

/// D3.2: with two invalid (NaN) arguments, the error is the one of the first argument alone.
fn first_invalid_argument_wins<T: Float>() {
    let mut seen = std::collections::BTreeSet::new();
    for p in points::<T>() {
        if !seen.insert(p.name.clone()) {
            continue;
        }
        // The shield count is an integer argument; a5 is padding (as in nonfinite_inputs).
        let n = if p.name == "shielded_plates_exchange" {
            3
        } else {
            p.args.len()
        };
        let base: Vec<T> = p.args.iter().map(|&v| T::from_f64(v)).collect();
        for i in 0..n {
            let mut one = base.clone();
            one[i] = T::from_f64(f64::NAN);
            let first = format!("{:?}", outputs(&p.name, &one));
            for j in i + 1..n {
                let mut two = one.clone();
                two[j] = T::from_f64(f64::NAN);
                assert_eq!(
                    format!("{:?}", outputs(&p.name, &two)),
                    first,
                    "{} {i} {j}",
                    p.name
                );
            }
        }
    }
}
#[test]
fn two_invalid_arguments_report_the_first() {
    first_invalid_argument_wins::<f64>();
    first_invalid_argument_wins::<f32>();
}

/// D3.19, D4.19: a common power-of-two scale of all lengths keeps a geometric factor.
fn common_scale<T: Float>(exponent: i32) {
    let s = 2f64.powi(exponent);
    for p in points::<T>() {
        let rules = scalar_rules(&p.name);
        if rules.contains(['E', 'U', 'A']) {
            continue;
        }
        let a: Vec<T> = p.args.iter().map(|&v| T::from_f64(v)).collect();
        let b: Vec<T> = p.args.iter().map(|&v| T::from_f64(v * s)).collect();
        let y = outputs(&p.name, &a).unwrap();
        let z =
            outputs(&p.name, &b).unwrap_or_else(|e| panic!("{} scale 2^{exponent}: {e}", p.name));
        let bound = p.k * T::EPSILON.to_f64() * p.scale;
        for (y, z) in y.iter().zip(&z) {
            let (y, z) = (y.to_f64(), z.to_f64());
            assert!(
                (y - z).abs() <= 2. * bound,
                "{} 2^{exponent}: {y:e} {z:e}",
                p.name
            );
            assert!(
                (-bound..=1. + bound).contains(&z),
                "{} 2^{exponent}: {z:e}",
                p.name
            );
        }
    }
}
#[test]
fn common_length_scale_keeps_factors() {
    for e in [-100, 100] {
        common_scale::<f64>(e);
    }
    for e in [-40, 40] {
        common_scale::<f32>(e);
    }
}
