//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that the bounds of the fixtures hold for exact data, for every function of the
//! plan. The last tests check the fixture files themselves: both files hold every function of
//! the plan, the tolerance factors have their floor, and the hard cases of `PLAN.md` have
//! rows. (All tests that read the fixtures are in this file and in the function test files,
//! because each test file that uses `tests/common` must use `replay`.)

mod common;

use std::collections::HashMap;

use common::{Table, num, opt};
use ricemath_viewfactor::rectangle_pairs::{parallel_rectangles, perpendicular_rectangles};
use ricemath_viewfactor::relations::{reciprocity, summation_remainder};
use ricemath_viewfactor::{Error, Float};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("parallel_rectangles", |a| {
        parallel_rectangles(a[0], a[1], a[2]).map(|v| v * (1.0 + 1e-12))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("perpendicular_rectangles", |a| {
        perpendicular_rectangles(a[0], a[1], a[2]).map(|v| v * (1.0 + 1e-5))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("parallel_rectangles", |a| {
        parallel_rectangles(a[0].abs().max(1.0), a[1], a[2])
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("reciprocity", |a| {
        reciprocity(a[0], a[1], a[2]).map_err(|_| Error::InvalidInput {
            name: "x",
            reason: "test",
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_no_value() {
    common::replay::<f64, _>("summation_remainder", |a| {
        summation_remainder(a).or(Ok(0.0))
    });
}

/// The textbook form of the parallel rectangles, evaluated as written, fails the rows of
/// rectangles far apart (cancellation).
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_textbook_form_of_parallel_rectangles() {
    common::replay::<f64, _>("parallel_rectangles", |a| {
        let (x, y) = (a[0] / a[2], a[1] / a[2]);
        if !(x.is_finite() && y.is_finite() && x > 0.0 && y > 0.0) {
            return parallel_rectangles(a[0], a[1], a[2]);
        }
        let (p, q) = (1.0 + x * x, 1.0 + y * y);
        let t = (p * q / (p + q - 1.0)).ln() / 2.0
            + x * q.sqrt() * (x / q.sqrt()).atan()
            + y * p.sqrt() * (y / p.sqrt()).atan()
            - x * x.atan()
            - y * y.atan();
        Ok(2.0 * t / (core::f64::consts::PI * x * y))
    });
}

/// The key of a fixture row: function, bits of the arguments.
type RowKey = (String, Vec<u64>);

/// The fixture result of each row: the value or the error text.
struct Oracle {
    map: HashMap<RowKey, Result<f64, String>>,
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let t = Table::read::<T>();
        let (f, e, o) = (t.col("function"), t.col("error"), t.col("o"));
        let mut map = HashMap::new();
        for r in &t.rows {
            let key: Vec<u64> = common::args::<T>(&t, r)
                .iter()
                .map(|x| x.to_f64().to_bits())
                .collect();
            let want = match opt(&r[o]) {
                Some(x) => Ok(x),
                None => Err(r[e].clone()),
            };
            map.insert((r[f].clone(), key), want);
        }
        Self { map }
    }

    fn get<T: Float>(&self, function: &str, args: &[T]) -> Result<T, Error> {
        let key = (
            function.to_string(),
            args.iter().map(|x| x.to_f64().to_bits()).collect(),
        );
        match self.map.get(&key) {
            Some(Ok(x)) => Ok(T::from_f64(*x)),
            Some(Err(e)) => match e.strip_prefix("InvalidInput:") {
                Some(name) => Err(Error::InvalidInput {
                    name: Box::leak(name.to_string().into_boxed_str()),
                    reason: "fixture",
                }),
                None => Err(Error::NoValue { reason: "fixture" }),
            },
            None => panic!("no fixture row {key:?}"),
        }
    }
}

fn helpers_accept_the_oracle<T: Float>() -> (usize, usize) {
    let oracle = Oracle::new::<T>();
    let mut rows = 0;
    let names = names::<T>();
    for function in &names {
        let r = common::replay::<T, _>(function, |a| oracle.get(function, a));
        rows += r.rows;
        // The f64 file holds the oracle as f64 values; the rounding to f32 is half a unit.
        assert!(r.worst <= 0.5, "{function}: {}", r.worst);
    }
    (names.len(), rows)
}

#[test]
fn helpers_accept_the_f64_oracle() {
    let (functions, rows) = helpers_accept_the_oracle::<f64>();
    assert_eq!(functions, PLAN.len());
    assert_eq!(rows, Table::read::<f64>().rows.len());
}

#[test]
fn helpers_accept_the_f32_oracle() {
    let (functions, rows) = helpers_accept_the_oracle::<f32>();
    assert_eq!(functions, PLAN.len());
    assert_eq!(rows, Table::read::<f32>().rows.len());
}

/// A row of the f32 file holds f32 values: the arguments round-trip through f32.
#[test]
fn f32_arguments_are_f32_values() {
    let t = Table::read::<f32>();
    for c in ["a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8", "a9"] {
        let i = t.col(c);
        for r in &t.rows {
            if let Some(v) = opt(&r[i]) {
                let back = f64::from(<f32 as Float>::from_f64(v));
                assert!(v.is_nan() || back.to_bits() == v.to_bits(), "{c} {v}");
            }
        }
    }
}

const PLAN: [&str; 26] = [
    "coaxial_disks",
    "concentric_cylinders",
    "concentric_spheres",
    "crossed_strings",
    "cylinder_end_to_end",
    "cylinder_end_to_side",
    "cylinder_side_to_end",
    "cylinder_side_to_self",
    "disk_to_coaxial_annulus",
    "element_to_coaxial_disk",
    "element_to_parallel_rectangle",
    "element_to_perpendicular_rectangle",
    "element_to_sphere",
    "parallel_cylinders",
    "parallel_rectangles",
    "parallel_rectangles_offset",
    "parallel_strips",
    "parallel_strips_offset",
    "perpendicular_rectangles",
    "plane_to_tube_row",
    "reciprocity",
    "sphere_to_coaxial_disk",
    "sphere_to_rectangle_corner",
    "strip_to_cylinder",
    "strips_common_edge",
    "summation_remainder",
];

fn names<T: Float>() -> Vec<String> {
    let t = Table::read::<T>();
    let c = t.col("function");
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    assert_eq!(names::<f64>(), PLAN, "values.tsv");
    assert_eq!(names::<f32>(), PLAN, "values_f32.tsv");
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let (e, o, s, k) = (t.col("error"), t.col("o"), t.col("scale"), t.col("k"));
        for r in &t.rows {
            if r[e] == "-" {
                let v = num(&r[o]);
                assert!(num(&r[k]) >= 16.0, "{}: {r:?}", t.name);
                assert!(num(&r[s]) >= v.abs(), "{}: {r:?}", t.name);
                assert!((0.0..=1.0).contains(&v), "{}: {r:?}", t.name);
            } else {
                assert!(r[o] == "-" && r[k] == "-", "{}: {r:?}", t.name);
                assert!(
                    r[e] == "NoValue" || r[e].starts_with("InvalidInput:"),
                    "{}: {r:?}",
                    t.name
                );
            }
        }
    }
}

/// A hard case of `PLAN.md`: the function, the error text (`-` for a value row), and a test
/// of `a1 .. a3`.
type Case = (&'static str, &'static str, fn(f64, f64, f64) -> bool);

const HARD_CASES: [Case; 13] = [
    // Rectangles far apart and very large: the closed forms cancel there.
    ("parallel_rectangles", "-", |a, b, c| {
        a / c <= 1e-6 && b / c <= 1e-6
    }),
    ("parallel_rectangles", "-", |a, b, c| {
        a / c >= 1e6 && b / c >= 1e6
    }),
    // The switch of the series form at a / c = 1/4.
    ("parallel_rectangles", "-", |a, _, c| {
        a / c < 0.25 && a / c > 0.249_999
    }),
    // A long common edge (the 2D limit) and a short one, and the switch at min(W, H) = 1.
    ("perpendicular_rectangles", "-", |w, h, l| {
        w / l <= 1e-6 && h / l <= 1e-6
    }),
    ("perpendicular_rectangles", "-", |w, h, l| {
        w / l >= 1e6 && h / l <= 1e-6
    }),
    ("perpendicular_rectangles", "-", |w, _, l| {
        w / l < 1.0 && w / l > 0.999_999
    }),
    // Very small and very large lengths of one scale.
    ("parallel_rectangles", "-", |a, _, _| a <= 1e-29),
    ("perpendicular_rectangles", "-", |w, _, _| w >= 1e29),
    // A thin ring: the difference of two disk values.
    ("disk_to_coaxial_annulus", "-", |_, ri, ro| {
        ri > 0.0 && ro - ri <= 1e-5 * ro
    }),
    // Two cylinders nearly touching (asin near 1).
    ("parallel_cylinders", "-", |r, d, _| {
        d > 2.0 * r && d < 2.000_001 * r
    }),
    // Tubes of a row nearly touching.
    ("plane_to_tube_row", "-", |d, s, _| {
        s > d && s < 1.000_001 * d
    }),
    // A reciprocity result above 1 and a sum of view factors above 1.
    ("reciprocity", "NoValue", |_, _, _| true),
    ("summation_remainder", "NoValue", |_, _, _| true),
];

/// The hard cases of `PLAN.md` have rows in both files.
#[test]
fn the_hard_cases_have_rows() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let (f, e) = (t.col("function"), t.col("error"));
        let a: Vec<usize> = ["a1", "a2", "a3"].iter().map(|c| t.col(c)).collect();
        for (function, what, test) in HARD_CASES {
            let found = t.rows.iter().any(|r| {
                let v: Vec<f64> = a.iter().map(|&i| opt(&r[i]).unwrap_or(0.0)).collect();
                r[f] == function && r[e] == what && test(v[0], v[1], v[2])
            });
            assert!(found, "{}: no row of the case {function} {what}", t.name);
        }
    }
}
