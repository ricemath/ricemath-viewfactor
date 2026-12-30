//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_viewfactor::cones::*;
use ricemath_viewfactor::cylinder_enclosure::*;
use ricemath_viewfactor::disk_pairs::*;
use ricemath_viewfactor::element_views::*;
use ricemath_viewfactor::offset_rectangles::{
    Rect, parallel_rectangles_offset, perpendicular_rectangles_offset,
};
use ricemath_viewfactor::polygon::{PolygonOptions, polygon_view_factor, polygon_work_len};
use ricemath_viewfactor::relations::*;
use ricemath_viewfactor::sphere_views::*;
use ricemath_viewfactor::tubes_2d::*;
use ricemath_viewfactor::*;
use std::panic::catch_unwind;

// not here: batch_kernel: gives a text and has no number argument
// not here: force_scalar_kernel: switches a mode with a flag and has no number argument
// not here: error_kind: C function that decodes an error code; it is tested in capi/tests/
// not here: error_kind_name: C function that gives a text for an error code; tested in capi/tests/
// not here: note_text: C function that gives a text for a note code; tested in capi/tests/c_types.rs
// not here: version: C function that gives a text and has no argument
// not here: polygon_view_factor: pinned by tests/polygon.rs (it takes lists and a structure)
// not here: polygon_work_len: helper for the work length; its saturating sum is tested below

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

#[test]
fn cones_and_frusta() {
    sweeps! {
        cone_lateral_to_base(a = 0.5) => cone_lateral_to_base(a);
        cone_lateral_to_lateral(a = 0.5) => cone_lateral_to_lateral(a);
        frustum_end_to_lateral(a = 1.0, b = 2.0, c = 1.5) => frustum_end_to_lateral(a, b, c);
        frustum_lateral_to_end(a = 1.0, b = 2.0, c = 1.5) => frustum_lateral_to_end(a, b, c);
        frustum_lateral_to_lateral(a = 1.0, b = 2.0, c = 1.5) => frustum_lateral_to_lateral(a, b, c);
    }
}

#[test]
fn cylinders() {
    sweeps! {
        cylinder_end_to_end(r = 1.0, h = 2.0) => cylinder_end_to_end(r, h);
        cylinder_end_to_side(r = 1.0, h = 2.0) => cylinder_end_to_side(r, h);
        cylinder_side_to_end(r = 1.0, h = 2.0) => cylinder_side_to_end(r, h);
        cylinder_side_to_self(r = 1.0, h = 2.0) => cylinder_side_to_self(r, h);
        coaxial_cylinders_outer_to_inner(a = 1.0, b = 2.0, l = 3.0) => coaxial_cylinders_outer_to_inner(a, b, l);
        coaxial_cylinders_inner_to_outer(a = 1.0, b = 2.0, l = 3.0) => coaxial_cylinders_inner_to_outer(a, b, l);
        coaxial_cylinders_outer_to_self(a = 1.0, b = 2.0, l = 3.0) => coaxial_cylinders_outer_to_self(a, b, l);
        coaxial_cylinders_outer_to_end(a = 1.0, b = 2.0, l = 3.0) => coaxial_cylinders_outer_to_end(a, b, l);
    }
}

#[test]
fn disks_and_annuli() {
    sweeps! {
        coaxial_disks(a = 1.0, b = 2.0, h = 1.5) => coaxial_disks(a, b, h);
        disk_to_coaxial_annulus(r = 1.0, i = 0.5, o = 2.0, h = 1.0) => disk_to_coaxial_annulus(r, i, o, h);
        annulus_to_coaxial_disk(i = 0.5, o = 2.0, r = 1.0, h = 1.0) => annulus_to_coaxial_disk(i, o, r, h);
        annulus_to_coaxial_annulus(a = 0.5, b = 2.0, c = 0.7, d = 1.5, h = 1.0) => annulus_to_coaxial_annulus(a, b, c, d, h);
    }
}

#[test]
fn elements() {
    sweeps! {
        element_to_parallel_rectangle(a = 1.0, b = 2.0, c = 3.0) => element_to_parallel_rectangle(a, b, c);
        element_to_perpendicular_rectangle(a = 1.0, b = 2.0, c = 3.0) => element_to_perpendicular_rectangle(a, b, c);
        element_to_coaxial_disk(r = 1.0, h = 2.0) => element_to_coaxial_disk(r, h);
        element_to_sphere(r = 1.0, d = 3.0) => element_to_sphere(r, d);
        element_to_parallel_rectangle_offset(a = 0.0, b = 1.0, c = 0.0, d = 2.0, e = 1.0) => element_to_parallel_rectangle_offset(a, b, c, d, e);
        element_to_perpendicular_rectangle_offset(d = 1.0, a = 0.0, b = 1.0, c = 0.0, e = 2.0) => element_to_perpendicular_rectangle_offset(d, a, b, c, e);
        element_to_parallel_disk_offset(r = 1.0, h = 2.0, e = 0.5) => element_to_parallel_disk_offset(r, h, e);
        element_to_parallel_annulus_offset(a = 1.0, b = 2.0, h = 3.0, e = 0.5) => element_to_parallel_annulus_offset(a, b, h, e);
    }
}

#[test]
fn rectangles() {
    sweeps! {
        parallel_rectangles(a = 1.0, b = 2.0, c = 3.0) => parallel_rectangles(a, b, c);
        perpendicular_rectangles(a = 1.0, b = 2.0, c = 3.0) => perpendicular_rectangles(a, b, c);
        parallel_rectangles_offset(a = 0.0, b = 1.0, c = 0.0, d = 1.0, e = 0.5, f = 1.5, g = 0.2, h = 1.2, z = 1.0)
            => parallel_rectangles_offset(
                Rect { x0: a, x1: b, y0: c, y1: d },
                Rect { x0: e, x1: f, y0: g, y1: h },
                z,
            );
        perpendicular_rectangles_offset(a = 0.0, b = 1.0, c = 0.0, d = 1.0, e = 0.5, f = 1.5, g = 0.2, h = 1.2)
            => perpendicular_rectangles_offset(
                Rect { x0: a, x1: b, y0: c, y1: d },
                Rect { x0: e, x1: f, y0: g, y1: h },
            );
    }
}

#[test]
fn relations() {
    sweeps! {
        reciprocity(f = 0.5, a = 1.0, b = 2.0) => reciprocity(f, a, b);
        summation_remainder(a = 0.2, b = 0.3) => summation_remainder(&[a, b]);
        two_surface_exchange(e = 0.8, f = 0.7, a = 1.0, b = 2.0, g = 0.5) => two_surface_exchange(e, f, a, b, g);
        reradiating_exchange(e = 0.8, f = 0.7, a = 1.0, b = 2.0, g = 0.5) => reradiating_exchange(e, f, a, b, g);
        gray_enclosure_heat_flows(f = 1.0, a = 1.0, e = 0.8, b = 100.0) => {
            let mut work = [0.0; 8];
            let mut q = [0.0; 2];
            gray_enclosure_heat_flows(
                2,
                &[0.0, f, f, 0.0],
                &[a, a],
                &[e, e],
                &[b, 2.0 * b],
                &mut work,
                &mut q,
            )
            .map(|()| q)
        };
    }
    // The whole number of shields: 0, 1 and the largest value.
    for shields in [0, 1, u32::MAX] {
        sweep("shielded_plates_exchange", [0.8, 0.7, 0.1], |[a, b, c]| {
            shielded_plates_exchange(a, b, c, shields)
        });
    }
}

#[test]
fn spheres() {
    sweeps! {
        sphere_to_coaxial_disk(r = 1.0, h = 3.0) => sphere_to_coaxial_disk(r, h);
        sphere_to_rectangle_corner(a = 1.0, b = 1.0, h = 2.0) => sphere_to_rectangle_corner(a, b, h);
        concentric_spheres(a = 1.0, b = 2.0) => concentric_spheres(a, b);
        sphere_to_parallel_rectangle_offset(a = 0.0, b = 1.0, c = 0.0, d = 1.0, h = 2.0) => sphere_to_parallel_rectangle_offset(a, b, c, d, h);
        sphere_to_coaxial_annulus(a = 0.5, b = 2.0, h = 1.0) => sphere_to_coaxial_annulus(a, b, h);
        sphere_to_triangle(a = 1.0, b = 1.0, c = 2.0, d = 2.0, e = 1.0, f = 3.0) => sphere_to_triangle([a, 0.0, 1.0], [b, c, d], [e, f, 2.0]);
    }
}

#[test]
fn strips_and_tubes() {
    sweeps! {
        crossed_strings(a = 3.0, b = 1.0, w = 1.0) => crossed_strings(a, b, w);
        parallel_strips(w = 1.0, h = 1.0) => parallel_strips(w, h);
        strips_common_edge(a = 1.0, b = 1.0, t = 1.0) => strips_common_edge(a, b, t);
        parallel_strips_offset(a = 1.0, b = 1.0, s = 0.5, h = 1.0) => parallel_strips_offset(a, b, s, h);
        parallel_cylinders(r = 1.0, d = 3.0) => parallel_cylinders(r, d);
        concentric_cylinders(a = 1.0, b = 2.0) => concentric_cylinders(a, b);
        plane_to_tube_row(d = 1.0, s = 2.0) => plane_to_tube_row(d, s);
        strip_to_cylinder(r = 1.0, a = 0.0, b = 1.0, c = 2.0) => strip_to_cylinder(r, a, b, c);
        parallel_cylinders_unequal(a = 1.0, b = 2.0, d = 5.0) => parallel_cylinders_unequal(a, b, d);
    }
}

#[test]
fn polygons() {
    for max_depth in [1, 48] {
        for max_leaves in [1, 64] {
            sweep(
                "polygon_view_factor",
                [1.0, 1.0, 1.0e-8, 1.0e-6],
                |[x, z, flat_tol, rel_tol]| {
                    let a = [[0.0, 0.0, 0.0], [x, 0.0, 0.0], [0.0, 1.0, 0.0]];
                    let b = [[0.0, 0.0, z], [1.0, 0.0, z], [0.0, 1.0, z]];
                    let mut work = [[0.0; 3]; 8];
                    let options = PolygonOptions {
                        flat_tol,
                        rel_tol,
                        max_depth,
                        max_leaves,
                    };
                    polygon_view_factor(&a, &b, &mut work, &options).map(|r| r.f_ab)
                },
            );
        }
    }
    // Whole numbers outside the range give an error, not a panic.
    let tri = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    for (max_depth, max_leaves) in [(0, 1), (49, 1), (u32::MAX, 1), (1, 0), (1, u32::MAX)] {
        let options = PolygonOptions {
            max_depth,
            max_leaves,
            ..PolygonOptions::default()
        };
        let mut work = [[0.0; 3]; 8];
        run("polygon_view_factor", &[], || {
            polygon_view_factor(&tri, &tri, &mut work, &options).map(|r| r.f_ab)
        });
    }
    for n in [0, 1, 3, usize::MAX] {
        assert!(polygon_work_len(n, n) >= n.min(2), "polygon_work_len({n})");
        assert_eq!(polygon_work_len(n, usize::MAX), usize::MAX);
    }
}

#[test]
fn empty_lists_and_wrong_lengths() {
    let mut q = [0.0; 2];
    let mut work = [0.0; 8];
    let ok = [1.0, 1.0];
    for n in [0, 1, 3, usize::MAX] {
        for len in [0, 1, 2, 3, 4, 5] {
            let list = vec![0.5; len];
            run("gray_enclosure_heat_flows", &[], || {
                gray_enclosure_heat_flows(n, &list, &ok, &ok, &ok, &mut work, &mut q)
            });
            run("gray_enclosure_heat_flows", &[], || {
                gray_enclosure_heat_flows(
                    2,
                    &[0.0, 1.0, 1.0, 0.0],
                    &list,
                    &list,
                    &list,
                    &mut work,
                    &mut q,
                )
            });
        }
    }
    let (mut short, mut short2) = ([0.0; 0], [0.0; 0]);
    run("gray_enclosure_heat_flows", &[], || {
        gray_enclosure_heat_flows(
            2,
            &[0.0, 1.0, 1.0, 0.0],
            &ok,
            &ok,
            &ok,
            &mut short,
            &mut short2,
        )
    });
    run("summation_remainder", &[], || {
        summation_remainder::<f64>(&[])
    });
    run("summation_remainder", &[], || {
        summation_remainder(&[0.5; 1000])
    });
    let mut small = [[0.0; 3]; 1];
    let tri = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let options = PolygonOptions::default();
    for (a, b) in [
        (&tri[..0], &tri[..]),
        (&tri[..], &tri[..0]),
        (&tri[..1], &tri[..2]),
        (&tri[..2], &tri[..2]),
    ] {
        run("polygon_view_factor", &[], || {
            polygon_view_factor(a, b, &mut small, &options)
        });
        run("polygon_view_factor", &[], || {
            polygon_view_factor(a, b, &mut [], &options)
        });
    }
}
