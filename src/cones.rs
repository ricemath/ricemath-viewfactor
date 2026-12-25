//! Interior views of a right circular cone and of a conical frustum.
//!
//! Status: implemented (no spec file: `tools/check_specs.py` is outside this row's waiver). The surfaces are the lateral surface and the
//! flat end disks of a closed body of revolution; every view is from the inside. Cone
//! factors are closed forms in the half angle. Frustum factors come from the coaxial disk
//! factor ([`crate::disk_pairs::coaxial_disks`]), reciprocity and the summation rule.
//! Spectral and directional properties are not part of this module (see
//! `docs/expansion/x22-cones-and-bodies-of-revoluti.md`).

use crate::disk_pairs::coaxial_disks;
use crate::error::{Error, check_positive, finite_value, require};
use crate::float::Float;

fn check_half_angle<T: Float>(alpha: T) -> Result<(), Error> {
    check_positive("half_angle", alpha)?;
    require(
        alpha < T::PI / T::TWO,
        "half_angle",
        "must be less than pi/2 radians",
    )
}

/// View factor from the lateral surface of a closed right circular cone to its base disk.
///
/// `F = sin(alpha)`, `alpha` the half angle at the apex, in radians. The base area is `pi r^2`
/// and the lateral area is `pi r s` with slant `s = r / sin(alpha)`; the base sees the
/// lateral surface with factor 1, and reciprocity gives the ratio of areas, `sin(alpha)`.
///
/// Domain: `0 < half_angle < pi/2`. Result: dimensionless. Citation: textbook closed form
/// (reciprocity and summation), locator `missing`; read `none`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `half_angle` not finite, not above 0, or not below `pi/2`.
///
/// # Usage
///
/// Use for the inside of a closed cone or frustum with flat ends.
///
/// # See also
///
/// [`crate::disk_pairs::coaxial_disks`] gives the end-to-end disk factor.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::cones::cone_lateral_to_base;
/// let f = cone_lateral_to_base(core::f64::consts::FRAC_PI_6).unwrap();
/// assert!((f - 0.5).abs() < 1e-15);
/// ```
///
/// # References
///
/// - Method: `docs/methods/cones.md#cone_lateral_to_base`.
/// - No published source is named: the method is a definition or is derived in the method page.
pub fn cone_lateral_to_base<T: Float>(half_angle: T) -> Result<T, Error> {
    check_half_angle(half_angle)?;
    finite_value(half_angle.sin())
}

/// View factor from the lateral surface of a closed right circular cone to itself.
///
/// `F = 1 - sin(alpha)` by the summation rule. Domain, units and errors as for
/// [`cone_lateral_to_base`].
///
/// # Usage
///
/// Use for the inside of a closed cone or frustum with flat ends.
///
/// # See also
///
/// [`crate::disk_pairs::coaxial_disks`] gives the end-to-end disk factor.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside the domain; [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::cones::cone_lateral_to_lateral;
/// let f = cone_lateral_to_lateral(core::f64::consts::FRAC_PI_6).unwrap();
/// assert!((f - 0.5).abs() < 1e-15);
/// ```
///
/// # References
///
/// - Method: `docs/methods/cones.md#cone_lateral_to_lateral`.
/// - No published source is named: the method is a definition or is derived in the method page.
pub fn cone_lateral_to_lateral<T: Float>(half_angle: T) -> Result<T, Error> {
    check_half_angle(half_angle)?;
    finite_value(T::ONE - half_angle.sin())
}

/// `(F(end to lateral), (r_end + r_other) * slant)` for the frustum seen from the end disk
/// of radius `r_end`.
fn frustum_parts<T: Float>(r_end: T, r_other: T, h: T) -> Result<(T, T), Error> {
    check_positive("r_end", r_end)?;
    check_positive("r_other", r_other)?;
    check_positive("h", h)?;
    let to_other = coaxial_disks(r_end, r_other, h)?;
    let slant = h.hypot(r_end - r_other);
    Ok((T::ONE - to_other, (r_end + r_other) * slant))
}

/// View factor from an end disk of a conical frustum to its lateral surface.
///
/// The frustum has end radii `r_end` (the source disk) and `r_other`, axial height `h`.
/// `F = 1 - F(disk to disk)` with the coaxial disk factor [`coaxial_disks`].
///
/// Domain: the three lengths finite and > 0, in one unit. Result: dimensionless.
/// Citation: textbook enclosure algebra, locator `missing`; read `none`.
///
/// # Errors
///
/// [`Error::InvalidInput`] naming `r_end`, `r_other` or `h` (checked in this order);
/// [`Error::NoValue`] for a nonfinite result.
///
/// # Usage
///
/// Use for the inside of a closed cone or frustum with flat ends.
///
/// # See also
///
/// [`crate::disk_pairs::coaxial_disks`] gives the end-to-end disk factor.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::cones::frustum_end_to_lateral;
/// // Equal radii: a cylinder of radius 1 and length 1; the end sees the wall with (sqrt 5 - 1) / 2.
/// let f = frustum_end_to_lateral(1.0_f64, 1.0, 1.0).unwrap();
/// assert!((f - (5.0_f64.sqrt() - 1.0) / 2.0).abs() < 1e-14);
/// ```
///
/// # References
///
/// - Method: `docs/methods/cones.md#frustum_end_to_lateral`.
/// - No published source is named: the method is a definition or is derived in the method page.
/// - Note: The derivation starts from reciprocity, the summation rule and `coaxial_disks`;
///   `coaxial_disks` is itself in the gap list.
pub fn frustum_end_to_lateral<T: Float>(r_end: T, r_other: T, h: T) -> Result<T, Error> {
    let (f, _) = frustum_parts(r_end, r_other, h)?;
    finite_value(f)
}

/// View factor from the lateral surface of a conical frustum to one of its end disks.
///
/// By reciprocity `F = r_end^2 F(end to lateral) / ((r_end + r_other) s)`, with slant
/// `s = sqrt(h^2 + (r_end - r_other)^2)`. Domain, units and errors as for
/// [`frustum_end_to_lateral`].
///
/// # Usage
///
/// Use for the inside of a closed cone or frustum with flat ends.
///
/// # See also
///
/// [`crate::disk_pairs::coaxial_disks`] gives the end-to-end disk factor.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside the domain; [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::cones::frustum_lateral_to_end;
/// // Cylinder of radius 1 and length 1: each end takes (sqrt 5 - 1) / 4 of the wall view.
/// let f = frustum_lateral_to_end(1.0_f64, 1.0, 1.0).unwrap();
/// assert!((f - (5.0_f64.sqrt() - 1.0) / 4.0).abs() < 1e-14);
/// ```
///
/// # References
///
/// - Method: `docs/methods/cones.md#frustum_lateral_to_end`.
/// - No published source is named: the method is a definition or is derived in the method page.
/// - Note: The derivation starts from reciprocity, the summation rule and `coaxial_disks`;
///   `coaxial_disks` is itself in the gap list.
pub fn frustum_lateral_to_end<T: Float>(r_end: T, r_other: T, h: T) -> Result<T, Error> {
    let (e, lateral) = frustum_parts(r_end, r_other, h)?;
    finite_value(r_end * r_end * e / lateral)
}

/// View factor from the lateral surface of a conical frustum to itself.
///
/// `F = 1 - F(lateral to end 1) - F(lateral to end 2)` (summation rule). Domain, units and
/// errors as for [`frustum_end_to_lateral`] (`r1`, `r2` in place of `r_end`, `r_other`).
///
/// # Usage
///
/// Use for the inside of a closed cone or frustum with flat ends.
///
/// # See also
///
/// [`crate::disk_pairs::coaxial_disks`] gives the end-to-end disk factor.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside the domain; [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::cones::frustum_lateral_to_lateral;
/// let f = frustum_lateral_to_lateral(1.0_f64, 1.0, 1.0).unwrap();
/// assert!((f - (1.0 - (5.0_f64.sqrt() - 1.0) / 2.0)).abs() < 1e-14);
/// ```
///
/// # References
///
/// - Method: `docs/methods/cones.md#frustum_lateral_to_lateral`.
/// - No published source is named: the method is a definition or is derived in the method page.
/// - Note: The derivation starts from reciprocity, the summation rule and `coaxial_disks`;
///   `coaxial_disks` is itself in the gap list.
pub fn frustum_lateral_to_lateral<T: Float>(r1: T, r2: T, h: T) -> Result<T, Error> {
    let (e1, lateral) = frustum_parts(r1, r2, h)?;
    let (e2, _) = frustum_parts(r2, r1, h)?;
    finite_value(T::ONE - (r1 * r1 * e1 + r2 * r2 * e2) / lateral)
}

// Forms with an uncertainty (`_u`, `_propagate`): exact derivatives, see `crate::uncertain`.

use crate::disk_pairs::disk_d;
use crate::uncertain::{D, uncertain_fn};

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "the uncertain_fn macro passes every input array by reference"
)]
fn half_angle_limits(_x: &[f64; 1]) -> [(f64, f64); 1] {
    [(0.0, core::f64::consts::FRAC_PI_2)]
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "the uncertain_fn macro passes every input array by reference"
)]
fn grad_base(x: &[f64; 1]) -> [f64; 1] {
    D::<1>::var(x[0], 0).sin().g
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "the uncertain_fn macro passes every input array by reference"
)]
fn grad_lateral(x: &[f64; 1]) -> [f64; 1] {
    (D::<1>::c(1.0) - D::<1>::var(x[0], 0).sin()).g
}

/// `(F(end to lateral), (r_end + r_other) * slant)` with derivatives.
fn frustum_parts_d(x: &[f64; 3]) -> (D<3>, D<3>) {
    frustum_parts_of(D::var(x[0], 0), D::var(x[1], 1), D::var(x[2], 2))
}

fn frustum_parts_of(r_end: D<3>, r_other: D<3>, h: D<3>) -> (D<3>, D<3>) {
    let dr = r_end - r_other;
    let slant = (h * h + dr * dr).sqrt();
    (
        D::c(1.0) - disk_d(r_end, r_other, h),
        (r_end + r_other) * slant,
    )
}

fn grad_end_to_lateral(x: &[f64; 3]) -> [f64; 3] {
    frustum_parts_d(x).0.g
}

fn grad_lateral_to_end(x: &[f64; 3]) -> [f64; 3] {
    let (e, lateral) = frustum_parts_d(x);
    let r_end = D::<3>::var(x[0], 0);
    (r_end * r_end * e / lateral).g
}

fn grad_lateral_to_lateral(x: &[f64; 3]) -> [f64; 3] {
    let (r1, r2, h) = (D::<3>::var(x[0], 0), D::var(x[1], 1), D::var(x[2], 2));
    let (e1, lateral) = frustum_parts_of(r1, r2, h);
    let (e2, _) = frustum_parts_of(r2, r1, h);
    (D::c(1.0) - (r1 * r1 * e1 + r2 * r2 * e2) / lateral).g
}

fn frustum_limits(_x: &[f64; 3]) -> [(f64, f64); 3] {
    [(0.0, f64::INFINITY); 3]
}

uncertain_fn! {
    /// [`cone_lateral_to_base`] with an uncertain half angle (radians).
    ///
    /// The value has the bits of the plain result. A warning `near_limit` names `half_angle`
    /// when the half angle plus or minus 2 standard deviations leaves `(0, pi/2)`. There is no
    /// seam and no jump.
    ///
    /// # Errors
    ///
    /// [`crate::uncertain::UncertainError::Plain`] for a half angle that the plain call refuses.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::cones::cone_lateral_to_base_u;
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let a = Measured::new(core::f64::consts::FRAC_PI_6, 0.01).unwrap();
    /// let f = cone_lateral_to_base_u(a).unwrap();
    /// assert!((f.value - 0.5).abs() < 1e-15);
    /// // d sin(a) / da = cos(a)
    /// assert!((f.std_dev - 0.01 * 3.0_f64.sqrt() / 2.0).abs() < 1e-12);
    /// ```
    cone_lateral_to_base_u, cone_lateral_to_base_propagate, 1,
    cone_lateral_to_base, grad_base, half_angle_limits, [half_angle]
}

uncertain_fn! {
    /// [`cone_lateral_to_lateral`] with an uncertain half angle (radians).
    ///
    /// Limits and errors as for [`cone_lateral_to_base_u`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::cones::cone_lateral_to_lateral_u;
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let a = Measured::new(core::f64::consts::FRAC_PI_6, 0.01).unwrap();
    /// let f = cone_lateral_to_lateral_u(a).unwrap();
    /// assert!((f.value - 0.5).abs() < 1e-15);
    /// assert!(f.warning.is_none());
    /// ```
    cone_lateral_to_lateral_u, cone_lateral_to_lateral_propagate, 1,
    cone_lateral_to_lateral, grad_lateral, half_angle_limits, [half_angle]
}

uncertain_fn! {
    /// [`frustum_end_to_lateral`] with uncertain lengths `r_end`, `r_other`, `h`.
    ///
    /// A warning `near_limit` names the first length that, plus or minus 2 standard
    /// deviations, reaches 0. There is no seam and no jump.
    ///
    /// # Errors
    ///
    /// [`crate::uncertain::UncertainError::Plain`] for a length that the plain call refuses.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::cones::frustum_end_to_lateral_u;
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v| Measured::new(v, 0.01).unwrap();
    /// let f = frustum_end_to_lateral_u(m(1.0_f64), m(1.0), m(1.0)).unwrap();
    /// assert!((f.value - (5.0_f64.sqrt() - 1.0) / 2.0).abs() < 1e-14);
    /// assert!(f.std_dev > 0.0);
    /// ```
    frustum_end_to_lateral_u, frustum_end_to_lateral_propagate, 3,
    frustum_end_to_lateral, grad_end_to_lateral, frustum_limits, [r_end, r_other, h]
}

uncertain_fn! {
    /// [`frustum_lateral_to_end`] with uncertain lengths `r_end`, `r_other`, `h`.
    ///
    /// Limits and errors as for [`frustum_end_to_lateral_u`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::cones::frustum_lateral_to_end_u;
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = Measured::exact;
    /// let f = frustum_lateral_to_end_u(m(1.0_f64), m(1.0), m(1.0)).unwrap();
    /// assert_eq!(f.std_dev, 0.0);
    /// ```
    frustum_lateral_to_end_u, frustum_lateral_to_end_propagate, 3,
    frustum_lateral_to_end, grad_lateral_to_end, frustum_limits, [r_end, r_other, h]
}

uncertain_fn! {
    /// [`frustum_lateral_to_lateral`] with uncertain lengths `r1`, `r2`, `h`.
    ///
    /// Limits and errors as for [`frustum_end_to_lateral_u`]. There is no seam and no jump.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::cones::frustum_lateral_to_lateral_u;
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v| Measured::new(v, 0.01).unwrap();
    /// let f = frustum_lateral_to_lateral_u(m(1.0_f64), m(1.0), m(1.0)).unwrap();
    /// assert!((f.value - (1.0 - (5.0_f64.sqrt() - 1.0) / 2.0)).abs() < 1e-14);
    /// assert!(f.std_dev > 0.0);
    /// ```
    frustum_lateral_to_lateral_u, frustum_lateral_to_lateral_propagate, 3,
    frustum_lateral_to_lateral, grad_lateral_to_lateral, frustum_limits, [r1, r2, h]
}
