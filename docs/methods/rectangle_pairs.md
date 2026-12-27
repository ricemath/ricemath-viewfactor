# Methods of the functions of `rectangle_pairs`

Written by `tools/bibliography_methods.py --write` from the doc comments of `src/rectangle_pairs.rs`.

## parallel_rectangles

`pub fn parallel_rectangles<T: Float>(a: T, b: T, c: T) -> Result<T, Error>`
Kind: derived. No outside source: a definition or a derivation in this section.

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

Derivation: Start: A1 F12 = double integral of z^2 / (pi q^2) dA1 dA2, q = x^2 + y^2 + z^2
with x, y the coordinate differences; take the unit z. Let g(x, y) = x hy atan(x/hy) + y hx
atan(y/hx) - ln(1 + x^2 + y^2) / 2, hx = sqrt(1 + x^2), hy = sqrt(1 + y^2). Then `g_x` = hy
atan(x/hy) + (x y / hx) atan(y/hx) (the rational terms cancel), `g_xx` = 1/hx^2 + y atan(y/hx)
/ hx^3, and `g_xxyy` = 1/(hx^2 q) + (q - 2 y^2) / (hx^2 q^2) = 2 / q^2 with q - y^2 = hx^2. So
`g_xxyy` is the kernel, up to the factor 1/(2 pi). Integration over the four coordinates,
where the kernel depends only on differences, gives the 16-term sum of g with the signs
(-1)^(i+j+k+m), and F12 = sum / (2 pi A1) in units of z. For two equal opposite rectangles `a`
by `b` at the distance `c` (X = a/c, Y = b/c) the 16 terms combine to 4 (g(X, Y) - g(X, 0) -
g(0, Y) + g(0, 0)), with g(0, 0) = 0, so F = 4 (g(X, Y) - g(X, 0) - g(0, Y)) / (2 pi X Y). The
series for small X in the code is the Taylor series of this expression.

### Errors

[`Error::InvalidInput`] when `a`, `b` or `c` is not finite and greater than 0 (checked
in this order). [`Error::NoValue`] when input ratios or intermediate arithmetic
produce a nonfinite result.

### How it fits

Use [`parallel_rectangles_offset`](crate::parallel_rectangles_offset) for different sizes or
a sideways shift. Use [`perpendicular_rectangles`] when the rectangles share an edge. Use
[`element_to_parallel_rectangle`](crate::element_to_parallel_rectangle) when the source is a
small patch. Background: [view factor](https://en.wikipedia.org/wiki/View_factor).

## perpendicular_rectangles

`pub fn perpendicular_rectangles<T: Float>(w: T, h: T, l: T) -> Result<T, Error>`
Kind: derived. No outside source: a definition or a derivation in this section.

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

Derivation: Start: rectangle 1 in the plane z = 0 at the distance x from the common line,
rectangle 2 in the plane x = 0 at the height z, d the difference of the positions along the
line. The kernel is x z / (pi q^2), q = x^2 + z^2 + d^2. Let r^2 = x^2 + z^2 and H = (d^2 -
r^2) ln(q) / 4 + r d atan(d/r). Then `H_d` = d ln(q) / 2 + d / 2 + r atan(d/r), `H_dd` = ln(q)
/ 2 + 3 / 2 and `H_ddxz` = -2 x z / q^2, which is -2 times the kernel numerator form. The
integral over the two ends along the line changes the sign, so the 16-term signed sum of H
over the corners divided by 2 pi A1 is F12. With the common edge x0 = z0 = 0, equal ends along
the line (length `l`), and the widths `w` (in the plane z = 0) and `h`, the sum reduces to the
closed form of the code with A1 = w l.

### Errors

[`Error::InvalidInput`] when `w`, `h` or `l` is not finite and greater than 0 (checked
in this order). [`Error::NoValue`] when input ratios or intermediate arithmetic
produce a nonfinite result.

### How it fits

Use [`parallel_rectangles`] for rectangles in parallel planes. Use
[`reciprocity`](crate::reciprocity) with the areas w l and h l to get the other direction.
Use [`element_to_perpendicular_rectangle`](crate::element_to_perpendicular_rectangle) for a
small patch. Background: [view factor](https://en.wikipedia.org/wiki/View_factor).
