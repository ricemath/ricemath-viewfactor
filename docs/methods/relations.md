# Methods of the functions of `relations`

Written by `tools/bibliography_methods.py --write` from the doc comments of `src/relations.rs`.

## reciprocity

`pub fn reciprocity<T: Float>(f12: T, a1: T, a2: T) -> Result<T, Error>`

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

Kind: definition. No outside source: a definition or a derivation in this section.

## summation_remainder

`pub fn summation_remainder<T: Float>(known: &[T]) -> Result<T, Error>`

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

Kind: definition. No outside source: a definition or a derivation in this section.

## two_surface_exchange

`pub fn two_surface_exchange<T: Float>(e1: T, e2: T, a1: T, a2: T, f12: T) -> Result<T, Error>`

Gray diffuse two-surface enclosure exchange factor, normalized to area `a1`.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `e1`, `e2`, `f12` in `(0, 1]` (dimensionless); `a1`, `a2` finite and > 0 in one area unit. The result is a dimensionless exchange factor.

### Errors
[`Error::InvalidInput`]: e1, e2, f12 outside (0,1] or areas not positive finite; argument order.
Returns [`Error::NoValue`] if `F21 = f12 * (a1/a2) > 1` or arithmetic is nonfinite.

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors).

## reradiating_exchange

`pub fn reradiating_exchange<T: Float>(e1: T, e2: T, a1: T, a2: T, f12: T) -> Result<T, Error>`

Exchange between two gray diffuse surfaces with a third, adiabatic surface.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `e1`, `e2`, `f12` in `(0, 1]` (dimensionless); `a1`, `a2` finite and > 0 in one area unit. The result is a dimensionless exchange factor.

### Errors
[`Error::InvalidInput`]: e1, e2, f12 outside (0,1] or areas not positive finite; argument order.
Returns [`Error::NoValue`] if `F21 > 1` or arithmetic is nonfinite.

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors).

## shielded_plates_exchange

`pub fn shielded_plates_exchange<T: Float>( e1: T, e2: T, e_shield: T, shields: u32, ) -> Result<T, Error>`

Exchange factor for infinite parallel gray plates with `shields` identical shields.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `e1`, `e2`, `e_shield` in `(0, 1]` (dimensionless); `shields` is a count. The result is a dimensionless exchange factor.

### Errors
[`Error::InvalidInput`]: emissivities outside (0,1], in argument order, even with zero shields.
Returns [`Error::NoValue`] if arithmetic is nonfinite.

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors).

## gray_enclosure_heat_flows

`pub fn gray_enclosure_heat_flows<T: Float>( n: usize, f: &[T], area: &[T], emissivity: &[T], eb: &[T], work: &mut [T], q: &mut [T], ) -> Result<(), Error>`

Net outward heat flows of an n-surface gray diffuse enclosure.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `n >= 1`; `f` finite in `[0, 1]` (dimensionless), `area` finite and > 0 (area unit A), `emissivity` in `(0, 1]`, `eb` finite and >= 0 (power per area, unit E). Each `q` is a heat flow in units of E times A.

### Errors
[`Error::InvalidInput`] names `n` (>=1), `f`, `area`, `emissivity`, `eb`, `work`,
`q`, checked in that order. Slice sizes must match; sizes must fit usize.
[`Error::NoValue`] indicates a zero pivot or nonfinite arithmetic or heat flow.

Kind: textbook. Sources: Thermal Radiation Heat Transfer (algorithm, locator missing, not read by the authors).
