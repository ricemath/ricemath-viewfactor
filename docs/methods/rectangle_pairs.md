# Methods of the functions of `rectangle_pairs`

Written by `tools/bibliography_methods.py --write` from the doc comments of `src/rectangle_pairs.rs`.

## parallel_rectangles

`pub fn parallel_rectangles<T: Float>(a: T, b: T, c: T) -> Result<T, Error>`

The view factor between two equal, parallel rectangles `a` by `b` that are directly
opposed (each corner on the normal through a corner of the other) at the distance `c`.
Use it for two walls, panels or plates of the same size that face each other.

With `X = a / c` and `Y = b / c`, the catalogue form is


The function sums it as three positive terms: the logarithm as
`ln_1p(X^2 Y^2 / (1 + X^2 + Y^2)) / 2`, and `X d(X)`, `Y d(Y)` with
`d(X) = sqrt(1 + Y^2) atan(X / sqrt(1 + Y^2)) - atan X` in a form without cancellation
(a series for `X < 1/4`). The result is accurate also for rectangles far apart, where
`F` is close to `X Y / pi`.

The three lengths are in one unit; only their ratios count.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `a`, `b`, `c` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors

[`Error::InvalidInput`] when `a`, `b` or `c` is not finite and greater than 0 (checked
in this order). [`Error::NoValue`] when input ratios or intermediate arithmetic
produce a nonfinite result.

### How it fits

Use [`parallel_rectangles_offset`](crate::parallel_rectangles_offset) for different sizes or
a sideways shift. Use [`perpendicular_rectangles`] when the rectangles share an edge. Use
[`element_to_parallel_rectangle`](crate::element_to_parallel_rectangle) when the source is a
small patch. Background: [view factor](https://en.wikipedia.org/wiki/View_factor).

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).

## perpendicular_rectangles

`pub fn perpendicular_rectangles<T: Float>(w: T, h: T, l: T) -> Result<T, Error>`

The view factor from rectangle 1 (`w` by `l`) to rectangle 2 (`h` by `l`): two
rectangles in perpendicular planes with the common edge `l`.
Use it for a floor and a wall, or two sides of a box.

With `W = w / l`, `H = h / l` and `R = sqrt(W^2 + H^2)`, the catalogue form is
`F = 1 / (pi W) [W atan(1/W) + H atan(1/H) - R atan(1/R) + 1/4 ln(A B^(W^2) C^(H^2))]`,
`A = (1 + W^2)(1 + H^2) / (1 + W^2 + H^2)`, `B = W^2 (1 + W^2 + H^2) / ((1 + W^2) R^2)`,
`C = H^2 (1 + W^2 + H^2) / ((1 + H^2) R^2)`. The function evaluates the atan part `J` as
written when the smaller of `W`, `H` is at least 1, else as
`pi M m / (M + m + R) - m atan m + (R - M) atan R + M atan((R - M) / (1 + R M))` with
`M`, `m` the larger and the smaller of `W`, `H` and `R - M = m^2 / (M + R)`; and the
logarithms as `ln_1p` forms (`ln B = ln_1p(-H^2 / ((1 + W^2) R^2))`). For a long common
edge (`W`, `H` small) the result tends to the 2D value `(w + h - sqrt(w^2 + h^2)) / (2 w)`.

The three lengths are in one unit; only their ratios count. `F21` follows by
[`reciprocity`](crate::reciprocity) with the areas `w l` and `h l`.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `w`, `h`, `l` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors

[`Error::InvalidInput`] when `w`, `h` or `l` is not finite and greater than 0 (checked
in this order). [`Error::NoValue`] when input ratios or intermediate arithmetic
produce a nonfinite result.

### How it fits

Use [`parallel_rectangles`] for rectangles in parallel planes. Use
[`reciprocity`](crate::reciprocity) with the areas w l and h l to get the other direction.
Use [`element_to_perpendicular_rectangle`](crate::element_to_perpendicular_rectangle) for a
small patch. Background: [view factor](https://en.wikipedia.org/wiki/View_factor).

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).
