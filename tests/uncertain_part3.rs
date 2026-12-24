//! Forms with an uncertainty of `sphere_views`, `strips_2d` and `tubes_2d`.
//!
//! Given a test point, the `_u` value has the bits of the plain result and all inputs exact give
//! `std_dev` 0. A nominal value within 2 standard deviations of a range limit gives `near_limit`.
//! A slope that is infinite (the edge of a range) is unavailable in `_propagate` and in `_u` with
//! an uncertain input, and the plain value comes back when all inputs are exact. A fixed-seed
//! Monte Carlo run of the plain call agrees with the `std_dev` (five functions, one with linked
//! inputs). None of these functions has a seam: see docs/uncertainty-scope.md. The 50-digit
//! reference is replayed by `tests/uncertain_u.rs`.
use ricemath_viewfactor::sphere_views::*;
use ricemath_viewfactor::strips_2d::*;
use ricemath_viewfactor::tubes_2d::*;
use ricemath_viewfactor::uncertain::{Measured, Uncertain, UncertainError, WarningKind};

fn m(v: f64, u: f64) -> Measured<f64> {
    Measured::new(v, u).unwrap()
}

#[test]
fn value_bits_and_exact_inputs() {
    let e = Measured::exact;
    let cases: [(Uncertain<f64>, f64); 14] = [
        (
            sphere_to_coaxial_disk_u(e(1.0), e(1.5)).unwrap(),
            sphere_to_coaxial_disk(1.0, 1.5).unwrap(),
        ),
        (
            sphere_to_rectangle_corner_u(e(1.0), e(2.0), e(1.5)).unwrap(),
            sphere_to_rectangle_corner(1.0, 2.0, 1.5).unwrap(),
        ),
        (
            concentric_spheres_u(e(1.0), e(2.0)).unwrap(),
            concentric_spheres(1.0, 2.0).unwrap(),
        ),
        (
            sphere_to_parallel_rectangle_offset_u(e(-1.0), e(2.0), e(-0.5), e(1.5), e(1.2))
                .unwrap(),
            sphere_to_parallel_rectangle_offset(-1.0, 2.0, -0.5, 1.5, 1.2).unwrap(),
        ),
        (
            sphere_to_coaxial_annulus_u(e(0.0), e(1.0), e(1.5)).unwrap(),
            sphere_to_coaxial_annulus(0.0, 1.0, 1.5).unwrap(),
        ),
        (
            crossed_strings_u(e(3.0), e(2.0), e(1.0)).unwrap(),
            crossed_strings(3.0, 2.0, 1.0).unwrap(),
        ),
        (
            parallel_strips_u(e(1.0), e(1.5)).unwrap(),
            parallel_strips(1.0, 1.5).unwrap(),
        ),
        (
            strips_common_edge_u(e(1.0), e(2.0), e(1.0)).unwrap(),
            strips_common_edge(1.0, 2.0, 1.0).unwrap(),
        ),
        (
            parallel_strips_offset_u(e(1.0), e(2.0), e(0.5), e(1.5)).unwrap(),
            parallel_strips_offset(1.0, 2.0, 0.5, 1.5).unwrap(),
        ),
        (
            parallel_cylinders_u(e(1.0), e(3.0)).unwrap(),
            parallel_cylinders(1.0, 3.0).unwrap(),
        ),
        (
            concentric_cylinders_u(e(1.0), e(2.0)).unwrap(),
            concentric_cylinders(1.0, 2.0).unwrap(),
        ),
        (
            plane_to_tube_row_u(e(1.0), e(2.5)).unwrap(),
            plane_to_tube_row(1.0, 2.5).unwrap(),
        ),
        (
            strip_to_cylinder_u(e(1.0), e(-1.0), e(2.0), e(3.0)).unwrap(),
            strip_to_cylinder(1.0, -1.0, 2.0, 3.0).unwrap(),
        ),
        (
            parallel_cylinders_unequal_u(e(1.0), e(2.0), e(4.0)).unwrap(),
            parallel_cylinders_unequal(1.0, 2.0, 4.0).unwrap(),
        ),
    ];
    for (i, (u, plain)) in cases.iter().enumerate() {
        assert_eq!(u.value.to_bits(), plain.to_bits(), "case {i}");
        assert_eq!(u.std_dev, 0.0, "case {i}");
        assert!(u.warning.is_none(), "case {i}");
    }
}

fn warned(r: Result<Uncertain<f64>, UncertainError>) -> &'static str {
    let w = r.unwrap().warning.expect("a warning");
    assert_eq!(w.kind, WarningKind::NearLimit);
    w.input
}

#[test]
fn near_limit_names_the_input() {
    assert_eq!(
        warned(sphere_to_coaxial_disk_u(m(1.0, 0.0), m(0.1, 0.06))),
        "h"
    );
    assert_eq!(
        warned(concentric_spheres_u(m(1.0, 0.0), m(1.1, 0.06))),
        "r_outer"
    );
    assert_eq!(
        warned(concentric_spheres_u(m(0.1, 0.06), m(3.0, 0.0))),
        "r_inner"
    );
    assert_eq!(warned(parallel_strips_u(m(0.1, 0.06), m(1.0, 0.0))), "w");
    assert_eq!(
        warned(strips_common_edge_u(m(1.0, 0.0), m(1.0, 0.0), m(0.1, 0.06))),
        "angle"
    );
    assert_eq!(warned(parallel_cylinders_u(m(1.0, 0.0), m(2.1, 0.06))), "d");
    assert_eq!(warned(plane_to_tube_row_u(m(1.0, 0.06), m(1.1, 0.0))), "d");
    assert_eq!(
        warned(parallel_cylinders_unequal_u(
            m(1.0, 0.0),
            m(2.0, 0.0),
            m(3.1, 0.06)
        )),
        "d"
    );
    // A nominal value far from each limit gives no warning.
    assert!(
        parallel_cylinders_u(m(1.0, 0.01), m(3.0, 0.01))
            .unwrap()
            .warning
            .is_none()
    );
}

#[test]
fn infinite_slope_at_the_edge_of_the_range() {
    // d = 2 r: the slope of the square root is infinite.
    let exact = parallel_cylinders_u(Measured::<f64>::exact(1.0), Measured::exact(2.0)).unwrap();
    assert_eq!(
        exact.value.to_bits(),
        parallel_cylinders::<f64>(1.0, 2.0).unwrap().to_bits()
    );
    assert_eq!(exact.std_dev, 0.0);
    assert!(matches!(
        parallel_cylinders_u(m(1.0, 0.01), m(2.0, 0.01)),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        parallel_cylinders_propagate([1.0, 2.0], [0.0, 0.0], None),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        plane_to_tube_row_u(m(1.0, 0.01), m(1.0, 0.01)),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        parallel_cylinders_unequal_u(m(1.0, 0.01), m(2.0, 0.01), m(3.0, 0.01)),
        Err(UncertainError::Unavailable(_))
    ));
}

#[test]
fn bad_std_dev_and_correlation() {
    assert!(Measured::new(1.0, -0.1).is_err());
    let bad = [[1.0, 0.5], [0.4, 1.0]];
    assert!(matches!(
        parallel_strips_propagate([1.0, 1.5], [0.1, 0.1], Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    let diag = [[2.0, 0.0], [0.0, 1.0]];
    assert!(parallel_strips_propagate([1.0, 1.5], [0.1, 0.1], Some(&diag)).is_err());
    let indefinite = [[1.0, 2.0], [2.0, 1.0]];
    assert!(parallel_strips_propagate([1.0, 1.5], [0.1, 0.1], Some(&indefinite)).is_err());
    // The gradient holds the derivative of an exact input too.
    let p = parallel_strips_propagate([1.0, 1.5], [0.0, 0.1], None).unwrap();
    assert!(p.gradient[0] != 0.0 && p.gradient[1] != 0.0);
}

/// A fixed-seed generator (splitmix64) and a normal draw (Box-Muller).
struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (Self::bits53(z) + 0.5) / 9_007_199_254_740_992.0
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

/// Standard deviation of `f` over draws; the first two inputs have the correlation `rho`.
fn monte_carlo<const N: usize>(
    f: impl Fn(&[f64; N]) -> f64,
    x: [f64; N],
    u: [f64; N],
    rho: f64,
) -> f64 {
    let mut rng = Rng(12345);
    let n = 100_000;
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let mut z = [0.0; N];
        for e in &mut z {
            *e = rng.normal();
        }
        z[1] = rho * z[0] + (1.0 - rho * rho).sqrt() * z[1];
        let mut a = x;
        for i in 0..N {
            a[i] += u[i] * z[i];
        }
        let v = f(&a);
        s += v;
        s2 += v * v;
    }
    let mean = s / f64::from(n);
    (s2 / f64::from(n) - mean * mean).sqrt()
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 0.03 * b, "{a} against Monte Carlo {b}");
}

#[test]
fn monte_carlo_agrees() {
    let u = 0.02;
    let p = sphere_to_rectangle_corner_propagate([1.0, 2.0, 1.5], [u; 3], None).unwrap();
    let x = [1.0, 2.0, 1.5];
    close(
        p.output.std_dev,
        monte_carlo(
            |x| sphere_to_rectangle_corner(x[0], x[1], x[2]).unwrap(),
            x,
            [u; 3],
            0.0,
        ),
    );
    let x = [1.0, 2.0, 0.5, 1.5];
    let p = parallel_strips_offset_propagate(x, [u; 4], None).unwrap();
    close(
        p.output.std_dev,
        monte_carlo(
            |x| parallel_strips_offset(x[0], x[1], x[2], x[3]).unwrap(),
            x,
            [u; 4],
            0.0,
        ),
    );
    let p = parallel_cylinders_propagate([1.0, 3.0], [u; 2], None).unwrap();
    close(
        p.output.std_dev,
        monte_carlo(
            |x| parallel_cylinders(x[0], x[1]).unwrap(),
            [1.0, 3.0],
            [u; 2],
            0.0,
        ),
    );
    let x = [1.0, -1.0, 2.0, 3.0];
    let p = strip_to_cylinder_propagate(x, [u; 4], None).unwrap();
    close(
        p.output.std_dev,
        monte_carlo(
            |x| strip_to_cylinder(x[0], x[1], x[2], x[3]).unwrap(),
            x,
            [u; 4],
            0.0,
        ),
    );
    // Linked inputs: the two radii move together (correlation 0.9).
    let r = [[1.0, 0.9], [0.9, 1.0]];
    let p = concentric_spheres_propagate([1.0, 2.0], [u; 2], Some(&r)).unwrap();
    let mc = monte_carlo(
        |x| concentric_spheres(x[0], x[1]).unwrap(),
        [1.0, 2.0],
        [u; 2],
        0.9,
    );
    close(p.output.std_dev, mc);
    let independent = concentric_spheres_propagate([1.0, 2.0], [u; 2], None).unwrap();
    assert!((independent.output.std_dev - p.output.std_dev).abs() > 1e-4);
}
