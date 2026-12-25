//! Forms with an uncertainty of `cones` (frustum), `element_views`, `offset_rectangles`,
//! `rectangle_pairs` and `relations`.
//!
//! Given a test point, the value of a `_propagate` form has the bits of the plain result, all
//! inputs exact give `std_dev` 0, and the gradient agrees with a central difference. A nominal
//! value within 2 standard deviations of a range limit gives `near_limit`. A fixed-seed Monte
//! Carlo run of the plain call agrees with the `std_dev` (five functions, one with linked inputs).
//! None of these forms has a seam that is a corner or a jump: the branches of the plain code are
//! algebraic forms of one function (see docs/uncertainty-scope.md). The 50-digit reference
//! `tests/data/uncertain_reference.tsv` is replayed by `tests/uncertain_u.rs`.
use ricemath_viewfactor::cones::*;
use ricemath_viewfactor::element_views::*;
use ricemath_viewfactor::offset_rectangles::*;
use ricemath_viewfactor::rectangle_pairs::*;
use ricemath_viewfactor::relations::*;
use ricemath_viewfactor::uncertain::{Measured, Propagated, UncertainError, WarningKind};

fn check<const N: usize>(
    name: &str,
    plain: fn(&[f64; N]) -> f64,
    prop: fn([f64; N], [f64; N]) -> Propagated<f64, N>,
    x: [f64; N],
) {
    let p = prop(x, [0.0; N]);
    assert_eq!(p.output.value.to_bits(), plain(&x).to_bits(), "{name}");
    assert_eq!(p.output.std_dev, 0.0, "{name}");
    assert!(p.output.warning.is_none(), "{name}");
    for i in 0..N {
        // Fourth-order central difference: the corner sums cancel, so a small step is noisy.
        let step = 1e-3 * x[i].abs().max(1e-2);
        let at = |d: f64| {
            let mut a = x;
            a[i] += d;
            plain(&a)
        };
        let fd =
            (8.0 * (at(step) - at(-step)) - (at(2.0 * step) - at(-2.0 * step))) / (12.0 * step);
        assert!(
            (p.gradient[i] - fd).abs() <= 1e-6 * fd.abs().max(1e-3),
            "{name} input {i}: {} against {fd}",
            p.gradient[i]
        );
    }
}

macro_rules! case {
    ($f:ident, $p:ident, $n:literal, $x:expr, |$a:ident| $call:expr) => {
        check(
            stringify!($f),
            |$a: &[f64; $n]| $call.unwrap(),
            |x, u| $p(x, u, None).unwrap(),
            $x,
        )
    };
}

#[test]
fn value_bits_zero_std_dev_and_gradient() {
    case!(
        frustum_lateral_to_lateral,
        frustum_lateral_to_lateral_propagate,
        3,
        [1.0, 2.0, 1.5],
        |x| frustum_lateral_to_lateral(x[0], x[1], x[2])
    );
    case!(
        element_to_parallel_rectangle,
        element_to_parallel_rectangle_propagate,
        3,
        [1.0, 2.0, 1.5],
        |x| element_to_parallel_rectangle(x[0], x[1], x[2])
    );
    case!(
        element_to_perpendicular_rectangle,
        element_to_perpendicular_rectangle_propagate,
        3,
        [1.0, 2.0, 1.5],
        |x| element_to_perpendicular_rectangle(x[0], x[1], x[2])
    );
    case!(
        element_to_coaxial_disk,
        element_to_coaxial_disk_propagate,
        2,
        [1.0, 1.5],
        |x| element_to_coaxial_disk(x[0], x[1])
    );
    case!(
        element_to_sphere,
        element_to_sphere_propagate,
        2,
        [1.0, 2.5],
        |x| element_to_sphere(x[0], x[1])
    );
    case!(
        element_to_parallel_rectangle_offset,
        element_to_parallel_rectangle_offset_propagate,
        5,
        [-1.0, 2.0, -0.5, 1.5, 1.2],
        |x| element_to_parallel_rectangle_offset(x[0], x[1], x[2], x[3], x[4])
    );
    case!(
        element_to_perpendicular_rectangle_offset,
        element_to_perpendicular_rectangle_offset_propagate,
        5,
        [1.0, -1.0, 2.0, 0.5, 1.5],
        |x| element_to_perpendicular_rectangle_offset(x[0], x[1], x[2], x[3], x[4])
    );
}

#[test]
fn value_bits_zero_std_dev_and_gradient_perp_offset() {
    case!(
        perpendicular_rectangles_offset,
        perpendicular_rectangles_offset_propagate,
        8,
        [0.5, 1.5, 0.0, 1.0, 0.25, 1.0, -0.5, 1.5],
        |x| perpendicular_rectangles_offset(
            Rect {
                x0: x[0],
                x1: x[1],
                y0: x[2],
                y1: x[3]
            },
            Rect {
                x0: x[4],
                x1: x[5],
                y0: x[6],
                y1: x[7]
            }
        )
    );
}

#[test]
fn value_bits_zero_std_dev_and_gradient_part2() {
    case!(
        element_to_parallel_disk_offset,
        element_to_parallel_disk_offset_propagate,
        3,
        [1.0, 1.5, 0.5],
        |x| element_to_parallel_disk_offset(x[0], x[1], x[2])
    );
    case!(
        element_to_parallel_annulus_offset,
        element_to_parallel_annulus_offset_propagate,
        4,
        [0.5, 1.0, 1.5, 0.5],
        |x| element_to_parallel_annulus_offset(x[0], x[1], x[2], x[3])
    );
    case!(
        parallel_rectangles,
        parallel_rectangles_propagate,
        3,
        [1.0, 2.0, 1.5],
        |x| parallel_rectangles(x[0], x[1], x[2])
    );
    case!(
        perpendicular_rectangles,
        perpendicular_rectangles_propagate,
        3,
        [1.0, 2.0, 1.5],
        |x| perpendicular_rectangles(x[0], x[1], x[2])
    );
    case!(
        parallel_rectangles_offset,
        parallel_rectangles_offset_propagate,
        9,
        [-1.0, 1.0, 0.0, 2.0, 0.5, 2.0, 0.5, 1.5, 1.3],
        |x| parallel_rectangles_offset(
            Rect {
                x0: x[0],
                x1: x[1],
                y0: x[2],
                y1: x[3]
            },
            Rect {
                x0: x[4],
                x1: x[5],
                y0: x[6],
                y1: x[7]
            },
            x[8]
        )
    );
    case!(
        reciprocity,
        reciprocity_propagate,
        3,
        [0.3, 1.0, 2.0],
        |x| reciprocity(x[0], x[1], x[2])
    );
    case!(
        two_surface_exchange,
        two_surface_exchange_propagate,
        5,
        [0.8, 0.6, 1.0, 2.0, 0.4],
        |x| two_surface_exchange(x[0], x[1], x[2], x[3], x[4])
    );
    case!(
        reradiating_exchange,
        reradiating_exchange_propagate,
        5,
        [0.8, 0.6, 1.0, 2.0, 0.4],
        |x| reradiating_exchange(x[0], x[1], x[2], x[3], x[4])
    );
    check(
        "shielded_plates_exchange",
        |x| shielded_plates_exchange(x[0], x[1], x[2], 2).unwrap(),
        |x, u| shielded_plates_exchange_propagate(x, u, None, 2).unwrap(),
        [0.8, 0.6, 0.3],
    );
}

#[test]
fn near_limit_names_the_input() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    // A length within 2 standard deviations of 0.
    let f = element_to_coaxial_disk_u(m(1.0, 0.0), m(1.0, 0.6)).unwrap();
    assert_eq!(f.warning.unwrap().input, "h");
    assert_eq!(f.warning.unwrap().kind, WarningKind::NearLimit);
    // `d` within 2 standard deviations of `r`.
    let f = element_to_sphere_u(m(1.0, 0.0), m(1.5, 0.3)).unwrap();
    assert_eq!(f.warning.unwrap().input, "d");
    // An emissivity within 2 standard deviations of 1.
    let f = shielded_plates_exchange_u(m(0.9, 0.0), m(0.8, 0.0), m(0.97, 0.02), 1).unwrap();
    assert_eq!(f.warning.unwrap().input, "e_shield");
    // The area ratio that would give F21 > 1.
    let f = reciprocity_u(m(0.5, 0.0), m(1.0, 0.0), m(0.6, 0.06)).unwrap();
    assert_eq!(f.warning.unwrap().input, "a2");
    // Far from every limit: no warning.
    let f = parallel_rectangles_u(m(1.0, 0.01), m(2.0, 0.01), m(1.5, 0.01)).unwrap();
    assert!(f.warning.is_none());
}

#[test]
fn uncertain_value_has_plain_bits_and_bad_input_is_refused() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let f = element_to_parallel_disk_offset_u(m(1.0, 0.01), m(1.5, 0.01), m(0.5, 0.01)).unwrap();
    assert_eq!(
        f.value.to_bits(),
        element_to_parallel_disk_offset(1.0_f64, 1.5, 0.5)
            .unwrap()
            .to_bits()
    );
    assert!(Measured::new(1.0_f64, f64::NAN).is_err());
    assert!(element_to_sphere_u(m(2.0, 0.0), m(1.0, 0.0)).is_err());
    let g = frustum_lateral_to_lateral_u(
        Measured::new(1.0_f32, 0.01).unwrap(),
        Measured::new(2.0_f32, 0.01).unwrap(),
        Measured::new(1.5_f32, 0.01).unwrap(),
    )
    .unwrap();
    assert_eq!(
        g.value.to_bits(),
        frustum_lateral_to_lateral(1.0_f32, 2.0, 1.5)
            .unwrap()
            .to_bits()
    );
}

/// A fixed-seed generator (splitmix64) and a standard normal draw (Box-Muller).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f64 {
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
        let (a, b) = (self.next(), self.next());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

/// A `_propagate` function.
type PropFn<const N: usize> =
    fn([f64; N], [f64; N], Option<&[[f64; N]; N]>) -> Result<Propagated<f64, N>, UncertainError>;

/// Monte Carlo `std_dev` of `plain` and the `std_dev` of `prop`, with correlation `rho` between the
/// first two inputs.
fn monte_carlo<const N: usize>(
    plain: fn(&[f64; N]) -> f64,
    prop: PropFn<N>,
    x: [f64; N],
    rho: f64,
) -> (f64, f64) {
    let u = x.map(|v| 0.01 * v.abs());
    let mut corr = [[0.0; N]; N];
    for (i, row) in corr.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    corr[0][1] = rho;
    corr[1][0] = rho;
    let std = prop(x, u, Some(&corr)).unwrap().output.std_dev;
    let mut rng = Rng(12345);
    let (mut s, mut s2, n) = (0.0, 0.0, 20_000);
    for _ in 0..n {
        let mut z = [0.0; N];
        for v in &mut z {
            *v = rng.normal();
        }
        z[1] = rho * z[0] + (1.0 - rho * rho).sqrt() * z[1];
        let mut y = x;
        for i in 0..N {
            y[i] += u[i] * z[i];
        }
        let f = plain(&y);
        s += f;
        s2 += f * f;
    }
    let mean = s / f64::from(n);
    ((s2 / f64::from(n) - mean * mean).sqrt(), std)
}

#[test]
fn monte_carlo_independent_and_linked() {
    let rel = |a: f64, b: f64| (a - b).abs() <= 0.05 * b;
    let (mc, s) = monte_carlo::<3>(
        |x| element_to_parallel_rectangle(x[0], x[1], x[2]).unwrap(),
        element_to_parallel_rectangle_propagate,
        [1.0, 2.0, 1.5],
        0.0,
    );
    assert!(rel(mc, s), "parallel rectangle {mc} {s}");
    let (mc, s) = monte_carlo::<3>(
        |x| perpendicular_rectangles(x[0], x[1], x[2]).unwrap(),
        perpendicular_rectangles_propagate,
        [1.0, 2.0, 1.5],
        0.0,
    );
    assert!(rel(mc, s), "perpendicular rectangles {mc} {s}");
    let (mc, s) = monte_carlo::<3>(
        |x| frustum_lateral_to_lateral(x[0], x[1], x[2]).unwrap(),
        frustum_lateral_to_lateral_propagate,
        [1.0, 2.0, 1.5],
        0.0,
    );
    assert!(rel(mc, s), "frustum {mc} {s}");
    let (mc, s) = monte_carlo::<5>(
        |x| reradiating_exchange(x[0], x[1], x[2], x[3], x[4]).unwrap(),
        reradiating_exchange_propagate,
        [0.8, 0.6, 1.0, 2.0, 0.4],
        0.0,
    );
    assert!(rel(mc, s), "reradiating {mc} {s}");
    // Linked inputs: the first two inputs have the correlation 0.8.
    let (mc, s) = monte_carlo::<3>(
        |x| parallel_rectangles(x[0], x[1], x[2]).unwrap(),
        parallel_rectangles_propagate,
        [1.0, 2.0, 1.5],
        0.8,
    );
    assert!(rel(mc, s), "parallel rectangles linked {mc} {s}");
}

#[test]
fn perpendicular_rectangles_offset_near_limit_and_correlation() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = |x0, x1, y0, y1| Rect { x0, x1, y0, y1 };
    // r1.x0 within 2 standard deviations of the domain bound 0: a warning names it.
    let a = r(m(0.05, 0.05), m(1.0, 0.0), m(0.0, 0.0), m(1.0, 0.0));
    let b = r(m(0.5, 0.0), m(1.0, 0.0), m(0.0, 0.0), m(1.0, 0.0));
    let f = perpendicular_rectangles_offset_u(a, b).unwrap();
    assert_eq!(f.warning.unwrap().kind, WarningKind::NearLimit);
    assert_eq!(f.warning.unwrap().input, "r1_x0");
    // Far from every limit: no warning.
    let a = r(m(0.5, 0.01), m(1.5, 0.01), m(0.0, 0.01), m(1.0, 0.01));
    assert!(
        perpendicular_rectangles_offset_u(a, a)
            .unwrap()
            .warning
            .is_none()
    );
    // Correlation: the same shift of both y bounds of r1 (rho = 1) differs from no correlation.
    let x: [f64; 8] = [0.5, 1.5, 0.0, 1.0, 0.25, 1.0, -0.5, 1.5];
    let u: [f64; 8] = [0.0, 0.0, 0.05, 0.05, 0.0, 0.0, 0.0, 0.0];
    let mut c = [[0.0_f64; 8]; 8];
    for (i, row) in c.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    let free = perpendicular_rectangles_offset_propagate(x, u, None).unwrap();
    c[2][3] = 1.0;
    c[3][2] = 1.0;
    let tied = perpendicular_rectangles_offset_propagate(x, u, Some(&c)).unwrap();
    let (g2, g3) = (free.gradient[2], free.gradient[3]);
    let want = ((g2 + g3) * 0.05).abs();
    assert!((tied.output.std_dev - want).abs() < 1e-12);
    let want = (g2 * g2 + g3 * g3).sqrt() * 0.05;
    assert!((free.output.std_dev - want).abs() < 1e-12);
    // Domain boundary x0 = 0 with z0 = 0 gives a finite one-sided gradient.
    let edge: [f64; 8] = [0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0];
    let p = perpendicular_rectangles_offset_propagate(edge, [0.0; 8], None).unwrap();
    assert!(p.gradient.iter().all(|g| g.is_finite()));
}
