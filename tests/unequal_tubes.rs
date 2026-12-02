//! Tests of `parallel_cylinders_unequal`: the fixture rows (routes O and X, error rows) read by
//! their own parser, and the route P properties.

use ricemath_viewfactor::tubes_2d::{parallel_cylinders, parallel_cylinders_unequal};
use ricemath_viewfactor::{Error, Float};

/// The column names and the rows of one data file (lines starting with `#` are skipped).
fn read(text: &str) -> (Vec<&str>, Vec<Vec<&str>>) {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let cols: Vec<&str> = lines.next().expect("column line").split('\t').collect();
    let rows = lines.map(|l| l.split('\t').collect()).collect();
    (cols, rows)
}

fn field<'a>(cols: &[&str], row: &[&'a str], name: &str) -> &'a str {
    let i = cols.iter().position(|c| *c == name).expect(name);
    row[i]
}

fn num(s: &str) -> f64 {
    s.parse().expect(s)
}

/// Replays the rows of `parallel_cylinders_unequal` of one data file at precision `T`.
fn replay<T: Float>(text: &str) -> usize {
    let (cols, rows) = read(text);
    let mut n = 0;
    for row in &rows {
        let f = |name| field(&cols, row, name);
        if f("function") != "parallel_cylinders_unequal" {
            continue;
        }
        n += 1;
        let a = |name| T::from_f64(num(f(name)));
        let got = parallel_cylinders_unequal(a("a1"), a("a2"), a("a3"));
        if f("error") != "-" {
            let want = f("error")
                .strip_prefix("InvalidInput:")
                .expect("error kind");
            assert!(
                matches!(&got, Err(Error::InvalidInput { name, .. }) if *name == want),
                "{row:?}: got {got:?}"
            );
            continue;
        }
        let y = got.expect("a value").to_f64();
        let bound = num(f("k")) * T::EPSILON.to_f64() * num(f("scale"));
        let o = num(f("o"));
        assert!((y - o).abs() <= bound, "{row:?}: got {y:e}, oracle {o:e}");
        if f("x") != "-" {
            let x = num(f("x"));
            assert!(
                (x - o).abs() <= 1e-6 * num(f("scale")),
                "{row:?}: scipy {x:e}"
            );
            assert!(
                (y - x).abs() <= bound + 1e-6 * num(f("scale")),
                "{row:?}: scipy {x:e}"
            );
        }
    }
    assert!(n > 0, "no rows");
    n
}

/// Route O and route X, and the error rows, at f64.
#[test]
fn rows_f64() {
    let n = replay::<f64>(include_str!("data/unequal_tubes.tsv"));
    assert!(n >= 30, "{n} rows");
}

/// Route O and the error rows, at f32.
#[test]
fn rows_f32() {
    let n = replay::<f32>(include_str!("data/unequal_tubes_f32.tsv"));
    assert!(n >= 30, "{n} rows");
}

/// Route P: equal radii give `parallel_cylinders`.
#[test]
fn equal_radii_match_parallel_cylinders() {
    for (r, d) in [(1.0_f64, 2.0), (1.0, 4.0), (0.5, 3.0), (2.0, 40.0)] {
        let f = parallel_cylinders_unequal(r, r, d).unwrap();
        let g = parallel_cylinders(r, d).unwrap();
        assert!((f - g).abs() <= 1e-12, "r {r} d {d}: {f} {g}");
    }
}

/// Route P: reciprocity, `r1 F12 = r2 F21`.
#[test]
fn reciprocity() {
    for (r1, r2, d) in [(1.0_f64, 2.0, 3.5), (0.3, 1.1, 2.0), (1.0, 1e-3, 1.5)] {
        let f12 = parallel_cylinders_unequal(r1, r2, d).unwrap();
        let f21 = parallel_cylinders_unequal(r2, r1, d).unwrap();
        assert!(
            (r1 * f12 - r2 * f21).abs() <= 1e-12 * r1.max(r2),
            "{f12} {f21}"
        );
    }
}

/// Route P: the view factor falls as the axis separation grows.
#[test]
fn falls_with_distance() {
    let mut last = f64::INFINITY;
    for d in [3.0_f64, 3.5, 4.0, 10.0, 100.0] {
        let f = parallel_cylinders_unequal(1.0_f64, 2.0, d).unwrap();
        assert!(f < last && f > 0.0, "d {d}: {f} after {last}");
        last = f;
    }
}

/// Route P: f32 agrees with f64.
#[test]
fn f32_near_f64() {
    let f64v = parallel_cylinders_unequal(1.0_f64, 2.0, 3.5).unwrap();
    let f32v = parallel_cylinders_unequal(1.0_f32, 2.0, 3.5).unwrap();
    assert!((f64v - f64::from(f32v)).abs() <= 1e-6, "{f64v} {f32v}");
}

/// Route P: a nonpositive or non-finite radius is refused, and names the radius.
#[test]
fn bad_radius_is_named() {
    assert!(matches!(
        parallel_cylinders_unequal(0.0_f64, 1.0, 3.0),
        Err(Error::InvalidInput { name: "r1", .. })
    ));
}

/// Extreme intermediate magnitudes are reported as `NoValue`.
#[test]
fn extreme_intermediates_return_no_value() {
    assert!(matches!(
        parallel_cylinders_unequal(8.0e307_f64, 8.0e307, 1.7e308),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        parallel_cylinders_unequal(1.0e38_f32, 1.0e38, 2.0e38),
        Err(Error::NoValue { .. })
    ));
}
