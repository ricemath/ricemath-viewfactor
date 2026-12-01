//! Tests of the sphere views: the replay of every fixture row (routes O and X) and
//! properties of the view factors (route P).

mod common;

use ricemath_viewfactor::Error;
use ricemath_viewfactor::sphere_views::{
    concentric_spheres, sphere_to_coaxial_disk, sphere_to_rectangle_corner,
};

/// Rows, error rows and route X rows: `sphere_to_coaxial_disk`,
/// `sphere_to_rectangle_corner`, `concentric_spheres`.
const COUNTS_F64: [(usize, usize, usize); 3] = [(21, 8, 8), (65, 12, 0), (19, 10, 0)];
const COUNTS_F32: [(usize, usize, usize); 3] = [(21, 8, 0), (65, 12, 0), (19, 10, 0)];

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("sphere_to_coaxial_disk", |a| {
        sphere_to_coaxial_disk(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), COUNTS_F64[0]);
    let r = common::replay::<f64, _>("sphere_to_rectangle_corner", |a| {
        sphere_to_rectangle_corner(a[0], a[1], a[2])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), COUNTS_F64[1]);
    let r = common::replay::<f64, _>("concentric_spheres", |a| concentric_spheres(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows, r.x_rows), COUNTS_F64[2]);
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("sphere_to_coaxial_disk", |a| {
        sphere_to_coaxial_disk(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), COUNTS_F32[0]);
    let r = common::replay::<f32, _>("sphere_to_rectangle_corner", |a| {
        sphere_to_rectangle_corner(a[0], a[1], a[2])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), COUNTS_F32[1]);
    let r = common::replay::<f32, _>("concentric_spheres", |a| concentric_spheres(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows, r.x_rows), COUNTS_F32[2]);
}

/// Route P: four large rectangles around the foot of the normal, and one large disk,
/// each give the view factor of a half space.
#[test]
fn large_targets_tend_to_one_half() {
    let quadrant = sphere_to_rectangle_corner(1e8_f64, 1e8, 1.0).unwrap();
    assert!(
        (4.0 * quadrant - 0.5).abs() <= 1e-7,
        "four rectangles: {quadrant}"
    );
    let disk = sphere_to_coaxial_disk(1e8_f64, 1.0).unwrap();
    assert!((disk - 0.5).abs() <= 1e-7, "large disk: {disk}");
}

/// Route P: a small disk far from the sphere is close to `r^2 / (4 h^2)`.
#[test]
fn small_disk_is_the_far_limit() {
    let (r, h) = (1e-4_f64, 1.0_f64);
    let f = sphere_to_coaxial_disk(r, h).unwrap();
    let far = (r * r) / (4.0 * h * h);
    assert!((f - far).abs() <= 1e-8 * far.abs(), "f={f} far={far}");
}

/// Route P: the outer sphere of radius 2 sees the inner sphere of radius 1 with `F = 1/4`.
#[test]
fn concentric_ratio_is_exact() {
    assert_eq!(concentric_spheres(1.0_f64, 2.0), Ok(0.25));
}

/// Route P: the f32 functions agree with the f64 functions, two points per function.
#[test]
fn f32_agrees_with_f64() {
    let tol = 32.0 * f64::from(f32::EPSILON);
    for (r, h) in [(1.0_f32, 1.0), (0.25, 2.0)] {
        let x = sphere_to_coaxial_disk(r, h).unwrap();
        let y = sphere_to_coaxial_disk(f64::from(r), f64::from(h)).unwrap();
        assert!(
            (f64::from(x) - y).abs() <= tol * y.abs(),
            "disk {r} {h}: {x} {y}"
        );
    }
    for (a, b, h) in [(1.0_f32, 2.0, 1.0), (0.5, 0.5, 3.0)] {
        let x = sphere_to_rectangle_corner(a, b, h).unwrap();
        let y = sphere_to_rectangle_corner(f64::from(a), f64::from(b), f64::from(h)).unwrap();
        assert!(
            (f64::from(x) - y).abs() <= tol * y.abs(),
            "rectangle {a} {b} {h}: {x} {y}"
        );
    }
    for (ri, ro) in [(1.0_f32, 2.0), (0.3, 1.7)] {
        let x = concentric_spheres(ri, ro).unwrap();
        let y = concentric_spheres(f64::from(ri), f64::from(ro)).unwrap();
        assert!(
            (f64::from(x) - y).abs() <= tol * y.abs(),
            "spheres {ri} {ro}: {x} {y}"
        );
    }
}

/// The input checks come first, in the order of the arguments.
#[test]
fn inputs_are_checked_in_order() {
    assert!(matches!(
        sphere_to_coaxial_disk(-1.0_f64, f64::NAN),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    assert!(matches!(
        sphere_to_coaxial_disk(1.0_f32, 0.0),
        Err(Error::InvalidInput { name: "h", .. })
    ));
    assert!(matches!(
        sphere_to_rectangle_corner(f64::INFINITY, 1.0, 1.0),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert!(matches!(
        sphere_to_rectangle_corner(1.0_f64, -2.0, f64::NAN),
        Err(Error::InvalidInput { name: "b", .. })
    ));
    assert!(matches!(
        sphere_to_rectangle_corner(1.0_f32, 1.0, f32::NAN),
        Err(Error::InvalidInput { name: "h", .. })
    ));
    assert!(matches!(
        concentric_spheres(0.0_f64, 1.0),
        Err(Error::InvalidInput {
            name: "r_inner",
            ..
        })
    ));
    assert!(matches!(
        concentric_spheres(2.0_f64, 1.0),
        Err(Error::InvalidInput {
            name: "r_outer",
            ..
        })
    ));
    assert!(matches!(
        concentric_spheres(1.0_f32, 1.0),
        Err(Error::InvalidInput {
            name: "r_outer",
            ..
        })
    ));
}
