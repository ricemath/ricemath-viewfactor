//! Forms with an uncertainty of `cylinder_enclosure`, `disk_pairs` and `cones`.
//!
//! Given a test point, the value of a `_u` form has the bits of the plain result; the gradient
//! of the `_propagate` form agrees with a central difference of the plain call (a sanity
//! check; the 50-digit reference is `tests/data/uncertain_reference.tsv`); a nominal value
//! within 2 standard deviations of a range limit gives `near_limit`; a fixed-seed Monte Carlo
//! run of the plain call agrees with the `std_dev` for small standard deviations.
use ricemath_viewfactor::cones::*;
use ricemath_viewfactor::cylinder_enclosure::*;
use ricemath_viewfactor::disk_pairs::*;
use ricemath_viewfactor::element_views::*;
use ricemath_viewfactor::offset_rectangles::*;
use ricemath_viewfactor::rectangle_pairs::*;
use ricemath_viewfactor::relations::*;
use ricemath_viewfactor::sphere_views::*;
use ricemath_viewfactor::strips_2d::*;
use ricemath_viewfactor::tubes_2d::*;
use ricemath_viewfactor::uncertain::{Measured, UncertainError, WarningKind};

/// One case: the plain function, the `_propagate` form and a nominal point.
struct Case<const N: usize> {
    name: &'static str,
    plain: fn(&[f64; N]) -> f64,
    prop: fn([f64; N], [f64; N]) -> ricemath_viewfactor::uncertain::Propagated<f64, N>,
    x: [f64; N],
}

macro_rules! case {
    ($name:ident, $prop:ident, $n:tt, $x:expr) => {
        Case::<$n> {
            name: stringify!($name),
            plain: |x| call!($name, x, $n),
            prop: |x, u| $prop(x, u, None).unwrap(),
            x: $x,
        }
    };
}
macro_rules! call {
    ($f:ident, $x:ident, 1) => {
        $f($x[0]).unwrap()
    };
    ($f:ident, $x:ident, 2) => {
        $f($x[0], $x[1]).unwrap()
    };
    ($f:ident, $x:ident, 3) => {
        $f($x[0], $x[1], $x[2]).unwrap()
    };
    ($f:ident, $x:ident, 4) => {
        $f($x[0], $x[1], $x[2], $x[3]).unwrap()
    };
    ($f:ident, $x:ident, 5) => {
        $f($x[0], $x[1], $x[2], $x[3], $x[4]).unwrap()
    };
}

fn check<const N: usize>(c: &Case<N>) {
    let u = [0.0; N];
    let p = (c.prop)(c.x, u);
    assert_eq!(
        p.output.value.to_bits(),
        (c.plain)(&c.x).to_bits(),
        "{}",
        c.name
    );
    assert_eq!(p.output.std_dev, 0.0, "{}", c.name);
    assert!(p.output.warning.is_none(), "{}", c.name);
    for i in 0..N {
        let step = 1e-6 * c.x[i].max(1e-3);
        let (mut a, mut b) = (c.x, c.x);
        a[i] += step;
        b[i] -= step;
        let fd = ((c.plain)(&a) - (c.plain)(&b)) / (2.0 * step);
        let g = p.gradient[i];
        assert!(
            (g - fd).abs() <= 1e-6 * fd.abs().max(1e-3),
            "{} input {i}: gradient {g} difference {fd}",
            c.name
        );
    }
}

#[test]
fn value_bits_zero_std_dev_and_gradient() {
    check(&case!(
        cone_lateral_to_base,
        cone_lateral_to_base_propagate,
        1,
        [0.5]
    ));
    check(&case!(
        cone_lateral_to_lateral,
        cone_lateral_to_lateral_propagate,
        1,
        [0.7]
    ));
    check(&case!(
        frustum_end_to_lateral,
        frustum_end_to_lateral_propagate,
        3,
        [1.0, 2.0, 1.5]
    ));
    check(&case!(
        frustum_lateral_to_end,
        frustum_lateral_to_end_propagate,
        3,
        [1.0, 2.0, 1.5]
    ));
    check(&case!(
        cylinder_end_to_end,
        cylinder_end_to_end_propagate,
        2,
        [1.0, 2.5]
    ));
    check(&case!(
        cylinder_end_to_side,
        cylinder_end_to_side_propagate,
        2,
        [1.0, 2.5]
    ));
    check(&case!(
        cylinder_side_to_end,
        cylinder_side_to_end_propagate,
        2,
        [1.0, 2.5]
    ));
    check(&case!(
        cylinder_side_to_self,
        cylinder_side_to_self_propagate,
        2,
        [1.0, 2.5]
    ));
}

#[test]
fn value_bits_zero_std_dev_and_gradient_part2() {
    let co = [1.0, 2.0, 3.0];
    check(&case!(
        coaxial_cylinders_outer_to_inner,
        coaxial_cylinders_outer_to_inner_propagate,
        3,
        co
    ));
    check(&case!(
        coaxial_cylinders_inner_to_outer,
        coaxial_cylinders_inner_to_outer_propagate,
        3,
        co
    ));
    check(&case!(
        coaxial_cylinders_outer_to_self,
        coaxial_cylinders_outer_to_self_propagate,
        3,
        co
    ));
    check(&case!(
        coaxial_cylinders_outer_to_end,
        coaxial_cylinders_outer_to_end_propagate,
        3,
        co
    ));
    check(&case!(
        coaxial_disks,
        coaxial_disks_propagate,
        3,
        [1.0, 0.7, 1.2]
    ));
    check(&case!(
        disk_to_coaxial_annulus,
        disk_to_coaxial_annulus_propagate,
        4,
        [1.0, 0.5, 2.0, 1.2]
    ));
    check(&case!(
        annulus_to_coaxial_disk,
        annulus_to_coaxial_disk_propagate,
        4,
        [0.5, 2.0, 1.0, 1.2]
    ));
    check(&case!(
        annulus_to_coaxial_annulus,
        annulus_to_coaxial_annulus_propagate,
        5,
        [0.5, 1.0, 0.4, 2.0, 1.2]
    ));
}

#[test]
fn inner_radius_zero_has_derivative_zero() {
    let p = disk_to_coaxial_annulus_propagate([1.0_f64, 0.0, 2.0, 1.2], [0.0; 4], None).unwrap();
    assert_eq!(p.gradient[1], 0.0);
    let p = annulus_to_coaxial_disk_propagate([0.0_f64, 2.0, 1.0, 1.2], [0.0; 4], None).unwrap();
    assert_eq!(p.gradient[0], 0.0);
}

#[test]
fn near_limit_names_the_input() {
    let m = |v, u| Measured::new(v, u).unwrap();
    let f = cylinder_end_to_end_u(m(1.0_f64, 0.01), m(2.0, 1.1)).unwrap();
    let w = f.warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "h"));
    assert_eq!(w.to_string(), "near_limit: h");
    let f = cone_lateral_to_base_u(m(1.5_f64, 0.05)).unwrap();
    assert_eq!(f.warning.unwrap().input, "half_angle");
    let f = coaxial_cylinders_outer_to_self_u(m(1.0_f64, 0.0), m(1.05, 0.03), m(3.0, 0.0)).unwrap();
    assert_eq!(f.warning.unwrap().input, "r_outer");
    let f = coaxial_cylinders_outer_to_self_u(m(1.0_f64, 0.03), m(1.05, 0.0), m(3.0, 0.0)).unwrap();
    assert_eq!(f.warning.unwrap().input, "r_inner");
    // An exact input never warns, also at a limit of its range.
    let f =
        disk_to_coaxial_annulus_u(m(1.0_f64, 0.0), m(0.0, 0.0), m(2.0, 0.0), m(1.0, 0.0)).unwrap();
    assert!(f.warning.is_none());
    // Display with and without a warning.
    let s = std::format!("{}", cone_lateral_to_base_u(m(1.5_f64, 0.05)).unwrap());
    assert!(s.contains(" +/- ") && s.ends_with("(warning: near_limit: half_angle)"));
}

#[test]
fn errors() {
    let m = Measured::exact;
    assert!(matches!(
        Measured::new(1.0_f64, -0.1),
        Err(UncertainError::BadStdDev { input: "" })
    ));
    assert!(matches!(
        cylinder_end_to_end_u(m(-1.0_f64), m(1.0)),
        Err(UncertainError::Plain(_))
    ));
    // The nominal value outside the range is an error even with a large std_dev.
    assert!(cone_lateral_to_base_u(Measured::new(2.0_f64, 5.0).unwrap()).is_err());
    let e = cylinder_end_to_end_propagate([1.0_f64, 1.0], [0.1, f64::NAN], None).unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "h" });
    let bad = [[1.0, 0.5], [0.4, 1.0]];
    assert!(matches!(
        cylinder_end_to_end_propagate([1.0_f64, 1.0], [0.1, 0.1], Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    let diag = [[2.0, 0.0], [0.0, 1.0]];
    assert!(cylinder_end_to_end_propagate([1.0_f64, 1.0], [0.1, 0.1], Some(&diag)).is_err());
    let not_psd = [[1.0, 1.5], [1.5, 1.0]];
    assert!(cylinder_end_to_end_propagate([1.0_f64, 1.0], [0.1, 0.1], Some(&not_psd)).is_err());
    let full = [[1.0, 1.0], [1.0, 1.0]];
    assert!(cylinder_end_to_end_propagate([1.0_f64, 1.0], [0.1, 0.1], Some(&full)).is_ok());
}

#[test]
fn f32_value_bits_and_rounding() {
    let m = |v| Measured::new(v, 0.01_f32).unwrap();
    let f = coaxial_cylinders_outer_to_inner_u(m(1.0_f32), m(2.0), m(3.0)).unwrap();
    let plain = coaxial_cylinders_outer_to_inner(1.0_f32, 2.0, 3.0).unwrap();
    assert_eq!(f.value.to_bits(), plain.to_bits());
    let d = coaxial_cylinders_outer_to_inner_u(
        Measured::new(1.0_f64, 0.01).unwrap(),
        Measured::new(2.0, 0.01).unwrap(),
        Measured::new(3.0, 0.01).unwrap(),
    )
    .unwrap();
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the f32 comparison rounds the f64 standard deviation on purpose; no checked conversion rounds f64 to f32"
    )]
    let rounded = d.std_dev as f32;
    assert_eq!(f.std_dev, rounded);
}

/// A fixed-seed generator (splitmix64) and a normal deviate by Box-Muller.
struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        Self::bits53(z ^ (z >> 31)) / 9_007_199_254_740_992.0 + 1e-17
    }
    /// The top 53 bits of `z` as an exact `f64` (two exact halves, no cast).
    fn bits53(z: u64) -> f64 {
        let v = z >> 11;
        f64::from(u32::try_from(v >> 32).unwrap()) * 4_294_967_296.0
            + f64::from(u32::try_from(v & 0xFFFF_FFFF).unwrap())
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.unit(), self.unit());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

/// The `std_dev` of 20000 draws of the plain call with correlation `rho` between inputs 0 and 1.
fn monte_carlo<const N: usize>(c: &Case<N>, u: [f64; N], rho: f64) -> f64 {
    let mut rng = Rng(12345);
    let (mut s, mut s2) = (0.0, 0.0);
    let n = 20000;
    for _ in 0..n {
        let mut z = [0.0; N];
        for zi in &mut z {
            *zi = rng.normal();
        }
        if N > 1 {
            z[1] = rho * z[0] + (1.0 - rho * rho).sqrt() * z[1];
        }
        let mut x = c.x;
        for i in 0..N {
            x[i] += u[i] * z[i];
        }
        let v = (c.plain)(&x);
        s += v;
        s2 += v * v;
    }
    let mean = s / f64::from(n);
    (s2 / f64::from(n) - mean * mean).sqrt()
}

#[test]
fn monte_carlo_independent_and_correlated() {
    let u = 0.01;
    let rel = |a: f64, b: f64| (a - b).abs() / b;
    let c = case!(
        cylinder_end_to_side,
        cylinder_end_to_side_propagate,
        2,
        [1.0, 2.5]
    );
    let p = (c.prop)(c.x, [u; 2]);
    assert!(rel(p.output.std_dev, monte_carlo(&c, [u; 2], 0.0)) < 0.05);
    let c = case!(coaxial_disks, coaxial_disks_propagate, 3, [1.0, 0.7, 1.2]);
    let p = (c.prop)(c.x, [u; 3]);
    assert!(rel(p.output.std_dev, monte_carlo(&c, [u; 3], 0.0)) < 0.05);
    let c = case!(
        frustum_end_to_lateral,
        frustum_end_to_lateral_propagate,
        3,
        [1.0, 2.0, 1.5]
    );
    let p = (c.prop)(c.x, [u; 3]);
    assert!(rel(p.output.std_dev, monte_carlo(&c, [u; 3], 0.0)) < 0.05);
    let c = case!(
        coaxial_cylinders_outer_to_self,
        coaxial_cylinders_outer_to_self_propagate,
        3,
        [1.0, 2.0, 3.0]
    );
    let p = (c.prop)(c.x, [u; 3]);
    assert!(rel(p.output.std_dev, monte_carlo(&c, [u; 3], 0.0)) < 0.05);
    // Correlated inputs: r and h of an end-to-side factor move together (rho = 0.9).
    let c = case!(
        cylinder_end_to_side,
        cylinder_end_to_side_propagate,
        2,
        [1.0, 2.5]
    );
    let r = [[1.0, 0.9], [0.9, 1.0]];
    let p = cylinder_end_to_side_propagate(c.x, [u; 2], Some(&r)).unwrap();
    assert!(rel(p.output.std_dev, monte_carlo(&c, [u; 2], 0.9)) < 0.05);
}

fn replay_row(name: &str, x: &[f64], u: &[f64]) -> (Vec<f64>, f64) {
    macro_rules! go {
        ($p:ident, $n:literal) => {{
            let xa: [f64; $n] = x.try_into().unwrap();
            let ua: [f64; $n] = u.try_into().unwrap();
            let r = $p(xa, ua, None).unwrap();
            (r.gradient.to_vec(), r.output.std_dev)
        }};
    }
    match name {
        "cone_lateral_to_base" => go!(cone_lateral_to_base_propagate, 1),
        "cone_lateral_to_lateral" => go!(cone_lateral_to_lateral_propagate, 1),
        "frustum_end_to_lateral" => go!(frustum_end_to_lateral_propagate, 3),
        "frustum_lateral_to_end" => go!(frustum_lateral_to_end_propagate, 3),
        "cylinder_end_to_end" => go!(cylinder_end_to_end_propagate, 2),
        "cylinder_end_to_side" => go!(cylinder_end_to_side_propagate, 2),
        "cylinder_side_to_end" => go!(cylinder_side_to_end_propagate, 2),
        "cylinder_side_to_self" => go!(cylinder_side_to_self_propagate, 2),
        "coaxial_cylinders_outer_to_inner" => go!(coaxial_cylinders_outer_to_inner_propagate, 3),
        "coaxial_cylinders_inner_to_outer" => go!(coaxial_cylinders_inner_to_outer_propagate, 3),
        "coaxial_cylinders_outer_to_self" => go!(coaxial_cylinders_outer_to_self_propagate, 3),
        "coaxial_cylinders_outer_to_end" => go!(coaxial_cylinders_outer_to_end_propagate, 3),
        "coaxial_disks" => go!(coaxial_disks_propagate, 3),
        "disk_to_coaxial_annulus" => go!(disk_to_coaxial_annulus_propagate, 4),
        "annulus_to_coaxial_disk" => go!(annulus_to_coaxial_disk_propagate, 4),
        "annulus_to_coaxial_annulus" => go!(annulus_to_coaxial_annulus_propagate, 5),
        "frustum_lateral_to_lateral" => go!(frustum_lateral_to_lateral_propagate, 3),
        "element_to_parallel_rectangle" => go!(element_to_parallel_rectangle_propagate, 3),
        "element_to_perpendicular_rectangle" => {
            go!(element_to_perpendicular_rectangle_propagate, 3)
        }
        "element_to_coaxial_disk" => go!(element_to_coaxial_disk_propagate, 2),
        "element_to_sphere" => go!(element_to_sphere_propagate, 2),
        "element_to_parallel_rectangle_offset" => {
            go!(element_to_parallel_rectangle_offset_propagate, 5)
        }
        "element_to_perpendicular_rectangle_offset" => {
            go!(element_to_perpendicular_rectangle_offset_propagate, 5)
        }
        "element_to_parallel_disk_offset" => go!(element_to_parallel_disk_offset_propagate, 3),
        "element_to_parallel_annulus_offset" => {
            go!(element_to_parallel_annulus_offset_propagate, 4)
        }
        "parallel_rectangles" => go!(parallel_rectangles_propagate, 3),
        "perpendicular_rectangles" => go!(perpendicular_rectangles_propagate, 3),
        "parallel_rectangles_offset" => go!(parallel_rectangles_offset_propagate, 9),
        "reciprocity" => go!(reciprocity_propagate, 3),
        "two_surface_exchange" => go!(two_surface_exchange_propagate, 5),
        "reradiating_exchange" => go!(reradiating_exchange_propagate, 5),
        "shielded_plates_exchange" => {
            let xa: [f64; 3] = x.try_into().unwrap();
            let ua: [f64; 3] = u.try_into().unwrap();
            let r = shielded_plates_exchange_propagate(xa, ua, None, 2).unwrap();
            (r.gradient.to_vec(), r.output.std_dev)
        }
        "sphere_to_coaxial_disk" => go!(sphere_to_coaxial_disk_propagate, 2),
        "sphere_to_rectangle_corner" => go!(sphere_to_rectangle_corner_propagate, 3),
        "concentric_spheres" => go!(concentric_spheres_propagate, 2),
        "sphere_to_parallel_rectangle_offset" => {
            go!(sphere_to_parallel_rectangle_offset_propagate, 5)
        }
        "sphere_to_coaxial_annulus" => go!(sphere_to_coaxial_annulus_propagate, 3),
        "crossed_strings" => go!(crossed_strings_propagate, 3),
        "parallel_strips" => go!(parallel_strips_propagate, 2),
        "strips_common_edge" => go!(strips_common_edge_propagate, 3),
        "parallel_strips_offset" => go!(parallel_strips_offset_propagate, 4),
        "parallel_cylinders" => go!(parallel_cylinders_propagate, 2),
        "concentric_cylinders" => go!(concentric_cylinders_propagate, 2),
        "plane_to_tube_row" => go!(plane_to_tube_row_propagate, 2),
        "strip_to_cylinder" => go!(strip_to_cylinder_propagate, 4),
        "parallel_cylinders_unequal" => go!(parallel_cylinders_unequal_propagate, 3),
        _ => panic!("unknown function {name}"),
    }
}

#[test]
fn replay_mpmath_reference() {
    let text = include_str!("data/uncertain_reference.tsv");
    let list = |s: &str| -> Vec<f64> { s.split(',').map(|v| v.parse().unwrap()).collect() };
    // Relative 1e-9; the absolute part only covers a derivative that is exactly zero.
    let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b.abs() + 1e-14;
    let mut rows = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty() && !l.starts_with("function\t"))
    {
        let f: Vec<&str> = line.split('\t').collect();
        let (x, u, g) = (list(f[1]), list(f[2]), list(f[3]));
        let (grad, std) = replay_row(f[0], &x, &u);
        for (a, b) in grad.iter().zip(&g) {
            assert!(near(*a, *b), "{}: gradient {a} reference {b}", f[0]);
        }
        let s: f64 = f[4].parse().unwrap();
        assert!(near(std, s), "{}: std_dev {std} reference {s}", f[0]);
        rows += 1;
    }
    assert_eq!(rows, 94);
}
