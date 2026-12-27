# Methods of the functions of `cylinder_enclosure`

Written by `tools/bibliography_methods.py --write` from the doc comments of `src/cylinder_enclosure.rs`.

## cylinder_end_to_end

`pub fn cylinder_end_to_end<T: Float>(r: T, h: T) -> Result<T, Error>`
Kind: derived. No outside source: a definition or a derivation in this section.

The view factor from one end disk of a closed right circular cylinder to the other.
Use it for a can-shaped oven, tank or cavity.

Radius `r` and height `h` (`R = r / h`). This is the equal coaxial disks,
`F = 2 R^2 / ((1 + 2 R^2) + sqrt(1 + 4 R^2))`, evaluated as `2 x^2 / den` with
`x = r / h`, `s = sqrt(1 + (2 x)^2)` and `den = (1 + 2 x^2) + s`. The two lengths
share one unit; only their ratio counts. Both must be finite and greater than 0.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

Derivation: Start: `coaxial_disks` with r1 = r2 = `r` at the distance `h`, x = r / h, X = 1 +
(1 + x^2) / x^2 = 2 + 1/x^2: F = (X - sqrt(X^2 - 4)) / 2 = 1 - (sqrt(1 + 4 x^2) - 1) / (2
x^2). Multiplying the numerator and denominator by sqrt(1 + 4 x^2) + 1 removes the
cancellation for small x: F = 2 x^2 / ((1 + 2 x^2) + sqrt(1 + 4 x^2)), the form of the code.

### Errors

[`Error::InvalidInput`] when `r` or `h` is not finite and greater than 0, checked in
that order (names `"r"` and `"h"`). [`Error::NoValue`] when input ratios or intermediate arithmetic
produce a nonfinite result.

### How it fits

Call [`cylinder_end_to_side`] for the rest of the end's view: the two results add up to 1.
Use [`coaxial_disks`](crate::coaxial_disks) when the two disks have different radii.
Background: [view factor](https://en.wikipedia.org/wiki/View_factor).

## cylinder_end_to_side

`pub fn cylinder_end_to_side<T: Float>(r: T, h: T) -> Result<T, Error>`
Kind: derived. No outside source: a definition or a derivation in this section.

The view factor from one end disk of a closed right circular cylinder to its side.
Use it when you need the share of an end that reaches the wall.

Radius `r` and height `h`. With the common parts of [`cylinder_end_to_end`],
`F = (1 + s) / den`, which is `1` minus end-to-end without a subtraction: a long
cylinder (small `r / h`) keeps a result near `1`, and a flat one keeps a small
positive result. The two lengths share one unit. Both must be finite and greater
than 0.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

Derivation: Start: the closed enclosure of the cylinder (two flat ends and a side) and the
summation rule. A flat end does not see itself, so F(end to side) = 1 - F(end to end), where
F(end to end) is `cylinder_end_to_end` for `r` and `h`.

### Errors

[`Error::InvalidInput`] when `r` or `h` is not finite and greater than 0, checked in
that order (names `"r"` and `"h"`). [`Error::NoValue`] when input ratios or intermediate arithmetic
produce a nonfinite result.

### How it fits

Add [`cylinder_end_to_end`] to get 1. Use [`cylinder_side_to_end`] for the reverse
direction. Background: [view factor](https://en.wikipedia.org/wiki/View_factor).

## cylinder_side_to_end

`pub fn cylinder_side_to_end<T: Float>(r: T, h: T) -> Result<T, Error>`
Kind: derived. No outside source: a definition or a derivation in this section.

The view factor from the side of a closed right circular cylinder to one end disk.
Use it when you know the end-to-side value and need the reverse direction.

Radius `r` and height `h` (`R = r / h`). Reciprocity with the end area `pi r^2` and
the side area `2 pi r h` gives `F = (R / 2)` times [`cylinder_end_to_side`], evaluated
as `(x * 0.5) * ((1 + s) / den)`. The two lengths share one unit. Both must be finite
and greater than 0.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

Derivation: Start: reciprocity `A_end` F(end to side) = `A_side` F(side to end). The area
ratio is pi r^2 / (2 pi r h) = x / 2, x = r / h, so F(side to one end) = (x / 2) F(end to
side) with `cylinder_end_to_side`.

### Errors

[`Error::InvalidInput`] when `r` or `h` is not finite and greater than 0, checked in
that order (names `"r"` and `"h"`). [`Error::NoValue`] when input ratios or intermediate arithmetic
produce a nonfinite result.

### How it fits

Start from [`cylinder_end_to_side`]. Use [`cylinder_side_to_self`] for the rest of the
side's view, and [`reciprocity`](crate::reciprocity) for the general rule. Background: [view
factor](https://en.wikipedia.org/wiki/View_factor).

## cylinder_side_to_self

`pub fn cylinder_side_to_self<T: Float>(r: T, h: T) -> Result<T, Error>`
Kind: derived. No outside source: a definition or a derivation in this section.

The view factor from the side of a closed right circular cylinder to itself.

Radius `r` and height `h` (`x = r / h`). The summation rule says this is
`1 - 2` times [`cylinder_side_to_end`]. That difference cancels when the cylinder is
flat, so the function uses `delta = 1 / (s + 2 x)` (equal to `s - 2 x`) and
`F = ((1 + x) + delta * (1 - x)) / den`. The two lengths share one unit. Both must
be finite and greater than 0.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

Derivation: Start: the summation rule on the side of the closed cylinder: F(side to self) + 2
F(side to one end) = 1, with `cylinder_side_to_end` for `r` and `h`. So F = 1 - 2 F(side to
end).

### Errors

[`Error::InvalidInput`] when `r` or `h` is not finite and greater than 0, checked in
that order (names `"r"` and `"h"`). [`Error::NoValue`] when input ratios or intermediate arithmetic
produce a nonfinite result.

### How it fits

Compare it with [`cylinder_side_to_end`], which it uses in the sum.
[`summation_remainder`](crate::summation_remainder) does the same sum for any enclosure.
Background: [view factor](https://en.wikipedia.org/wiki/View_factor).

## coaxial_cylinders_outer_to_inner

`pub fn coaxial_cylinders_outer_to_inner<T: Float>( r_inner: T, r_outer: T, l: T, ) -> Result<T, Error>`
Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).

The view factor from the concave outer side to the convex inner side of equal-length coaxial cylinders.

Arithmetic: `f32` inputs use `f64` intermediates, rounded to `f32` before reciprocity and the enclosure sum; `f64` inputs use `f64` arithmetic ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `r_inner`, `r_outer`, `l` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors
[`Error::InvalidInput`] for invalid lengths, checked in argument order, then radii order.
[`Error::NoValue`] if the closed-form result is nonfinite.

## coaxial_cylinders_inner_to_outer

`pub fn coaxial_cylinders_inner_to_outer<T: Float>( r_inner: T, r_outer: T, l: T, ) -> Result<T, Error>`
Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).

The view factor from the convex inner side to the concave outer side of equal-length coaxial cylinders.

Arithmetic: `f32` inputs use `f64` intermediates, rounded to `f32` before reciprocity and the enclosure sum; `f64` inputs use `f64` arithmetic ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `r_inner`, `r_outer`, `l` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors
[`Error::InvalidInput`] for invalid lengths, checked in argument order, then radii order.
[`Error::NoValue`] if the closed-form result is nonfinite.

## coaxial_cylinders_outer_to_self

`pub fn coaxial_cylinders_outer_to_self<T: Float>(r_inner: T, r_outer: T, l: T) -> Result<T, Error>`
Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).

The view factor from the concave outer side to itself of equal-length coaxial cylinders.

Arithmetic: `f32` inputs use `f64` intermediates, rounded to `f32` before reciprocity and the enclosure sum; `f64` inputs use `f64` arithmetic ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `r_inner`, `r_outer`, `l` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors
[`Error::InvalidInput`] for invalid lengths, checked in argument order, then radii order.
[`Error::NoValue`] if the closed-form result is nonfinite.

## coaxial_cylinders_outer_to_end

`pub fn coaxial_cylinders_outer_to_end<T: Float>(r_inner: T, r_outer: T, l: T) -> Result<T, Error>`
Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).

The view factor from the concave outer side to one end annulus of equal-length coaxial cylinders.

Arithmetic: `f32` inputs use `f64` intermediates, rounded to `f32` before reciprocity and the enclosure sum; `f64` inputs use `f64` arithmetic ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `r_inner`, `r_outer`, `l` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors
[`Error::InvalidInput`] for invalid lengths, checked in argument order, then radii order.
[`Error::NoValue`] if the closed-form result is nonfinite.
