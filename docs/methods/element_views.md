# Methods of the functions of `element_views`

Written by `tools/bibliography_methods.py --write` from the doc comments of `src/element_views.rs`.

## element_to_parallel_rectangle

`pub fn element_to_parallel_rectangle<T: Float>(a: T, b: T, c: T) -> Result<T, Error>`

The view factor from a differential plane element to a parallel rectangle `a` by `b`
at the distance `c`. The normal of the element goes through one corner of the rectangle.

With `X = a / c` and `Y = b / c`,


The square roots are `hypot(1, X)` and `hypot(1, Y)`. The three lengths are in one unit;
only their ratios count. `a`, `b` and `c` must each be finite and greater than 0.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `a`, `b`, `c` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors

[`Error::InvalidInput`] when `a`, `b` or `c` is not finite and greater than 0 (checked
in this order, names `"a"`, `"b"`, `"c"`). [`Error::NoValue`] when input ratios or intermediate arithmetic
produce a nonfinite result.

### How it fits

Use [`parallel_rectangles`](crate::parallel_rectangles) when the source is a whole
rectangle. Use [`element_to_perpendicular_rectangle`] for a target at a right angle.
Background: [view factor](https://en.wikipedia.org/wiki/View_factor).

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).

## element_to_perpendicular_rectangle

`pub fn element_to_perpendicular_rectangle<T: Float>(a: T, b: T, c: T) -> Result<T, Error>`

The view factor from a differential plane element to a perpendicular rectangle.
Use it for a small spot on a floor and a wall.

The element is at the origin with its normal on +z. The rectangle lies in the plane
`y = c` with `0 <= x <= a` and `0 <= z <= b`: one edge of length `a` lies in the plane
of the element, and its first corner is at the foot of the perpendicular from the
element.

With `X = a / c`, `Y = b / c` and `s = hypot(1, Y)`, the catalogue form
`(atan X - atan(X / s) / s) / (2 pi)` cancels when the rectangle is low (`b` small).
The same value, as a sum of two positive terms with `u = s - 1 = Y^2 / (1 + s)`, is


The three lengths are in one unit; only their ratios count. `a`, `b` and `c` must each
be finite and greater than 0.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `a`, `b`, `c` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors

[`Error::InvalidInput`] when `a`, `b` or `c` is not finite and greater than 0 (checked
in this order, names `"a"`, `"b"`, `"c"`). [`Error::NoValue`] when input ratios or intermediate arithmetic
produce a nonfinite result.

### How it fits

Use [`element_to_parallel_rectangle`] for a target that is parallel to the patch. Use
[`perpendicular_rectangles`](crate::perpendicular_rectangles) when the source is a rectangle
that shares an edge with the target. Background: [view
factor](https://en.wikipedia.org/wiki/View_factor).

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).

## element_to_coaxial_disk

`pub fn element_to_coaxial_disk<T: Float>(r: T, h: T) -> Result<T, Error>`

The view factor from a differential plane element to a parallel disk of radius `r`
whose axis goes through the element, at the distance `h`.
Use it for a small sensor under a round lamp or window.

With `R = r / h`, `F = R^2 / (1 + R^2)`. The two lengths are in one unit; only their
ratio counts. `r` and `h` must each be finite and greater than 0.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors

[`Error::InvalidInput`] when `r` or `h` is not finite and greater than 0 (checked in
this order, names `"r"`, `"h"`). [`Error::NoValue`] when input ratios or intermediate arithmetic
produce a nonfinite result.

### How it fits

Use [`coaxial_disks`](crate::coaxial_disks) when the source is a whole disk. Use
[`sphere_to_coaxial_disk`](crate::sphere_to_coaxial_disk) when the source is a ball.
Background: [view factor](https://en.wikipedia.org/wiki/View_factor).

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).

## element_to_sphere

`pub fn element_to_sphere<T: Float>(r: T, d: T) -> Result<T, Error>`

The view factor from a differential plane element to a sphere of radius `r` whose
center lies on the normal of the element, at the center distance `d`.

`F = (r / d)^2`. The element must lie outside the sphere (`d > r`). The two lengths are
in one unit; only their ratio counts. `r` and `d` must each be finite and greater than 0.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `r`, `d` finite and > 0, `d > r`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors

[`Error::InvalidInput`] when `r` or `d` is not finite and greater than 0 (checked in
this order, names `"r"`, `"d"`), or when `d` is not greater than `r` (name `"d"`).

### How it fits

Use [`element_to_coaxial_disk`] for a flat round target. Use
[`concentric_spheres`](crate::concentric_spheres) for a ball inside a ball. Background:
[sphere](https://en.wikipedia.org/wiki/Sphere).

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).

## element_to_parallel_rectangle_offset

`pub fn element_to_parallel_rectangle_offset<T: Float>( x0: T, x1: T, y0: T, y1: T, c: T, ) -> Result<T, Error>`

View factor from the origin, normal +z, to a rectangle in the plane `z = c`.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: finite `x0 < x1`, `y0 < y1` (any sign), `c > 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors
[`Error::InvalidInput`] for nonfinite inputs, `x0>=x1`, `y0>=y1`, or `c<=0`, in argument order.
[`Error::NoValue`] for nonfinite intermediate arithmetic or a nonfinite result.

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).

## element_to_perpendicular_rectangle_offset

`pub fn element_to_perpendicular_rectangle_offset<T: Float>( d: T, y0: T, y1: T, z0: T, z1: T, ) -> Result<T, Error>`

View factor from the origin, normal +z, to a rectangle facing it in `x = d > 0`.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: finite `d > 0`, `y0 < y1` (any sign), `0 <= z0 < z1`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors
[`Error::InvalidInput`] for nonfinite inputs, `d<=0`, `y0>=y1`, `z0<0` or `z0>=z1`, in argument order.
Ordering errors name `y1` or `z1`. [`Error::NoValue`] for nonfinite arithmetic.

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).

## element_to_parallel_disk_offset

`pub fn element_to_parallel_disk_offset<T: Float>(r: T, h: T, e: T) -> Result<T, Error>`

View factor to a parallel disk of radius `r`, height `h`, and axis offset `e`.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: finite `r > 0`, `h > 0`, `e >= 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors
Invalid inputs give [`Error::InvalidInput`] in argument order; nonfinite
arithmetic gives [`Error::NoValue`]. Results are not clamped.

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).

## element_to_parallel_annulus_offset

`pub fn element_to_parallel_annulus_offset<T: Float>( r_inner: T, r_outer: T, h: T, e: T, ) -> Result<T, Error>`

View factor to a parallel annulus with radii `r_inner < r_outer` and offset `e`.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: finite `0 < r_inner < r_outer`, `h > 0`, `e >= 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors
[`Error::InvalidInput`] checks arguments in order, including the outer radius
ordering before height. Nonfinite arithmetic gives [`Error::NoValue`].

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).
