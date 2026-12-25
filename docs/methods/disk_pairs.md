# Methods of the functions of `disk_pairs`

Written by `tools/bibliography_methods.py --write` from the doc comments of `src/disk_pairs.rs`.

## coaxial_disks

`pub fn coaxial_disks<T: Float>(r1: T, r2: T, h: T) -> Result<T, Error>`

The view factor from a disk of radius `r1` to a coaxial parallel disk of radius `r2`.
Use it for two round plates in a furnace, or a lamp and a round target.

The disks are parallel, on one axis, at the distance `h`. With `R1 = r1 / h` and
`R2 = r2 / h`, the catalogue form is


That form cancels when `F` is small. The function evaluates the same value as
`2 R2^2 / (1 + R1^2 + R2^2 + sqrt(1 + (R1 - R2)^2) sqrt(1 + (R1 + R2)^2))`:
`S^2 - 4 (R2/R1)^2` factors into `((R1 - R2)^2 + 1) ((R1 + R2)^2 + 1) / R1^4`,
so a small target keeps its digits. The three lengths are in one unit; only their
ratios count. Reciprocity is `r1^2 F12 = r2^2 F21` (each area is `pi` times the
square of the radius).

`r1`, `r2` and `h` are each finite and greater than 0.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `r1`, `r2`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors

[`Error::InvalidInput`] when `r1`, `r2` or `h` is not finite and greater than 0 (checked
in this order). [`Error::NoValue`] when input ratios or intermediate arithmetic
produce a nonfinite result.

### How it fits

Use [`disk_to_coaxial_annulus`] when the target has a hole.
[`cylinder_end_to_end`](crate::cylinder_end_to_end) is the case of equal radii. Use
[`element_to_coaxial_disk`](crate::element_to_coaxial_disk) when the source is a small
patch. Background: [view factor](https://en.wikipedia.org/wiki/View_factor).

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).

## disk_to_coaxial_annulus

`pub fn disk_to_coaxial_annulus<T: Float>(r1: T, r_inner: T, r_outer: T, h: T) -> Result<T, Error>`

The view factor from a disk of radius `r1` to a coaxial parallel annulus.
Use it when the target has a hole in the middle.

The annulus is the ring `r_inner <= rho <= r_outer` in a plane parallel to the source
disk, on the same axis, at the distance `h`. It is the difference of two disks,
[`coaxial_disks`] from `r1` to `r_outer` minus [`coaxial_disks`] from `r1` to `r_inner`.
`r_inner = 0` is the full disk (the inner term is 0). A thin ring is a small difference
of two close values; its error is judged on the sum of those two terms.

The lengths are in one unit; only their ratios count.

`r1` and `h` are finite and greater than 0, `r_inner` is finite and at least 0, and
`r_outer` is finite, greater than 0, and greater than `r_inner`.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: `r1`, `h` finite and > 0, finite `0 <= r_inner < r_outer`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors

[`Error::InvalidInput`] when an input fails, checked in this order: `r1` finite and
greater than 0, `r_inner` finite and at least 0, `r_outer` finite and greater than 0,
`r_outer` greater than `r_inner`, `h` finite and greater than 0.
[`Error::NoValue`] when input ratios or intermediate arithmetic
produce a nonfinite result.

### How it fits

It calls the same maths as [`coaxial_disks`]. Use [`coaxial_disks`] directly when the target
has no hole. Background: [annulus](https://en.wikipedia.org/wiki/Annulus_%28mathematics%29).

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).

## annulus_to_coaxial_disk

`pub fn annulus_to_coaxial_disk<T: Float>(r_inner: T, r_outer: T, r2: T, h: T) -> Result<T, Error>`

View factor from a coaxial parallel annulus to a disk.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: finite `0 <= r_inner < r_outer`, `r2`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors
[`Error::InvalidInput`] names the first invalid argument; [`Error::NoValue`] means
arithmetic gave a nonfinite result. Arguments are checked in signature order.

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).

## annulus_to_coaxial_annulus

`pub fn annulus_to_coaxial_annulus<T: Float>( r1_inner: T, r1_outer: T, r2_inner: T, r2_outer: T, h: T, ) -> Result<T, Error>`

View factor between coaxial parallel annuli, using disk superposition and reciprocity.

Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
Domain and units: finite `0 <= r1_inner < r1_outer`, `0 <= r2_inner < r2_outer`, `h > 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.

### Errors
[`Error::InvalidInput`] names the first invalid argument in signature order.
[`Error::NoValue`] means intermediate arithmetic or the result is nonfinite.

Kind: textbook. Sources: Thermal Radiation Heat Transfer (formula, locator missing, not read by the authors); A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue) (formula, locator missing, not read by the authors).
