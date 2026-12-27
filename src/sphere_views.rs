//! A sphere to a coaxial disk, to a rectangle, and concentric spheres.
//!
//! Status: implemented (spec `spec/sphere_views.yaml`). A sphere sees a surface with the
//! fraction of the solid angle that the surface subtends at its center, over `4 pi`. The
//! outer-to-self view factor of concentric spheres is `1 - (r_inner / r_outer)^2` by the
//! summation rule; it is not a function of this module.

use crate::error::{
    Error, check_finite, check_non_negative, check_positive, finite_value, require,
};
use crate::float::Float;

/// The view factor from a sphere to a coaxial disk of radius `r`.
/// Use it for a lamp or a heat source and a round target.
///
/// The axis of the disk goes through the center of the sphere. `h` is the distance from
/// the center to the plane of the disk. The radius of the sphere does not count, and the
/// sphere does not cut the plane of the disk.
///
/// With `R = r / h` and `s = sqrt(1 + R^2)`, the catalogue form
/// `(1 - 1 / sqrt(1 + R^2)) / 2` cancels for a small disk. The function evaluates the same
/// value without that cancellation:
///
/// ```text
/// x = r / h
/// s = sqrt(1 + x * x)
/// f = x * x / (s * (1 + s)) * 1/2
/// ```
///
/// For a small disk the result is close to `R^2 / 4`. The two lengths are in one unit;
/// only their ratio counts.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// Derivation: Start: a uniform diffuse sphere emits equally in each direction (its projected
/// area is the same from every direction) and each ray line outside the sphere counts one time.
/// So F(sphere to surface) = (solid angle of the surface seen from the centre) / (4 pi), if no
/// part of the surface is behind another part. Disk of radius `r` at the height `h`: the solid
/// angle is 2 pi (1 - cos), cos = h / sqrt(h^2 + r^2), so F = 2 pi (1 - cos) / (4 pi) = (1 - h /
/// sqrt(h^2 + r^2)) / 2.
///
/// # Usage
///
/// Use for a sphere facing a disk whose axis passes through the sphere center.
/// Use [`crate::element_to_coaxial_disk`] for a differential plane source.
/// Disk radius `r` and center-to-plane distance `h` must be finite, positive lengths
/// in one unit. The sphere must not cut the disk plane; its radius is not an input.
/// Measure `h` from the center, not the sphere surface; use a radius, not a diameter.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `r` or `h` is not finite and greater than 0 (checked in
/// this order, names `"r"` and `"h"`). [`Error::NoValue`] when input ratios or intermediate arithmetic
/// produce a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::sphere_to_coaxial_disk;
/// // A disk of radius 1 at distance 1: F = 0.14644...
/// let f = sphere_to_coaxial_disk(1.0_f64, 1.0).unwrap();
/// assert!((f - 0.146_446_609_406_726_24).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Use [`element_to_coaxial_disk`](crate::element_to_coaxial_disk) when the source is a small
/// flat patch. Use [`sphere_to_rectangle_corner`] when the target is a rectangle. Background:
/// [solid angle](https://en.wikipedia.org/wiki/Solid_angle).
///
/// # See also
///
/// [`crate::element_to_coaxial_disk`] uses a plane element on the disk axis.
/// [`sphere_to_rectangle_corner`] uses a rectangular target instead.
///
/// # References
/// - Method: `docs/methods/sphere_views.md#sphere_to_coaxial_disk`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
pub fn sphere_to_coaxial_disk<T: Float>(r: T, h: T) -> Result<T, Error> {
    check_positive("r", r)?;
    check_positive("h", h)?;
    let x = r / h;
    let s = (T::ONE + x * x).sqrt();
    finite_value(x * x / (s * (T::ONE + s)) * T::from_f64(0.5))
}

/// The view factor from a sphere to a rectangle `a` by `b`.
///
/// The center of the sphere is on the normal through one corner of the rectangle, at the
/// distance `h` from the plane. Four such rectangles around the foot of the normal make
/// the rectangle that has the foot at its center.
///
/// With `X = a / h` and `Y = b / h` the form is
/// `atan(X Y / sqrt(1 + X^2 + Y^2)) / (4 pi)`, evaluated in this order:
///
/// ```text
/// x = a / h
/// y = b / h
/// f = atan((x * y) / sqrt((1 + x * x) + y * y)) / (4 * pi)
/// ```
///
/// The three lengths are in one unit; only their ratios count.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `a`, `b`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// Derivation: Start: a uniform diffuse sphere emits equally in each direction (its projected
/// area is the same from every direction) and each ray line outside the sphere counts one time.
/// So F(sphere to surface) = (solid angle of the surface seen from the centre) / (4 pi), if no
/// part of the surface is behind another part. Rectangle `a` by `b` with a corner on the axis at
/// the height `h`: the solid angle is the integral of h / (x^2 + y^2 + h^2)^(3/2) dx dy over [0,
/// a] x [0, b], and atan(a b / (h sqrt(a^2 + b^2 + h^2))) has this integral as its mixed
/// derivative with respect to a and b (differentiate with respect to a and b). So F = atan(a b /
/// (h sqrt(a^2 + b^2 + h^2))) / (4 pi).
///
/// # Usage
///
/// Use for a sphere whose center projects onto a corner of a rectangular target.
/// Use [`sphere_to_coaxial_disk`] for a circular target on the center axis.
/// Rectangle sides `a`, `b` and center-to-plane distance `h` must be finite,
/// positive lengths in one unit. Keep the sphere clear of the target plane.
/// The normal meets a corner, not the rectangle center; `h` is not a surface gap.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `a`, `b` or `h` is not finite and greater than 0 (checked
/// in this order, names `"a"`, `"b"` and `"h"`). [`Error::NoValue`] when input ratios or intermediate arithmetic
/// produce a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::sphere_to_rectangle_corner;
/// // A unit square with the center on the normal through one corner, at distance 1:
/// // F = 1/24.
/// let f = sphere_to_rectangle_corner(1.0_f64, 1.0, 1.0).unwrap();
/// assert!((f - 1.0 / 24.0).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Use [`sphere_to_coaxial_disk`] for a round target. Use
/// [`element_to_parallel_rectangle`](crate::element_to_parallel_rectangle) for a small patch
/// instead of a sphere. Background: [solid angle](https://en.wikipedia.org/wiki/Solid_angle).
///
/// # See also
///
/// [`sphere_to_coaxial_disk`] uses a coaxial disk target.
/// [`crate::element_to_parallel_rectangle`] uses a differential plane source above a corner.
///
/// # References
/// - Method: `docs/methods/sphere_views.md#sphere_to_rectangle_corner`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
pub fn sphere_to_rectangle_corner<T: Float>(a: T, b: T, h: T) -> Result<T, Error> {
    check_positive("a", a)?;
    check_positive("b", b)?;
    check_positive("h", h)?;
    let x = a / h;
    let y = b / h;
    let s = ((T::ONE + x * x) + y * y).sqrt();
    finite_value(((x * y) / s).atan() / (T::from_f64(4.0) * T::PI))
}

/// The view factor from an outer sphere of radius `r_outer` to a concentric inner sphere
/// of radius `r_inner`.
/// Use it for a hot ball in a spherical shell.
///
/// The inner sphere sees the outer sphere with view factor 1, so reciprocity gives
/// `(r_inner / r_outer)^2`. The function evaluates that square in this order:
///
/// ```text
/// t = r_inner / r_outer
/// f = t * t
/// ```
///
/// The two radii are in one unit; only their ratio counts.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `r_inner`, `r_outer` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// Derivation: Start: for diffuse surfaces dF(1->2) = cos(b1) cos(b2) dA2 / (pi r^2); the kernel
/// is symmetric, so A1 F12 = A2 F21, and over a closed enclosure the factors sum to 1. The inner
/// sphere `r_inner` is convex, so F12 = 1. Reciprocity with the areas 4 pi r^2 gives F21 =
/// (r_inner / r_outer)^2, the result; the outer sphere sees itself with 1 - F21.
///
/// # Usage
///
/// Use for radiation from the inner face of an outer sphere to a concentric inner sphere.
/// Use [`crate::reciprocity`] for a reverse factor with other known surface areas.
/// Radii `r_inner`, `r_outer` must be finite and positive in one length unit,
/// with `r_outer > r_inner`. Argument order is inner then outer, but emission is
/// outer to inner; the reverse factor is `1`. Equal radii are outside the domain.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `r_inner` or `r_outer` is not finite and greater than 0
/// (checked in this order, names `"r_inner"` and `"r_outer"`), or when `r_outer` is not
/// greater than `r_inner` (name `"r_outer"`).
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::concentric_spheres;
/// // Radii 1 and 2: F = (1/2)^2 = 0.25.
/// let f = concentric_spheres(1.0_f64, 2.0).unwrap();
/// assert!((f - 0.25).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Use [`reciprocity`](crate::reciprocity) for other area pairs and
/// [`summation_remainder`](crate::summation_remainder) for the share that is left. Use
/// [`concentric_cylinders`](crate::concentric_cylinders) for long pipes. Background:
/// [sphere](https://en.wikipedia.org/wiki/Sphere).
///
/// # See also
///
/// [`crate::reciprocity`] converts a known factor using surface areas.
/// [`crate::summation_remainder`] gives the outer sphere's remaining self-view.
/// [`crate::concentric_cylinders`] handles infinitely long concentric cylinders.
///
/// # References
/// - Method: `docs/methods/sphere_views.md#concentric_spheres`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
pub fn concentric_spheres<T: Float>(r_inner: T, r_outer: T) -> Result<T, Error> {
    check_positive("r_inner", r_inner)?;
    check_positive("r_outer", r_outer)?;
    require(r_outer > r_inner, "r_outer", "must be greater than r_inner")?;
    let t = r_inner / r_outer;
    finite_value(t * t)
}

/// Sphere at the origin to a rectangle in the plane `z = h`.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: finite `x0 < x1`, `y0 < y1`, `h > 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// Derivation: Start: a uniform diffuse sphere emits equally in each direction (its projected
/// area is the same from every direction) and each ray line outside the sphere counts one time.
/// So F(sphere to surface) = (solid angle of the surface seen from the centre) / (4 pi), if no
/// part of the surface is behind another part. The solid angle is additive over area: the
/// rectangle [x0, x1] x [y0, y1] at the height `h` is the signed sum of four corner rectangles,
/// each the closed form of `sphere_to_rectangle_corner` with the sign of its coordinates.
///
/// # Usage
/// Finite bounds: `x0 < x1`, `y0 < y1`, `h > 0`; sphere clear of plane. Use `C11-C01-C10+C00`,
/// `C(x,y)=atan((x/h)*(y/h)/sqrt(1+(x/h)^2+(y/h)^2))/(4*pi)`.
/// # Errors
/// [`Error::InvalidInput`]: first invalid argument, `x1`/`y1` for order; [`Error::NoValue`]: nonfinite.
/// # Examples
/// ```
/// use ricemath_viewfactor::sphere_views::sphere_to_parallel_rectangle_offset;
/// assert!(sphere_to_parallel_rectangle_offset(-1., 1., -1., 1., 1.).unwrap() > 0.);
/// ```
/// # See also
/// [`sphere_to_rectangle_corner`], [`sphere_to_triangle`].
///
/// # References
/// - Method: `docs/methods/sphere_views.md#sphere_to_parallel_rectangle_offset`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
pub fn sphere_to_parallel_rectangle_offset<T: Float>(
    x0: T,
    x1: T,
    y0: T,
    y1: T,
    h: T,
) -> Result<T, Error> {
    check_finite("x0", x0)?;
    check_finite("x1", x1)?;
    require(x0 < x1, "x1", "must be greater than x0")?;
    check_finite("y0", y0)?;
    check_finite("y1", y1)?;
    require(y0 < y1, "y1", "must be greater than y0")?;
    check_positive("h", h)?;
    let corner = |x: T, y: T| {
        let (x, y) = (x / h, y / h);
        finite_value(
            ((x * y) / ((T::ONE + x * x) + y * y).sqrt()).atan() / (T::from_f64(4.0) * T::PI),
        )
    };
    finite_value(corner(x1, y1)? - corner(x0, y1)? - corner(x1, y0)? + corner(x0, y0)?)
}
/// Sphere to a coaxial annulus, without subtracting nearly equal disk factors.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: finite `0 <= r_inner < r_outer`, `h > 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// Derivation: Start: a uniform diffuse sphere emits equally in each direction (its projected
/// area is the same from every direction) and each ray line outside the sphere counts one time.
/// So F(sphere to surface) = (solid angle of the surface seen from the centre) / (4 pi), if no
/// part of the surface is behind another part. Annulus: the solid angle is the difference of the
/// two disk angles, so F = (h / sqrt(h^2 + r_inner^2) - h / sqrt(h^2 + r_outer^2)) / 2, which the
/// code combines into one fraction, with si = sqrt(h^2 + r_inner^2) and so = sqrt(h^2 +
/// r_outer^2): (1/si - 1/so) h / 2 = h (so - si) / (2 si so) and so - si = (r_outer^2 -
/// r_inner^2) / (so + si), without cancellation.
///
/// # Usage
/// Finite radii: `0 <= r_inner < r_outer`; `h > 0` from sphere center to the clear plane.
/// Divide lengths by `max(h,r_outer)`, set `si=hypot(h,ri)`, `so=hypot(h,ro)`,
/// then evaluate `h*(ro-ri)*(ro+ri)/(2*si*so*(si+so))`.
/// # Errors
/// [`Error::InvalidInput`]: first invalid input, `r_outer` for order; [`Error::NoValue`]: nonfinite.
/// # Examples
/// ```
/// use ricemath_viewfactor::sphere_views::sphere_to_coaxial_annulus;
/// assert!(sphere_to_coaxial_annulus(1., 2., 1.).unwrap() > 0.);
/// ```
/// # See also
/// [`sphere_to_coaxial_disk`].
///
/// # References
/// - Method: `docs/methods/sphere_views.md#sphere_to_coaxial_annulus`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
pub fn sphere_to_coaxial_annulus<T: Float>(r_inner: T, r_outer: T, h: T) -> Result<T, Error> {
    check_non_negative("r_inner", r_inner)?;
    check_positive("r_outer", r_outer)?;
    require(r_outer > r_inner, "r_outer", "must be greater than r_inner")?;
    check_positive("h", h)?;
    let scale = if h > r_outer { h } else { r_outer };
    let (ri, ro, h) = (r_inner / scale, r_outer / scale, h / scale);
    let (si, so) = (h.hypot(ri), h.hypot(ro));
    finite_value(h * ((r_outer - r_inner) / scale) * (ro + ri) / (T::TWO * si * so * (si + so)))
}
fn dot<T: Float>(a: [T; 3], b: [T; 3]) -> T {
    (a[0] * b[0] + a[1] * b[1]) + a[2] * b[2]
}
/// Sphere at the origin to a triangle, using its unsigned solid angle and nested hypot norms.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: finite vertex coordinates of a nondegenerate triangle whose plane is clear of the center; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// # Usage
/// Finite coordinates, one unit, sphere clear of plane. Scale each vertex by its max abs, then use
/// `atan2(abs(p0 dot (p1 cross p2)), n0*n1*n2 + dot01*n2 + dot02*n1 + dot12*n0)/(2*pi)`.
/// # Errors
/// [`Error::InvalidInput`] names the first nonfinite vertex, or `p0` for a
/// zero triple product (a degenerate triangle or a plane through the center).
/// Nonfinite arithmetic gives [`Error::NoValue`].
/// # Examples
/// ```
/// use ricemath_viewfactor::sphere_views::sphere_to_triangle;
/// assert!(sphere_to_triangle([1.,0.,0.], [0.,1.,0.], [0.,0.,1.]).unwrap() > 0.);
/// ```
/// # See also
/// [`sphere_to_parallel_rectangle_offset`].
///
/// # References
/// - Method: `docs/methods/sphere_views.md#sphere_to_triangle`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
pub fn sphere_to_triangle<T: Float>(p0: [T; 3], p1: [T; 3], p2: [T; 3]) -> Result<T, Error> {
    for (name, p) in [("p0", p0), ("p1", p1), ("p2", p2)] {
        for v in p {
            check_finite(name, v)?;
        }
    }
    let normalize = |p: [T; 3]| {
        let scale = p
            .into_iter()
            .fold(T::ZERO, |a, v| if v.abs() > a { v.abs() } else { a });
        p.map(|v| if scale == T::ZERO { T::ZERO } else { v / scale })
    };
    let (a, b, c) = (normalize(p0), normalize(p1), normalize(p2));
    let cross = [
        b[1] * c[2] - b[2] * c[1],
        b[2] * c[0] - b[0] * c[2],
        b[0] * c[1] - b[1] * c[0],
    ];
    let triple = dot(a, cross).abs();
    require(triple > T::ZERO, "p0", "plane passes through center")?;
    let norm = |p: [T; 3]| p[0].hypot(p[1]).hypot(p[2]);
    let (na, nb, nc) = (norm(a), norm(b), norm(c));
    finite_value(
        triple.atan2(((na * nb * nc + dot(a, b) * nc) + dot(a, c) * nb) + dot(b, c) * na)
            / (T::TWO * T::PI),
    )
}

// Forms with an uncertainty (`_u`, `_propagate`): exact derivatives, see `crate::uncertain`.
// There is no seam and no jump; a warning `near_limit` marks the edge of a range.

use crate::uncertain::{D, uncertain_fn};

fn grad_sphere_to_coaxial_disk(x: &[f64; 2]) -> [f64; 2] {
    let r = D::<2>::var(x[0], 0);
    let h = D::<2>::var(x[1], 1);
    let f = {
        let q = r / h;
        let s = (D::c(1.0) + q * q).sqrt();
        q * q / (s * (D::c(1.0) + s)) * D::c(0.5)
    };
    f.g
}

fn limits_sphere_to_coaxial_disk(x: &[f64; 2]) -> [(f64, f64); 2] {
    let _ = x;
    [(0.0, f64::INFINITY), (0.0, f64::INFINITY)]
}

uncertain_fn! {
    /// [`sphere_to_coaxial_disk`] with 2 uncertain inputs (`r, h`), one [`Measured`](crate::uncertain::Measured) for each, in the order of the plain call.
    ///
    /// The value has the bits of the plain result. A warning `near_limit` names the input
    /// when it plus or minus 2 standard deviations leaves its range. There is no seam and no jump.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::sphere_views::{sphere_to_coaxial_disk, sphere_to_coaxial_disk_u};
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v: f64| Measured::new(v, 0.001 * v.abs()).unwrap();
    /// let f = sphere_to_coaxial_disk_u(m(1.0), m(1.5)).unwrap();
    /// assert!(f.std_dev > 0.0 && f.std_dev.is_finite());
    /// let g = sphere_to_coaxial_disk::<f64>(1.0, 1.5).unwrap();
    /// assert_eq!(f.value.to_bits(), g.to_bits());
    /// ```
    sphere_to_coaxial_disk_u, sphere_to_coaxial_disk_propagate, 2,
    sphere_to_coaxial_disk, grad_sphere_to_coaxial_disk, limits_sphere_to_coaxial_disk, [r, h]
}

fn grad_sphere_to_rectangle_corner(x: &[f64; 3]) -> [f64; 3] {
    let a = D::<3>::var(x[0], 0);
    let b = D::<3>::var(x[1], 1);
    let h = D::<3>::var(x[2], 2);
    let f = {
        let (x, y) = (a / h, b / h);
        let s = ((D::c(1.0) + x * x) + y * y).sqrt();
        (x * y / s).atan() / D::c(4.0 * core::f64::consts::PI)
    };
    f.g
}

fn limits_sphere_to_rectangle_corner(x: &[f64; 3]) -> [(f64, f64); 3] {
    let _ = x;
    [(0.0, f64::INFINITY); 3]
}

uncertain_fn! {
    /// [`sphere_to_rectangle_corner`] with 3 uncertain inputs (`a, b, h`), one [`Measured`](crate::uncertain::Measured) for each, in the order of the plain call.
    ///
    /// The value has the bits of the plain result. A warning `near_limit` names the input
    /// when it plus or minus 2 standard deviations leaves its range. There is no seam and no jump.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::sphere_views::{sphere_to_rectangle_corner, sphere_to_rectangle_corner_u};
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v: f64| Measured::new(v, 0.001 * v.abs()).unwrap();
    /// let f = sphere_to_rectangle_corner_u(m(1.0), m(2.0), m(1.5)).unwrap();
    /// assert!(f.std_dev > 0.0 && f.std_dev.is_finite());
    /// let g = sphere_to_rectangle_corner::<f64>(1.0, 2.0, 1.5).unwrap();
    /// assert_eq!(f.value.to_bits(), g.to_bits());
    /// ```
    sphere_to_rectangle_corner_u, sphere_to_rectangle_corner_propagate, 3,
    sphere_to_rectangle_corner, grad_sphere_to_rectangle_corner, limits_sphere_to_rectangle_corner, [a, b, h]
}

fn grad_concentric_spheres(x: &[f64; 2]) -> [f64; 2] {
    let r_inner = D::<2>::var(x[0], 0);
    let r_outer = D::<2>::var(x[1], 1);
    let f = {
        let t = r_inner / r_outer;
        t * t
    };
    f.g
}

fn limits_concentric_spheres(x: &[f64; 2]) -> [(f64, f64); 2] {
    let _ = x;
    [(0.0, x[1]), (x[0], f64::INFINITY)]
}

uncertain_fn! {
    /// [`concentric_spheres`] with 2 uncertain inputs (`r_inner, r_outer`), one [`Measured`](crate::uncertain::Measured) for each, in the order of the plain call.
    ///
    /// The value has the bits of the plain result. A warning `near_limit` names the input
    /// when it plus or minus 2 standard deviations leaves its range. There is no seam and no jump.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::sphere_views::{concentric_spheres, concentric_spheres_u};
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v: f64| Measured::new(v, 0.001 * v.abs()).unwrap();
    /// let f = concentric_spheres_u(m(1.0), m(2.0)).unwrap();
    /// assert!(f.std_dev > 0.0 && f.std_dev.is_finite());
    /// let g = concentric_spheres::<f64>(1.0, 2.0).unwrap();
    /// assert_eq!(f.value.to_bits(), g.to_bits());
    /// ```
    concentric_spheres_u, concentric_spheres_propagate, 2,
    concentric_spheres, grad_concentric_spheres, limits_concentric_spheres, [r_inner, r_outer]
}

fn grad_sphere_to_parallel_rectangle_offset(x: &[f64; 5]) -> [f64; 5] {
    let x0 = D::<5>::var(x[0], 0);
    let x1 = D::<5>::var(x[1], 1);
    let y0 = D::<5>::var(x[2], 2);
    let y1 = D::<5>::var(x[3], 3);
    let h = D::<5>::var(x[4], 4);
    let f = {
        let corner = |x: D<5>, y: D<5>| {
            let (x, y) = (x / h, y / h);
            (x * y / ((D::c(1.0) + x * x) + y * y).sqrt()).atan()
                / D::c(4.0 * core::f64::consts::PI)
        };
        corner(x1, y1) - corner(x0, y1) - corner(x1, y0) + corner(x0, y0)
    };
    f.g
}

fn limits_sphere_to_parallel_rectangle_offset(x: &[f64; 5]) -> [(f64, f64); 5] {
    let _ = x;
    [
        (-f64::INFINITY, x[1]),
        (x[0], f64::INFINITY),
        (-f64::INFINITY, x[3]),
        (x[2], f64::INFINITY),
        (0.0, f64::INFINITY),
    ]
}

uncertain_fn! {
    /// [`sphere_to_parallel_rectangle_offset`] with 5 uncertain inputs (`x0, x1, y0, y1, h`), one [`Measured`](crate::uncertain::Measured) for each, in the order of the plain call.
    ///
    /// The value has the bits of the plain result. A warning `near_limit` names the input
    /// when it plus or minus 2 standard deviations leaves its range. There is no seam and no jump.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::sphere_views::{sphere_to_parallel_rectangle_offset, sphere_to_parallel_rectangle_offset_u};
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v: f64| Measured::new(v, 0.001 * v.abs()).unwrap();
    /// let f = sphere_to_parallel_rectangle_offset_u(m(-1.0), m(2.0), m(-0.5), m(1.5), m(1.2)).unwrap();
    /// assert!(f.std_dev > 0.0 && f.std_dev.is_finite());
    /// let g = sphere_to_parallel_rectangle_offset::<f64>(-1.0, 2.0, -0.5, 1.5, 1.2).unwrap();
    /// assert_eq!(f.value.to_bits(), g.to_bits());
    /// ```
    sphere_to_parallel_rectangle_offset_u, sphere_to_parallel_rectangle_offset_propagate, 5,
    sphere_to_parallel_rectangle_offset, grad_sphere_to_parallel_rectangle_offset, limits_sphere_to_parallel_rectangle_offset, [x0, x1, y0, y1, h]
}

fn grad_sphere_to_coaxial_annulus(x: &[f64; 3]) -> [f64; 3] {
    let r_inner = D::<3>::var(x[0], 0);
    let r_outer = D::<3>::var(x[1], 1);
    let h = D::<3>::var(x[2], 2);
    let f = {
        let (si, so) = (h.hypot(r_inner), h.hypot(r_outer));
        h * (r_outer - r_inner) * (r_outer + r_inner) / (D::c(2.0) * si * so * (si + so))
    };
    f.g
}

fn limits_sphere_to_coaxial_annulus(x: &[f64; 3]) -> [(f64, f64); 3] {
    let _ = x;
    [(0.0, x[1]), (x[0], f64::INFINITY), (0.0, f64::INFINITY)]
}

uncertain_fn! {
    /// [`sphere_to_coaxial_annulus`] with 3 uncertain inputs (`r_inner, r_outer, h`), one [`Measured`](crate::uncertain::Measured) for each, in the order of the plain call.
    ///
    /// The value has the bits of the plain result. A warning `near_limit` names the input
    /// when it plus or minus 2 standard deviations leaves its range. The tie `h = r_outer` of the plain scale is not a seam: the scale cancels.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::sphere_views::{sphere_to_coaxial_annulus, sphere_to_coaxial_annulus_u};
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v: f64| Measured::new(v, 0.001 * v.abs()).unwrap();
    /// let f = sphere_to_coaxial_annulus_u(m(0.5), m(1.0), m(1.5)).unwrap();
    /// assert!(f.std_dev > 0.0 && f.std_dev.is_finite());
    /// let g = sphere_to_coaxial_annulus::<f64>(0.5, 1.0, 1.5).unwrap();
    /// assert_eq!(f.value.to_bits(), g.to_bits());
    /// ```
    sphere_to_coaxial_annulus_u, sphere_to_coaxial_annulus_propagate, 3,
    sphere_to_coaxial_annulus, grad_sphere_to_coaxial_annulus, limits_sphere_to_coaxial_annulus, [r_inner, r_outer, h]
}
