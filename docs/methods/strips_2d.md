# Methods of the functions of `strips_2d`

Written by `tools/bibliography_methods.py --write` from the doc comments of `src/strips_2d.rs`.

## crossed_strings

`pub fn crossed_strings<T: Float>(crossed: T, uncrossed: T, w1: T) -> Result<T, Error>`

The view factor from Hottel's crossed-strings rule for a two-dimensional enclosure.
Use it for any long enclosure with flat sides.

`crossed` is the sum of the lengths of the two strings that join the ends of the two
surfaces and cross, `uncrossed` the sum of the two strings that do not cross, and
`w1` the width of surface 1. The three lengths are in one unit.


A result outside `[0, 1]` is not a view factor: the string lengths do not belong to
one pair of surfaces.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `crossed`, `uncrossed`, `w1` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors

[`Error::InvalidInput`] when `crossed`, `uncrossed` or `w1` is not finite and greater
than 0 (checked in this order, names `"crossed"`, `"uncrossed"`, `"w1"`).
[`Error::NoValue`] when `f` is outside `[0, 1]`, or extreme input magnitudes
produce a non-finite result.

### How it fits

[`parallel_strips_offset`] applies this rule to strips that you describe by size and
position. [`parallel_strips`] is the case of equal strips that face each other. Background:
[Hoyt C. Hottel](https://en.wikipedia.org/wiki/Hoyt_C._Hottel).

Kind: textbook. Sources: Radiative Transfer (algorithm, locator missing, not read by the authors); Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors).

## parallel_strips

`pub fn parallel_strips<T: Float>(w: T, h: T) -> Result<T, Error>`

The view factor between two equal, directly opposed strips of width `w` at the
distance `h` (infinitely long).
Use it for two long walls or plates of the same width.

With `H = h / w` the catalogue form is `sqrt(1 + H^2) - H`. The function evaluates
the same value without that cancellation. The two lengths are in one unit; only
their ratio counts.


Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `w`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors

[`Error::InvalidInput`] when `w` or `h` is not finite and greater than 0 (checked in
this order, names `"w"` and `"h"`). [`Error::NoValue`] if extreme input
magnitudes produce a non-finite result.

### How it fits

Use [`parallel_strips_offset`] for different widths or a sideways shift. Use
[`strips_common_edge`] for strips that meet at an angle. Background: [view
factor](https://en.wikipedia.org/wiki/View_factor).

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).

## strips_common_edge

`pub fn strips_common_edge<T: Float>(w1: T, w2: T, angle: T) -> Result<T, Error>`

The view factor from a strip of width `w1` to a strip of width `w2` that shares one
edge. `angle` is the angle between the strips, in radians.
Use it for two walls of a long duct or a roof.

The catalogue form is
`(w1 + w2 - sqrt(w1^2 + w2^2 - 2 w1 w2 cos angle)) / (2 w1)`.
The function evaluates the same value without that cancellation. The two widths are
in one unit; only their ratio and the angle count.


Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `w1`, `w2` finite and > 0 in one length unit; `angle` in radians, strictly between 0 and pi. The result is a dimensionless view factor.

### Errors

[`Error::InvalidInput`] when `w1` or `w2` is not finite and greater than 0 (names
`"w1"`, `"w2"`), or when `angle` is not finite and strictly between 0 and pi (name
`"angle"`). The checks run in that order. [`Error::NoValue`] if extreme width
ratios produce a non-finite result.

### How it fits

Use [`parallel_strips`] for strips that face each other. Use [`crossed_strings`] when you
know the string lengths of any 2D enclosure. Background: [view
factor](https://en.wikipedia.org/wiki/View_factor).

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).

## parallel_strips_offset

`pub fn parallel_strips_offset<T: Float>(w1: T, w2: T, s: T, h: T) -> Result<T, Error>`

The view factor from the strip `0 <= x <= w1` to the parallel strip
`s <= x <= s + w2` at the distance `h` (infinitely long).
Use it for any two parallel strips.

`s` is the offset of the start of the second strip and may be negative. The function
applies Hottel's crossed strings to the four distances between the ends. The lengths
are in one unit.


Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `w1`, `w2`, `h` finite and > 0, `s` finite (any sign); lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors

[`Error::InvalidInput`] when `w1` or `w2` is not finite and greater than 0 (names
`"w1"`, `"w2"`), when `s` is not finite (name `"s"`), or when `h` is not finite and
greater than 0 (name `"h"`). The checks run in that order. [`Error::NoValue`] if
extreme input magnitudes make the string-length calculation non-finite.

### How it fits

It applies the rule of [`crossed_strings`] to four distances. Use [`parallel_strips`] when
the strips are equal and face each other. Background: [Hoyt C.
Hottel](https://en.wikipedia.org/wiki/Hoyt_C._Hottel).

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).
