# Methods of the functions of `offset_rectangles`

Written by `tools/bibliography_methods.py --write` from the doc comments of `src/offset_rectangles.rs`.

## parallel_rectangles_offset

`pub fn parallel_rectangles_offset<T: Float>(r1: Rect<T>, r2: Rect<T>, z: T) -> Result<T, Error>`
Kind: derived. No outside source: a definition or a derivation in this section.

The view factor from rectangle `r1` to rectangle `r2`.
Use it for any two parallel rectangles.

The two rectangles lie in parallel planes a distance `z` apart, and every edge is
parallel to the x or the y axis. `r1` is in the plane `z = 0` and `r2` is in the
plane at distance `z`. With corners `(x_i, y_j)` of `r1` and `(u_k, v_m)` of `r2`,
the catalogue sum is


The function divides every length by `z` and sums the 16 terms of
`g(x, y) = x hy atan(x / hy) + y hx atan(y / hx) - 1/2 ln(1 + x^2 + y^2)`,
with `hy = hypot(y, 1)` and `hx = hypot(x, 1)`. A term is added when `i + j + k + m`
is even and subtracted when it is odd. The sum cancels when the rectangles are small
or far apart. Equal rectangles directly opposed give the value of
[`parallel_rectangles`](crate::parallel_rectangles).

Coordinates and `z` are in one unit; only their ratios count.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: finite [`Rect`] bounds with `x0 < x1`, `y0 < y1`, and `z` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

Derivation: Start: A1 F12 = double integral of z^2 / (pi q^2) dA1 dA2, q = x^2 + y^2 + z^2
with x, y the coordinate differences; take the unit z. Let g(x, y) = x hy atan(x/hy) + y hx
atan(y/hx) - ln(1 + x^2 + y^2) / 2, hx = sqrt(1 + x^2), hy = sqrt(1 + y^2). Then `g_x` = hy
atan(x/hy) + (x y / hx) atan(y/hx) (the rational terms cancel), `g_xx` = 1/hx^2 + y atan(y/hx)
/ hx^3, and `g_xxyy` = 1/(hx^2 q) + (q - 2 y^2) / (hx^2 q^2) = 2 / q^2 with q - y^2 = hx^2. So
`g_xxyy` is the kernel, up to the factor 1/(2 pi). Integration over the four coordinates,
where the kernel depends only on differences, gives the 16-term sum of g with the signs
(-1)^(i+j+k+m), and F12 = sum / (2 pi A1) in units of z. For `r1` and `r2` at the height `z`
the four x ends and four y ends (differences x1 - x2 and y1 - y2) are the corners of the sum,
so F12 = sum / (2 pi A1) with A1 the area of `r1`, the lengths scaled by `z`.

### Errors

[`Error::InvalidInput`] with the name `"r1"` when a coordinate of `r1` is not finite,
or when `x0 >= x1` or `y0 >= y1` (the four coordinates are checked, then the two
inequalities). The same checks use the name `"r2"`. The name `"z"` when `z` is not
finite and greater than 0. The checks run in the order `r1`, `r2`, `z`.
[`Error::NoValue`] when input ratios or intermediate arithmetic
produce a nonfinite result.

### How it fits

Use [`parallel_rectangles`](crate::parallel_rectangles) for equal rectangles that face each
other straight on. Use [`perpendicular_rectangles`](crate::perpendicular_rectangles) when
the planes meet at a right angle. Background: [view
factor](https://en.wikipedia.org/wiki/View_factor).

## perpendicular_rectangles_offset

`pub fn perpendicular_rectangles_offset<T: Float>(r1: Rect<T>, r2: Rect<T>) -> Result<T, Error>`
Kind: derived. No outside source: a definition or a derivation in this section.

View factor between perpendicular rectangles with parallel edges.

`r1` lies in z = 0; `r2` lies in x = 0, with its x fields denoting z.
Divide lengths by the largest extent, then evaluate the 16 terms in i/j/k/m order:
`A1 F12 = sum (-1)^(i+j+k+m) H(x_i,z_k,v_m-y_j)/(2 pi)`
`H = (d^2-r^2)/4 ln(r^2+d^2) + r d atan(d/r), r = hypot(x,z)`
`H(0,0,d) = d^2/2 ln(abs(d)); H(0,0,0) = 0; H(x,z,0) = -r^2/2 ln(r).`
Nonnegative x lower bounds; arbitrary y intervals. One unit; no clamping.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: finite [`Rect`] bounds with `x0 < x1`, `y0 < y1`, and `x0 >= 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

Derivation: Start: rectangle 1 in the plane z = 0 at the distance x from the common line,
rectangle 2 in the plane x = 0 at the height z, d the difference of the positions along the
line. The kernel is x z / (pi q^2), q = x^2 + z^2 + d^2. Let r^2 = x^2 + z^2 and H = (d^2 -
r^2) ln(q) / 4 + r d atan(d/r). Then `H_d` = d ln(q) / 2 + d / 2 + r atan(d/r), `H_dd` = ln(q)
/ 2 + 3 / 2 and `H_ddxz` = -2 x z / q^2, which is -2 times the kernel numerator form. The
integral over the two ends along the line changes the sign, so the 16-term signed sum of H
over the corners divided by 2 pi A1 is F12. For `r1` and `r2` the corners are the end
coordinates of the two rectangles (x, z from the distances to the common line, d from the
differences along it), and A1 is the area of `r1`.

### Errors
[`Error::InvalidInput`] names `"r1"` or `"r2"` for nonfinite coordinates,
unordered bounds or negative x0. Check rectangles in argument order, then signs.
[`Error::NoValue`] indicates nonfinite arithmetic, including area underflow.
