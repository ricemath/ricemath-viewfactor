# Methods of the functions of `relations`

Written by `tools/bibliography_methods.py --write` from the doc comments of `src/relations.rs`.

## reciprocity

`pub fn reciprocity<T: Float>(f12: T, a1: T, a2: T) -> Result<T, Error>`
Kind: definition. No outside source: a definition or a derivation in this section.

The view factor `F21` from `F12` by reciprocity: `F21 = F12 A1 / A2`.

`f12` is the view factor from surface 1 to surface 2, `a1` and `a2` are the areas of the
surfaces (in one unit; for a 2D configuration, the lengths of the cross sections).

Method: `f12 = 0` gives 0; else `r = f12 * (a1 / a2)`. A result greater than 1 by at
most `2 eps` (rounding) gives exactly 1.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `f12` finite in `[0, 1]` (dimensionless); `a1`, `a2` finite and > 0 in one area unit. The result is a dimensionless view factor.

### Errors

[`Error::InvalidInput`] when `f12` is not finite or not in `[0, 1]` (name `"f12"`),
or an area is not finite and greater than 0 (`"a1"`, `"a2"`), checked in this order.
[`Error::NoValue`] when the computed result exceeds `1 + 2 eps`, including
overflow: the inputs do not belong to one pair of surfaces.

### How it fits

Call it after any function that gives F12 to get the other direction. Use
[`summation_remainder`] when you need the last share of an enclosure instead. Background:
[view factor](https://en.wikipedia.org/wiki/View_factor).

## summation_remainder

`pub fn summation_remainder<T: Float>(known: &[T]) -> Result<T, Error>`
Kind: definition. No outside source: a definition or a derivation in this section.

The last view factor of a surface of an enclosure by the summation rule:
`1 - (sum of the known view factors)`.

`known` holds the other view factors from the same surface (to every other surface of the
enclosure, and to itself when it is concave). An empty slice gives 1.

Method: the sum `s` of the items in the order of the slice, `r = 1 - s`. A negative `r`
of at most `n eps` (`n` the number of items; rounding of the sum) gives exactly 0.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: each item finite in `[0, 1]` (dimensionless view factors). The result is a dimensionless view factor.

### Errors

[`Error::InvalidInput`] (name `"known"`) when an item is not finite or not in `[0, 1]`.
[`Error::NoValue`] when the computed sum exceeds `1 + n eps`,
where `n` is the slice length (smaller rounding excesses give exactly 0).

### How it fits

Use it after you have found all but one view factor of a surface. Use [`reciprocity`] when
you know the reverse direction instead. Background: [view
factor](https://en.wikipedia.org/wiki/View_factor).

## two_surface_exchange

`pub fn two_surface_exchange<T: Float>(e1: T, e2: T, a1: T, a2: T, f12: T) -> Result<T, Error>`
Kind: derived. No outside source: a definition or a derivation in this section.

Gray diffuse two-surface enclosure exchange factor, normalized to area `a1`.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `e1`, `e2`, `f12` in `(0, 1]` (dimensionless); `a1`, `a2` finite and > 0 in one area unit. The result is a dimensionless exchange factor.

Derivation: Start: a gray diffuse surface has the radiosity J = e Eb + (1 - e) G, G the
irradiation, and the net flow Q = A (J - G) = (Eb - J) e A / (1 - e), a resistance (1 - e) /
(e A) between Eb and J. Between surfaces Q12 = A1 F12 (J1 - J2), a resistance 1 / (A1 F12).
Two surfaces `e1`, `e2`, `a1`, `a2`, `f12`: the three resistances are in series, Q = (Eb1 -
Eb2) / ((1 - e1) / (e1 a1) + 1 / (a1 f12) + (1 - e2) / (e2 a2)). The code returns F with Q =
sigma a1 F (T1^4 - T2^4), so F = 1 / ((1 - e1) / e1 + 1 / f12 + (1 - e2) / e2 (a1 / a2)).

### Errors
[`Error::InvalidInput`]: e1, e2, f12 outside (0,1] or areas not positive finite; argument order.
Returns [`Error::NoValue`] if `F21 = f12 * (a1/a2) > 1` or arithmetic is nonfinite.

## reradiating_exchange

`pub fn reradiating_exchange<T: Float>(e1: T, e2: T, a1: T, a2: T, f12: T) -> Result<T, Error>`
Kind: derived. No outside source: a definition or a derivation in this section.

Exchange between two gray diffuse surfaces with a third, adiabatic surface.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `e1`, `e2`, `f12` in `(0, 1]` (dimensionless); `a1`, `a2` finite and > 0 in one area unit. The result is a dimensionless exchange factor.

Derivation: Start: a gray diffuse surface has the radiosity J = e Eb + (1 - e) G, G the
irradiation, and the net flow Q = A (J - G) = (Eb - J) e A / (1 - e), a resistance (1 - e) /
(e A) between Eb and J. Between surfaces Q12 = A1 F12 (J1 - J2), a resistance 1 / (A1 F12). A
third surface that reradiates has no net flow, so J3 floats. For two flat or convex surfaces
the direct path a1 f12 is in parallel with the two paths in series, 1 / (1 / (a1 (1 - f12)) +
1 / (a2 - a1 f12)), since F13 = 1 - f12 and a2 F23 = a2 - a1 f12. The sum of these two
conductances replaces 1 / (a1 f12) in the series of `two_surface_exchange` with `e1`, `e2`,
`a1`, `a2`.

### Errors
[`Error::InvalidInput`]: e1, e2, f12 outside (0,1] or areas not positive finite; argument order.
Returns [`Error::NoValue`] if `F21 > 1` or arithmetic is nonfinite.

## shielded_plates_exchange

`pub fn shielded_plates_exchange<T: Float>( e1: T, e2: T, e_shield: T, shields: u32, ) -> Result<T, Error>`
Kind: derived. No outside source: a definition or a derivation in this section.

Exchange factor for infinite parallel gray plates with `shields` identical shields.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `e1`, `e2`, `e_shield` in `(0, 1]` (dimensionless); `shields` is a count. The result is a dimensionless exchange factor.

Derivation: Start: a gray diffuse surface has the radiosity J = e Eb + (1 - e) G, G the
irradiation, and the net flow Q = A (J - G) = (Eb - J) e A / (1 - e), a resistance (1 - e) /
(e A) between Eb and J. Between surfaces Q12 = A1 F12 (J1 - J2), a resistance 1 / (A1 F12).
Parallel plates of equal area with F = 1: the series of `e1`, `e2` is 1/e1 + 1/e2 - 1 per
area. Each adiabatic shield of emissivity `e_shield` adds two surface resistances (1 -
`e_s`)/`e_s` each and one space resistance 1, in total 2 (1 - `e_s`) / `e_s` + 1 = 2 / `e_s` - 1.
With `shields` shields F = 1 / (1/e1 + 1/e2 - 1 + shields (2 / `e_shield` - 1)).

### Errors
[`Error::InvalidInput`]: emissivities outside (0,1], in argument order, even with zero shields.
Returns [`Error::NoValue`] if arithmetic is nonfinite.

## gray_enclosure_heat_flows

`pub fn gray_enclosure_heat_flows<T: Float>( n: usize, f: &[T], area: &[T], emissivity: &[T], eb: &[T], work: &mut [T], q: &mut [T], ) -> Result<(), Error>`
Kind: derived. No outside source: a definition or a derivation in this section.

Net outward heat flows of an n-surface gray diffuse enclosure.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `n >= 1`; `f` finite in `[0, 1]` (dimensionless), `area` finite and > 0 (area unit A), `emissivity` in `(0, 1]`, `eb` finite and >= 0 (power per area, unit E). Each `q` is a heat flow in units of E times A.

Derivation: Start: a gray diffuse surface has the radiosity J = e Eb + (1 - e) G, G the
irradiation, and the net flow Q = A (J - G) = (Eb - J) e A / (1 - e), a resistance (1 - e) /
(e A) between Eb and J. Between surfaces Q12 = A1 F12 (J1 - J2), a resistance 1 / (A1 F12).
For an enclosure of `n` surfaces, balance of the radiosity: `J_i` = `e_i` `Eb_i` + (1 - `e_i`)
`sum_j` `F_ij` `J_j`, that is `J_i` - (1 - `e_i`) `sum_j` `F_ij` `J_j` = `e_i` `Eb_i`, a
linear system. Its matrix has the diagonal 1 - (1 - `e_i`) `F_ii` and the off-diagonal sum of
absolute values (1 - `e_i`)(1 - `F_ii`) at most, so for `e_i` > 0 the diagonal dominates and
the system has one solution. The net flow is `Q_i` = `A_i` (`J_i` - `sum_j` `F_ij` `J_j`) =
`A_i` `sum_j` `F_ij` (`J_i` - `J_j`), since the rows of F sum to 1.

### Errors
[`Error::InvalidInput`] names `n` (>=1), `f`, `area`, `emissivity`, `eb`, `work`,
`q`, checked in that order. Slice sizes must match; sizes must fit usize.
[`Error::NoValue`] indicates a zero pivot or nonfinite arithmetic or heat flow.
