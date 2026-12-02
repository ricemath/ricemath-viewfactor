//! Replays every row of `values.tsv` and `values_f32.tsv` through the exported C functions and
//! compares bits and codes with the core crate. The oracle columns are not used here.
#[cfg(test)]
mod replay_tests {
    use core::ptr::null_mut;
    use ricemath_viewfactor::{Error, Float};
    use ricemath_viewfactor_capi::*;
    use std::collections::BTreeMap;
    use std::time::Instant;

    const F64_FILE: &str = include_str!("../../tests/fixtures/values.tsv");
    const F32_FILE: &str = include_str!("../../tests/fixtures/values_f32.tsv");

    trait Bits: Float + Copy + core::fmt::Debug {
        fn bits(self) -> u64;
    }
    impl Bits for f64 {
        fn bits(self) -> u64 {
            self.to_bits()
        }
    }
    impl Bits for f32 {
        fn bits(self) -> u64 {
            u64::from(self.to_bits())
        }
    }

    /// Result of one row: the C code and the problems found.
    struct Outcome {
        names: Vec<String>,
        c_code: i32,
        problems: Vec<String>,
    }

    fn junk() -> RmViewfactorErrorDetail {
        RmViewfactorErrorDetail {
            code: 99,
            set: 7,
            expected: 1,
            found: 2,
            index: 3,
            expected_value: 4.0,
            found_value: 5.0,
            field: [7; 32],
            reason: [9; 128],
        }
    }

    fn check_null<T: Bits>(
        k: usize,
        field: &'static str,
        call: impl Fn(*mut T, *mut RmViewfactorErrorDetail) -> i32,
    ) {
        let marker = T::from_f64(-777.25);
        let mut out = marker;
        let mut detail = junk();
        let code = 3 + 256 * (i32::try_from(k).expect("pointer position") + 1);
        let mut expected = fault_of(
            &Error::InvalidInput {
                name: field,
                reason: "the pointer is null",
            },
            &[],
        )
        .detail();
        expected.code = code;
        assert_eq!(call(&raw mut out, &raw mut detail), code, "null {field}");
        assert_eq!(detail, expected, "null {field} detail");
        assert_eq!(out.bits(), marker.bits(), "null {field} output");
        assert_eq!(call(&raw mut out, null_mut()), code, "null detail");
        assert_eq!(out.bits(), marker.bits(), "null detail output");
    }

    /// One helper: calls C with a junk detail, then again with a null detail, and compares with the core.
    fn check<T: Bits>(
        names: &[&str],
        core: Result<T, Error>,
        call: &dyn Fn(*mut T, *mut RmViewfactorErrorDetail) -> i32,
    ) -> Outcome {
        check_null::<T>(names.len(), "out", |_, d| call(null_mut(), d));
        let marker = T::from_f64(-777.25);
        let mut problems = Vec::new();
        let mut out = marker;
        let mut detail = junk();
        let c_code = call(&raw mut out, &raw mut detail);
        let (want_code, want_detail) = match &core {
            Ok(_) => (0, None),
            Err(e) => (error_code(e, names), Some(fault_of(e, names).detail())),
        };
        if c_code != want_code {
            problems.push(format!("c_code {c_code}, core {want_code}"));
        }
        match (&core, want_detail) {
            (Ok(v), _) => {
                if out.bits() != v.bits() {
                    problems.push(format!("bits {:#x}, core {:#x}", out.bits(), v.bits()));
                }
                if detail != RmViewfactorErrorDetail::from_zero() {
                    problems.push("detail not zero on success".into());
                }
            }
            (Err(_), Some(d)) => {
                if out.bits() != marker.bits() {
                    problems.push("out changed on error".into());
                }
                if detail != d {
                    problems.push("detail differs".into());
                }
                let mut out2 = marker;
                let again = call(&raw mut out2, null_mut());
                if again != want_code || out2.bits() != marker.bits() {
                    problems.push(format!("null detail: c_code {again}"));
                }
            }
            (Err(_), None) => {}
        }
        Outcome {
            names: names.iter().map(|n| (*n).to_string()).collect(),
            c_code,
            problems,
        }
    }

    trait Zero {
        fn from_zero() -> Self;
    }
    impl Zero for RmViewfactorErrorDetail {
        fn from_zero() -> Self {
            Self {
                code: 0,
                set: 0,
                expected: 0,
                found: 0,
                index: 0,
                expected_value: 0.0,
                found_value: 0.0,
                field: [0; 32],
                reason: [0; 128],
            }
        }
    }

    macro_rules! pick {
        (f64, $c64:ident, $c32:ident) => {
            $c64
        };
        (f32, $c64:ident, $c32:ident) => {
            $c32
        };
    }

    macro_rules! ent {
        ($c:ident, $core:path, $a:ident, [$n0:ident, $n1:ident]) => {
            check(
                &[stringify!($n0), stringify!($n1)],
                $core($a[0], $a[1]),
                &|out, d| {
                    // SAFETY: out points to a live value; d is a live detail or null.
                    unsafe { $c($a[0], $a[1], out, d) }
                },
            )
        };
        ($c:ident, $core:path, $a:ident, [$n0:ident, $n1:ident, $n2:ident]) => {
            check(
                &[stringify!($n0), stringify!($n1), stringify!($n2)],
                $core($a[0], $a[1], $a[2]),
                &|out, d| {
                    // SAFETY: out points to a live value; d is a live detail or null.
                    unsafe { $c($a[0], $a[1], $a[2], out, d) }
                },
            )
        };
        ($c:ident, $core:path, $a:ident, [$n0:ident, $n1:ident, $n2:ident, $n3:ident]) => {
            check(
                &[
                    stringify!($n0),
                    stringify!($n1),
                    stringify!($n2),
                    stringify!($n3),
                ],
                $core($a[0], $a[1], $a[2], $a[3]),
                &|out, d| {
                    // SAFETY: out points to a live value; d is a live detail or null.
                    unsafe { $c($a[0], $a[1], $a[2], $a[3], out, d) }
                },
            )
        };
    }

    #[rustfmt::skip]
macro_rules! table {
    ($fname:ident, $t:ty, $s:ident) => {
        fn $fname(name: &str, a: &[$t]) -> Option<Outcome> {
            use ricemath_viewfactor as c;
            macro_rules! e {
                ($f:literal, $core:path, $c64:ident, $c32:ident, $names:tt) => {
                    if name == $f {
                        let c = pick!($s, $c64, $c32);
                        return Some(ent!(c, $core, a, $names));
                    }
                };
            }
            e!("reciprocity", c::relations::reciprocity, rm_viewfactor_reciprocity, rm_viewfactor_reciprocity_f32, [f12, a1, a2]);
            e!("parallel_rectangles", c::rectangle_pairs::parallel_rectangles, rm_viewfactor_parallel_rectangles, rm_viewfactor_parallel_rectangles_f32, [a, b, c]);
            e!("perpendicular_rectangles", c::rectangle_pairs::perpendicular_rectangles, rm_viewfactor_perpendicular_rectangles, rm_viewfactor_perpendicular_rectangles_f32, [w, h, l]);
            e!("coaxial_disks", c::disk_pairs::coaxial_disks, rm_viewfactor_coaxial_disks, rm_viewfactor_coaxial_disks_f32, [r1, r2, h]);
            e!("disk_to_coaxial_annulus", c::disk_pairs::disk_to_coaxial_annulus, rm_viewfactor_disk_to_coaxial_annulus, rm_viewfactor_disk_to_coaxial_annulus_f32, [r1, r_inner, r_outer, h]);
            e!("cylinder_end_to_end", c::cylinder_enclosure::cylinder_end_to_end, rm_viewfactor_cylinder_end_to_end, rm_viewfactor_cylinder_end_to_end_f32, [r, h]);
            e!("cylinder_end_to_side", c::cylinder_enclosure::cylinder_end_to_side, rm_viewfactor_cylinder_end_to_side, rm_viewfactor_cylinder_end_to_side_f32, [r, h]);
            e!("cylinder_side_to_end", c::cylinder_enclosure::cylinder_side_to_end, rm_viewfactor_cylinder_side_to_end, rm_viewfactor_cylinder_side_to_end_f32, [r, h]);
            e!("cylinder_side_to_self", c::cylinder_enclosure::cylinder_side_to_self, rm_viewfactor_cylinder_side_to_self, rm_viewfactor_cylinder_side_to_self_f32, [r, h]);
            e!("sphere_to_coaxial_disk", c::sphere_views::sphere_to_coaxial_disk, rm_viewfactor_sphere_to_coaxial_disk, rm_viewfactor_sphere_to_coaxial_disk_f32, [r, h]);
            e!("sphere_to_rectangle_corner", c::sphere_views::sphere_to_rectangle_corner, rm_viewfactor_sphere_to_rectangle_corner, rm_viewfactor_sphere_to_rectangle_corner_f32, [a, b, h]);
            e!("concentric_spheres", c::sphere_views::concentric_spheres, rm_viewfactor_concentric_spheres, rm_viewfactor_concentric_spheres_f32, [r_inner, r_outer]);
            e!("crossed_strings", c::strips_2d::crossed_strings, rm_viewfactor_crossed_strings, rm_viewfactor_crossed_strings_f32, [crossed, uncrossed, w1]);
            e!("parallel_strips", c::strips_2d::parallel_strips, rm_viewfactor_parallel_strips, rm_viewfactor_parallel_strips_f32, [w, h]);
            e!("strips_common_edge", c::strips_2d::strips_common_edge, rm_viewfactor_strips_common_edge, rm_viewfactor_strips_common_edge_f32, [w1, w2, angle]);
            e!("parallel_strips_offset", c::strips_2d::parallel_strips_offset, rm_viewfactor_parallel_strips_offset, rm_viewfactor_parallel_strips_offset_f32, [w1, w2, s, h]);
            e!("parallel_cylinders", c::tubes_2d::parallel_cylinders, rm_viewfactor_parallel_cylinders, rm_viewfactor_parallel_cylinders_f32, [r, d]);
            e!("concentric_cylinders", c::tubes_2d::concentric_cylinders, rm_viewfactor_concentric_cylinders, rm_viewfactor_concentric_cylinders_f32, [r_inner, r_outer]);
            e!("plane_to_tube_row", c::tubes_2d::plane_to_tube_row, rm_viewfactor_plane_to_tube_row, rm_viewfactor_plane_to_tube_row_f32, [d, s]);
            e!("strip_to_cylinder", c::tubes_2d::strip_to_cylinder, rm_viewfactor_strip_to_cylinder, rm_viewfactor_strip_to_cylinder_f32, [r, b1, b2, c]);
            e!("element_to_parallel_rectangle", c::element_views::element_to_parallel_rectangle, rm_viewfactor_element_to_parallel_rectangle, rm_viewfactor_element_to_parallel_rectangle_f32, [a, b, c]);
            e!("element_to_perpendicular_rectangle", c::element_views::element_to_perpendicular_rectangle, rm_viewfactor_element_to_perpendicular_rectangle, rm_viewfactor_element_to_perpendicular_rectangle_f32, [a, b, c]);
            e!("element_to_coaxial_disk", c::element_views::element_to_coaxial_disk, rm_viewfactor_element_to_coaxial_disk, rm_viewfactor_element_to_coaxial_disk_f32, [r, h]);
            e!("element_to_sphere", c::element_views::element_to_sphere, rm_viewfactor_element_to_sphere, rm_viewfactor_element_to_sphere_f32, [r, d]);
            if name == "summation_remainder" {
                let f = pick!(
                    $s,
                    rm_viewfactor_summation_remainder,
                    rm_viewfactor_summation_remainder_f32
                );
                check_null::<$t>(0, "known", |out, d| {
                    // SAFETY: null known is rejected before reading; out and d are live or null.
                    unsafe { f(core::ptr::null(), a.len(), out, d) }
                });
                return Some(check(
                    &["known", "known_len"],
                    c::summation_remainder(a),
                    &|out, d| {
                        // SAFETY: a.as_ptr() is non-null and valid for a.len() items; out and d are live or null.
                        unsafe { f(a.as_ptr(), a.len(), out, d) }
                    },
                ));
            }
            if name == "parallel_rectangles_offset" {
                let f = pick!(
                    $s,
                    rm_viewfactor_parallel_rectangles_offset,
                    rm_viewfactor_parallel_rectangles_offset_f32
                );
                let r = |s: &[$t]| RmViewfactorRect {
                    x0: s[0],
                    x1: s[1],
                    y0: s[2],
                    y1: s[3],
                };
                let (r1, r2) = (r(&a[0..4]), r(&a[4..8]));
                for (k, field) in [(0, "r1"), (1, "r2")] {
                    check_null::<$t>(k, field, |out, d| {
                        let p1 = if k == 0 { core::ptr::null() } else { &raw const r1 };
                        let p2 = if k == 1 { core::ptr::null() } else { &raw const r2 };
                        // SAFETY: the null rectangle is rejected; other pointers are live or null.
                        unsafe { f(p1, p2, a[8], out, d) }
                    });
                }
                return Some(check(
                    &["r1", "r2", "z"],
                    c::parallel_rectangles_offset(rect_of(&r1), rect_of(&r2), a[8]),
                    &|out, d| {
                        // SAFETY: r1 and r2 are live; out and d are live or null.
                        unsafe { f(&r1, &r2, a[8], out, d) }
                    },
                ));
            }
            None
        }
    };
}
    table!(call64, f64, f64);
    table!(call32, f32, f32);

    fn replay<T: Bits>(file: &str, text: &str, call: fn(&str, &[T]) -> Option<Outcome>) {
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let cols: Vec<&str> = lines.next().expect("columns").split('\t').collect();
        let col = |n: &str| cols.iter().position(|c| *c == n).expect(n);
        let acols: Vec<usize> = (1..=9).map(|i| col(&format!("a{i}"))).collect();
        let (fcol, ecol) = (col("function"), col("error"));
        let mut diffs = Vec::new();
        let mut per_fn: BTreeMap<String, usize> = BTreeMap::new();
        let (mut rows, mut code2, mut kind1) = (0, 0, 0);
        for (i, line) in lines.enumerate() {
            let f: Vec<&str> = line.split('\t').collect();
            let vals: Vec<T> = acols
                .iter()
                .map(|&c| f[c])
                .filter(|s| *s != "-")
                .map(|s| T::from_f64(s.parse::<f64>().expect(s)))
                .collect();
            let name = f[fcol];
            let o = call(name, &vals).unwrap_or_else(|| panic!("{file}: unknown {name}"));
            rows += 1;
            *per_fn.entry(name.to_string()).or_default() += 1;
            let mut problems = o.problems.clone();
            let err = f[ecol];
            let expected = if err == "-" {
                0
            } else if err == "NoValue" {
                2
            } else if let Some(arg) = err.strip_prefix("InvalidInput:") {
                let k = o.names.iter().position(|n| n == arg);
                k.map_or(-1, |k| 1 + 256 * (i32::try_from(k).unwrap_or(0) + 1))
            } else {
                -2
            };
            // Scalar functions: the position is checked through the core c_code (same names as C).
            if expected != o.c_code {
                problems.push(format!(
                    "error column {err:?} gives {expected}, C c_code {}",
                    o.c_code
                ));
            }
            match o.c_code & 255 {
                2 => code2 += 1,
                1 => kind1 += 1,
                _ => {}
            }
            if !problems.is_empty() {
                diffs.push(format!(
                    "{file} {name} row {} args {vals:?}: {}",
                    i + 1,
                    problems.join("; ")
                ));
            }
        }
        println!(
            "{file}: rows {rows}, code2 {code2}, kind1 {kind1}, functions {}",
            per_fn.len()
        );
        if !diffs.is_empty() {
            let n = diffs.len();
            diffs.truncate(20);
            panic!("{n} differences:\n{}", diffs.join("\n"));
        }
        assert_eq!(rows, 1063, "{file} rows");
        assert_eq!(per_fn.len(), 26, "{file} functions");
        assert_eq!((code2, kind1), (22, 276), "{file} codes");
    }

    #[test]
    fn replay_both_files() {
        let t = Instant::now();
        replay("values.tsv", F64_FILE, call64);
        replay("values_f32.tsv", F32_FILE, call32);
        println!("seconds {:.2}", t.elapsed().as_secs_f64());
    }
    fn input_checks<T: Bits>(text: &str, call: fn(&str, &[T]) -> Option<Outcome>) {
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let cols: Vec<_> = lines.next().expect("columns").split('\t').collect();
        let col = |n: &str| cols.iter().position(|c| *c == n).expect(n);
        let mut first = BTreeMap::new();
        let mut nonempty_sum = None;
        for line in lines {
            let fields: Vec<_> = line.split('\t').collect();
            if fields[col("error")] != "-" {
                continue;
            }
            let name = fields[col("function")];
            let args: Vec<_> = (1..=9)
                .map(|i| fields[col(&format!("a{i}"))])
                .filter(|s| *s != "-")
                .map(|s| T::from_f64(s.parse::<f64>().expect(s)))
                .collect();
            if name == "summation_remainder" && !args.is_empty() && nonempty_sum.is_none() {
                nonempty_sum = Some(args.clone());
            }
            first.entry(name).or_insert(args);
        }
        assert_eq!(first.len(), 26);
        let (mut calls, mut invalid, mut positions) = (0, 0, 0);
        for (name, mut args) in first {
            let valid = call(name, &args).expect(name);
            assert_eq!(valid.c_code, 0, "{name}");
            assert!(valid.problems.is_empty(), "{name}: {:?}", valid.problems);
            if name == "summation_remainder" {
                args = nonempty_sum.clone().expect("nonempty summation row");
                // Exercise every safe prefix length, including the first empty value row.
                for len in 0..=args.len() {
                    let o = call(name, &args[..len]).expect(name);
                    assert!(
                        o.problems.is_empty(),
                        "summation length {len}: {:?}",
                        o.problems
                    );
                }
            }
            for k in 0..args.len() {
                let position = match name {
                    "summation_remainder" => 0,
                    "parallel_rectangles_offset" => k / 4,
                    _ => k,
                };
                let want = 1 + 256 * (i32::try_from(position).expect("position") + 1);
                let mut hits = 0;
                for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, 0.0] {
                    let mut changed = args.clone();
                    changed[k] = T::from_f64(bad);
                    let o = call(name, &changed).expect(name);
                    assert!(
                        o.problems.is_empty(),
                        "{name} argument {k}={bad}: {:?}",
                        o.problems
                    );
                    calls += 1;
                    if o.c_code == want {
                        hits += 1;
                        invalid += 1;
                    }
                }
                assert!(
                    hits > 0,
                    "{name} argument {k} gave no own-position invalid code"
                );
                positions += 1;
            }
        }
        assert_eq!(positions, 73);
        assert_eq!(calls, 365);
        assert_eq!(invalid, 349);
        println!(
            "input: 26 functions, {positions} positions, {calls} mutations, {invalid} own-position invalid codes; 29 pointer cases per type"
        );
    }

    #[test]
    fn input_checks_both_types() {
        let t = Instant::now();
        input_checks(F64_FILE, call64);
        input_checks(F32_FILE, call32);
        println!("input seconds {:.6}", t.elapsed().as_secs_f64());
    }
}
