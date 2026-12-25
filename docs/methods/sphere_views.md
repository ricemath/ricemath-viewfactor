# Methods of the functions of `sphere_views`

Written by `tools/bibliography_methods.py --write` from the doc comments of `src/sphere_views.rs`.

## sphere_to_coaxial_disk

`pub fn sphere_to_coaxial_disk<T: Float>(r: T, h: T) -> Result<T, Error>`

The view factor from a sphere to a coaxial disk of radius `r`.
Use it for a lamp or a heat source and a round target.

The axis of the disk goes through the center of the sphere. `h` is the distance from
the center to the plane of the disk. The radius of the sphere does not count, and the
sphere does not cut the plane of the disk.

With `R = r / h` and `s = sqrt(1 + R^2)`, the catalogue form
`(1 - 1 / sqrt(1 + R^2)) / 2` cancels for a small disk. The function evaluates the same
value without that cancellation:


For a small disk the result is close to `R^2 / 4`. The two lengths are in one unit;
only their ratio counts.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors

[`Error::InvalidInput`] when `r` or `h` is not finite and greater than 0 (checked in
this order, names `"r"` and `"h"`). [`Error::NoValue`] when input ratios or intermediate arithmetic
produce a nonfinite result.

### How it fits

Use [`element_to_coaxial_disk`](crate::element_to_coaxial_disk) when the source is a small
flat patch. Use [`sphere_to_rectangle_corner`] when the target is a rectangle. Background:
[solid angle](https://en.wikipedia.org/wiki/Solid_angle).

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).

## sphere_to_rectangle_corner

`pub fn sphere_to_rectangle_corner<T: Float>(a: T, b: T, h: T) -> Result<T, Error>`

The view factor from a sphere to a rectangle `a` by `b`.

The center of the sphere is on the normal through one corner of the rectangle, at the
distance `h` from the plane. Four such rectangles around the foot of the normal make
the rectangle that has the foot at its center.

With `X = a / h` and `Y = b / h` the form is
`atan(X Y / sqrt(1 + X^2 + Y^2)) / (4 pi)`, evaluated in this order:


The three lengths are in one unit; only their ratios count.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `a`, `b`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors

[`Error::InvalidInput`] when `a`, `b` or `h` is not finite and greater than 0 (checked
in this order, names `"a"`, `"b"` and `"h"`). [`Error::NoValue`] when input ratios or intermediate arithmetic
produce a nonfinite result.

### How it fits

Use [`sphere_to_coaxial_disk`] for a round target. Use
[`element_to_parallel_rectangle`](crate::element_to_parallel_rectangle) for a small patch
instead of a sphere. Background: [solid angle](https://en.wikipedia.org/wiki/Solid_angle).

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).

## concentric_spheres

`pub fn concentric_spheres<T: Float>(r_inner: T, r_outer: T) -> Result<T, Error>`

The view factor from an outer sphere of radius `r_outer` to a concentric inner sphere
of radius `r_inner`.
Use it for a hot ball in a spherical shell.

The inner sphere sees the outer sphere with view factor 1, so reciprocity gives
`(r_inner / r_outer)^2`. The function evaluates that square in this order:


The two radii are in one unit; only their ratio counts.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `r_inner`, `r_outer` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors

[`Error::InvalidInput`] when `r_inner` or `r_outer` is not finite and greater than 0
(checked in this order, names `"r_inner"` and `"r_outer"`), or when `r_outer` is not
greater than `r_inner` (name `"r_outer"`).

### How it fits

Use [`reciprocity`](crate::reciprocity) for other area pairs and
[`summation_remainder`](crate::summation_remainder) for the share that is left. Use
[`concentric_cylinders`](crate::concentric_cylinders) for long pipes. Background:
[sphere](https://en.wikipedia.org/wiki/Sphere).

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).

## sphere_to_parallel_rectangle_offset

`pub fn sphere_to_parallel_rectangle_offset<T: Float>( x0: T, x1: T, y0: T, y1: T, h: T, ) -> Result<T, Error>`

Sphere at the origin to a rectangle in the plane `z = h`.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: finite `x0 < x1`, `y0 < y1`, `h > 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors
[`Error::InvalidInput`]: first invalid argument, `x1`/`y1` for order; [`Error::NoValue`]: nonfinite.

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).

## sphere_to_coaxial_annulus

`pub fn sphere_to_coaxial_annulus<T: Float>(r_inner: T, r_outer: T, h: T) -> Result<T, Error>`

Sphere to a coaxial annulus, without subtracting nearly equal disk factors.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: finite `0 <= r_inner < r_outer`, `h > 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors
[`Error::InvalidInput`]: first invalid input, `r_outer` for order; [`Error::NoValue`]: nonfinite.

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).

## sphere_to_triangle

`pub fn sphere_to_triangle<T: Float>(p0: [T; 3], p1: [T; 3], p2: [T; 3]) -> Result<T, Error>`

Sphere at the origin to a triangle, using its unsigned solid angle and nested hypot norms.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: finite vertex coordinates of a nondegenerate triangle whose plane is clear of the center; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors
[`Error::InvalidInput`] names the first nonfinite vertex, or `p0` for a
zero triple product (a degenerate triangle or a plane through the center).
Nonfinite arithmetic gives [`Error::NoValue`].

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).
