# Methods of the functions of `tubes_2d`

Written by `tools/bibliography_methods.py --write` from the doc comments of `src/tubes_2d.rs`.

## parallel_cylinders

`pub fn parallel_cylinders<T: Float>(r: T, d: T) -> Result<T, Error>`
Kind: derived. No outside source: a definition or a derivation in this section.

The view factor between two equal, infinitely long parallel cylinders of radius `r`
whose axes are the distance `d` apart.
Use it for two pipes or wires that run side by side.

With `X = d / (2 r)` and `q = sqrt((X - 1) (X + 1))`,


This is the catalogue form `(sqrt(X^2 - 1) + asin(1/X) - X) / pi`. `atan2(1, q)` is
`asin(1/X)`, and `q` is `sqrt((X - 1) (X + 1))` rather than `sqrt(X^2 - 1)`, so the
value stays accurate when the cylinders nearly touch (`X` near 1, where `asin(1/X)`
loses about half of its digits). The cylinders touch at `d = 2 r`, where
`F = 1/2 - 1/pi`.

`r` and `d` are checked first, in that order: each must be finite and greater than 0,
then `d >= 2 r`.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `r`, `d` finite and > 0, `d >= 2 r`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

Derivation: Start: for diffuse surfaces dF(1->2) = cos(b1) cos(b2) dA2 / (pi r^2); the kernel
is symmetric, so A1 F12 = A2 F21, and over a closed enclosure the factors sum to 1. Two equal
cylinders of radius `r` at the centre distance `d`, X = d / (2 r). Hottel's belts: each
crossed string is 2 sqrt((d/2)^2 - r^2) = 2 r sqrt(X^2 - 1) plus arcs, each uncrossed string
is d = 2 r X plus arcs; the arcs of the two belts differ by 2 r asin(1/X) for each of the two
pairs of strings. Crossed belt minus uncrossed belt = 2 (2 r sqrt(X^2 - 1) - 2 r X) + 2 (2 r
asin(1/X)) = 4 r (sqrt(X^2 - 1) + asin(1/X) - X). With A1 = 2 pi r per unit length, F12 =
(crossed - uncrossed) / (2 A1) = (sqrt(X^2 - 1) + asin(1/X) - X) / pi.

### Errors

[`Error::InvalidInput`] when `r` or `d` is not finite and greater than 0 (names `"r"`
and `"d"`), or when `d < 2 r` (name `"d"`: the cylinders would intersect).
[`Error::NoValue`] if extreme input magnitudes produce a non-finite result.

### How it fits

Use [`concentric_cylinders`] for a pipe inside a pipe. Use [`plane_to_tube_row`] for a wall
in front of a row of tubes. Background: [view
factor](https://en.wikipedia.org/wiki/View_factor).

## concentric_cylinders

`pub fn concentric_cylinders<T: Float>(r_inner: T, r_outer: T) -> Result<T, Error>`
Kind: derived. No outside source: a definition or a derivation in this section.

The view factor from an outer infinitely long cylinder of radius `r_outer` to a
concentric inner cylinder of radius `r_inner`.
Use it for a pipe in a pipe.


The outer cylinder sees the inner one with this factor; the rest of its view is of
itself. `r_inner` and `r_outer` are checked first, in that order: each must be finite
and greater than 0, then `r_outer > r_inner`.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `r_inner`, `r_outer` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

Derivation: Start: for diffuse surfaces dF(1->2) = cos(b1) cos(b2) dA2 / (pi r^2); the kernel
is symmetric, so A1 F12 = A2 F21, and over a closed enclosure the factors sum to 1. The inner
cylinder `r_inner` is convex, so it sees only the outer one: F12 = 1. Reciprocity A1 F12 = A2
F21 with the areas per unit length 2 pi `r_inner` and 2 pi `r_outer` gives F21 = `r_inner` /
`r_outer`, the result; the outer surface sees itself with 1 - F21.

### Errors

[`Error::InvalidInput`] when `r_inner` or `r_outer` is not finite and greater than 0
(names `"r_inner"` and `"r_outer"`), or when `r_outer <= r_inner` (name `"r_outer"`).
[`Error::NoValue`] if extreme input magnitudes produce a non-finite result.

### How it fits

[`concentric_spheres`](crate::concentric_spheres) is the same idea for balls, with the ratio
squared. Use [`parallel_cylinders`] for two pipes side by side. Background:
[cylinder](https://en.wikipedia.org/wiki/Cylinder).

## plane_to_tube_row

`pub fn plane_to_tube_row<T: Float>(d: T, s: T) -> Result<T, Error>`
Kind: derived. No outside source: a definition or a derivation in this section.

The view factor from an infinite plane to one pitch of a parallel row of tubes.
Use it for a boiler wall with a row of tubes, or a heat exchanger.

The tubes have diameter `d` and center-to-center pitch `s`, and the row is parallel to
the plane. With `x = d / s` and `q = sqrt((1 - x) (1 + x))`,


This is the catalogue form `1 - sqrt(1 - x^2) + x atan(sqrt(1/x^2 - 1))`. The square
root is `sqrt((1 - x) (1 + x))`, and `x^2 / (1 + q)` is `1 - q`, so the value stays
accurate when the tubes nearly touch (`x` near 1). Touching tubes (`s = d`) give `F = 1`.
Far apart, `F` tends to `(pi/2) (d/s)`.

`d` and `s` are checked first, in that order: each must be finite and greater than 0,
then `s >= d`.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `d`, `s` finite and > 0, `s >= d`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

Derivation: Start: for diffuse surfaces dF(1->2) = cos(b1) cos(b2) dA2 / (pi r^2); the kernel
is symmetric, so A1 F12 = A2 F21, and over a closed enclosure the factors sum to 1. A plane
sees one row of tubes of diameter `d` at the pitch `s`, p = d / s. For the direction at the
angle t from the normal the blocked fraction of the rays is min(1, p / cos t), since the tubes
of the row cover the width d of every pitch s seen in projection. With dF = cos(t) dt / 2 the
factor is the integral over t in (-pi/2, pi/2) of (cos t / 2) min(1, p / cos t) dt. For |t| <
acos(p) the integrand is p / 2, for larger |t| it is cos(t) / 2. So F = p acos(p) + (1 -
sin(acos p)) = p acos(p) + 1 - sqrt(1 - p^2).

### Errors

[`Error::InvalidInput`] when `d` or `s` is not finite and greater than 0 (names `"d"`
and `"s"`), or when `s < d` (name `"s"`: the tubes would intersect).
[`Error::NoValue`] if extreme input magnitudes produce a non-finite result.

### How it fits

Use [`strip_to_cylinder`] for a strip of the wall and one tube. Use [`parallel_cylinders`]
for two tubes without a wall. Background: [heat
exchanger](https://en.wikipedia.org/wiki/Heat_exchanger).

## strip_to_cylinder

`pub fn strip_to_cylinder<T: Float>(r: T, b1: T, b2: T, c: T) -> Result<T, Error>`
Kind: derived. No outside source: a definition or a derivation in this section.

The view factor from a strip of a plane to an infinitely long cylinder parallel to the
strip.
Use it to find how much of a wall a pipe sees.

The strip is `b1 <= x <= b2` on the plane. The cylinder has radius `r` and its axis is
at the distance `c` from the plane, above `x = 0`. With `rho = r / c`, `p1 = b1 / c`,
`p2 = b2 / c` and `dp = p2 - p1`,


This is the catalogue form `r / (b2 - b1) (atan(b2/c) - atan(b1/c))`. `atan2(dp, 1 + p1 p2)`
is that difference of arc tangents, including when `1 + p1 p2` is negative (a wide strip).
A strip symmetric about the foot of the perpendicular has the same view factor as either
half, because the two halves see the cylinder equally.

Inputs are checked first, in order: `r` finite and greater than 0; `b1` and `b2` finite;
`b2 > b1`; `c` finite and greater than 0; `c > r` (the cylinder must not meet the plane).

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `r`, `c` finite and > 0, `c > r`, finite `b1 < b2`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

Derivation: Start: for diffuse surfaces dF(1->2) = cos(b1) cos(b2) dA2 / (pi r^2); the kernel
is symmetric, so A1 F12 = A2 F21, and over a closed enclosure the factors sum to 1. A cylinder
of radius `r` sees a strip at the distance `c` from its axis, the strip running from `b1` to
`b2` along the strip: by symmetry of the cylinder the strip is seen under the angle between
the two lines from the axis to the ends, atan(b2/c) - atan(b1/c); the cylinder circumference
gives F21 = (atan(b2/c) - atan(b1/c)) / (2 pi). Reciprocity with A1 = (b2 - b1) per unit
length and A2 = 2 pi r gives F12 = r (atan(b2/c) - atan(b1/c)) / (b2 - b1).

### Errors

[`Error::InvalidInput`] when `r` or `c` is not finite and greater than 0 (names `"r"` and
`"c"`), when `b1` or `b2` is not finite (names `"b1"` and `"b2"`), when `b2 <= b1` (name
`"b2"`), or when `c <= r` (name `"c"`). [`Error::NoValue`] if extreme coordinate
ratios produce a non-finite result, or the scaled endpoints round to the same value.

### How it fits

Use [`plane_to_tube_row`] for a whole wall and a row of tubes. Use
[`parallel_strips_offset`](crate::parallel_strips_offset) when the target is a strip.
Background: [arc tangent](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions).

## parallel_cylinders_unequal

`pub fn parallel_cylinders_unequal<T: Float>(r1: T, r2: T, d: T) -> Result<T, Error>`
Kind: derived. No outside source: a definition or a derivation in this section.

The view factor from cylinder 1 (radius `r1`) to cylinder 2 (radius `r2`), two
infinitely long parallel cylinders whose axes are the distance `d` apart.

With `s = r1 + r2`, `w = r2 - r1`, `ds = sqrt((d - s) (d + s))`,
`dw = sqrt((d - w) (d + w))` and `phi = atan2(w, dw)`, the crossed strings with belts give


`atan2(s, ds)` is `asin(s / d)` and `phi` is `asin((r2 - r1) / d)`. The square roots are
formed from products of gaps, so the value stays accurate when the cylinders nearly
touch (`d` near `s`). Equal radii give [`parallel_cylinders`].

`r1`, `r2` and `d` are checked first, in that order: each must be finite and greater than
0, then `d >= r1 + r2`.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `r1`, `r2`, `d` finite and > 0, `d >= r1 + r2`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

Derivation: Start: for diffuse surfaces dF(1->2) = cos(b1) cos(b2) dA2 / (pi r^2); the kernel
is symmetric, so A1 F12 = A2 F21, and over a closed enclosure the factors sum to 1. Radii
`r1`, `r2`, centre distance `d`. The crossed (inner tangent) belt has the straight parts 2
sqrt(d^2 - (r1 + r2)^2) and wraps each cylinder by pi + 2 asin((r1 + r2)/d); the uncrossed
(outer tangent) belt has the straight parts 2 sqrt(d^2 - (r1 - r2)^2) and wraps the larger
cylinder by pi + 2 asin(|r1 - r2|/d), the smaller by pi - 2 asin(|r1 - r2|/d). The area of
cylinder 1 per unit length is 2 pi r1, so F12 = (crossed - uncrossed) / (4 pi r1); for r1 = r2
it reduces to `parallel_cylinders`.

### Errors

[`Error::InvalidInput`] when `r1`, `r2` or `d` is not finite and greater than 0 (names
`"r1"`, `"r2"` and `"d"`), or when `d < r1 + r2` (name `"d"`: the cylinders would
intersect). [`Error::NoValue`] if extreme input magnitudes produce a non-finite result.
