//! Replays `tests/fixtures/polygon.tsv` (read in place) through the exported C functions with the
//! tolerance of each row, and checks one invalid input and the null pointer codes.
use core::ptr::{null, null_mut};
use ricemath_viewfactor_capi::*;

const FILE: &str = include_str!("../../tests/fixtures/polygon.tsv");

fn points(s: &str) -> Vec<f64> {
    s.split(' ').filter_map(|t| t.parse().ok()).collect()
}

fn call(a: &[f64], b: &[f64], tol: [f64; 2]) -> (i32, [f64; 5], RmViewfactorErrorDetail) {
    let mut work = vec![0.0; 3 * (a.len() / 3 + b.len() / 3 + 2)];
    let mut out = [0.0; 5];
    let mut detail = RmViewfactorErrorDetail {
        code: 99,
        set: 7,
        expected: 1,
        found: 2,
        index: 3,
        expected_value: 1.0,
        found_value: 2.0,
        field: [1; 32],
        reason: [1; 128],
    };
    // SAFETY: All pointers refer to separate local buffers of the stated lengths.
    let code = unsafe {
        rm_viewfactor_polygon_view_factor(
            a.as_ptr(),
            a.len() / 3,
            b.as_ptr(),
            b.len() / 3,
            work.as_mut_ptr(),
            work.len() / 3,
            tol[0],
            tol[1],
            40,
            2048,
            out.as_mut_ptr(),
            &raw mut detail,
        )
    };
    (code, out, detail)
}

#[test]
fn fixture_rows_through_c() {
    let mut n = 0;
    for line in FILE.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let tol: f64 = f[2].parse().unwrap_or(f64::NAN);
        let want: f64 = f[5].parse().unwrap_or(f64::NAN);
        let (code, out, detail) = call(&points(f[3]), &points(f[4]), [1e-8, 1e-10]);
        assert_eq!(code, 0, "{}", f[1]);
        assert_eq!(detail.code, 0);
        assert!(
            (out[0] - want).abs() <= tol,
            "{}: {} vs {want}",
            f[1],
            out[0]
        );
        assert!(out[4] >= 0.0 && out[4] < 1e-8);
        n += 1;
    }
    assert_eq!(n, 22);
}

#[test]
fn invalid_input_and_null() {
    let sq = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0];
    let two = [0.0, 0.0, 1.0, 1.0, 0.0, 1.0];
    // a polygon with two points: invalid input at argument `a` (position 0)
    let (code, out, detail) = call(&two, &sq, [1e-8, 1e-10]);
    assert_eq!(code, 1 + 256);
    assert_eq!(detail.code, code);
    assert_eq!(out, [0.0; 5]);
    // a tolerance of 0: invalid input at `options`
    let (code, _, _) = call(&sq, &sq, [0.0, 1e-10]);
    assert_eq!(rm_viewfactor_error_kind(code), 1);
    // null `b`: null_pointer at position 2
    let mut out = [0.0; 5];
    let mut work = [0.0; 24];
    // SAFETY: the null pointer is detected before any read; the other pointers are valid.
    let code = unsafe {
        rm_viewfactor_polygon_view_factor(
            sq.as_ptr(),
            4,
            null(),
            4,
            work.as_mut_ptr(),
            8,
            1e-8,
            1e-10,
            40,
            2048,
            out.as_mut_ptr(),
            null_mut(),
        )
    };
    assert_eq!(code, 3 + 256 * 3);
}

#[test]
fn f32_unit_squares() {
    let sq = [
        0.0_f32, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0,
    ];
    let top = [
        0.0_f32, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 1.0, 0.0, 0.0, 1.0,
    ];
    let mut work = [0.0_f32; 30];
    let mut out = [0.0_f32; 5];
    // SAFETY: All pointers refer to separate local buffers of the stated lengths.
    let code = unsafe {
        rm_viewfactor_polygon_view_factor_f32(
            sq.as_ptr(),
            4,
            top.as_ptr(),
            4,
            work.as_mut_ptr(),
            10,
            1e-4,
            1e-5,
            40,
            2048,
            out.as_mut_ptr(),
            null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert!((out[0] - 0.199_824_9).abs() <= 2e-4);
}
