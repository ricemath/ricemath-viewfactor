# Methods of the functions of `cones`

Written by `tools/bibliography_methods.py --write` from the doc comments of `src/cones.rs`.

## cone_lateral_to_base

`pub fn cone_lateral_to_base<T: Float>(half_angle: T) -> Result<T, Error>`

View factor from the lateral surface of a closed right circular cone to its base disk.

`F = sin(alpha)`, `alpha` the half angle at the apex, in radians. The base area is `pi r^2`
and the lateral area is `pi r s` with slant `s = r / sin(alpha)`; the base sees the
lateral surface with factor 1, and reciprocity gives the ratio of areas, `sin(alpha)`.

Domain: `0 < half_angle < pi/2`. Result: dimensionless. Citation: textbook closed form
(reciprocity and summation), locator `missing`; read `none`.

### Errors

[`Error::InvalidInput`] for `half_angle` not finite, not above 0, or not below `pi/2`.

Kind: derived. No outside source: a definition or a derivation in this section.

## cone_lateral_to_lateral

`pub fn cone_lateral_to_lateral<T: Float>(half_angle: T) -> Result<T, Error>`

View factor from the lateral surface of a closed right circular cone to itself.

`F = 1 - sin(alpha)` by the summation rule. Domain, units and errors as for
[`cone_lateral_to_base`].

### Errors

[`Error::InvalidInput`] for an input outside the domain; [`Error::NoValue`] for a nonfinite result.

Kind: derived. No outside source: a definition or a derivation in this section.

## frustum_end_to_lateral

`pub fn frustum_end_to_lateral<T: Float>(r_end: T, r_other: T, h: T) -> Result<T, Error>`

View factor from an end disk of a conical frustum to its lateral surface.

The frustum has end radii `r_end` (the source disk) and `r_other`, axial height `h`.
`F = 1 - F(disk to disk)` with the coaxial disk factor [`coaxial_disks`].

Domain: the three lengths finite and > 0, in one unit. Result: dimensionless.
Citation: textbook enclosure algebra, locator `missing`; read `none`.

### Errors

[`Error::InvalidInput`] naming `r_end`, `r_other` or `h` (checked in this order);
[`Error::NoValue`] for a nonfinite result.

Kind: derived. No outside source: a definition or a derivation in this section. Note: The derivation starts from reciprocity, the summation rule and `coaxial_disks`; `coaxial_disks` is itself in the gap list.

## frustum_lateral_to_end

`pub fn frustum_lateral_to_end<T: Float>(r_end: T, r_other: T, h: T) -> Result<T, Error>`

View factor from the lateral surface of a conical frustum to one of its end disks.

By reciprocity `F = r_end^2 F(end to lateral) / ((r_end + r_other) s)`, with slant
`s = sqrt(h^2 + (r_end - r_other)^2)`. Domain, units and errors as for
[`frustum_end_to_lateral`].

### Errors

[`Error::InvalidInput`] for an input outside the domain; [`Error::NoValue`] for a nonfinite result.

Kind: derived. No outside source: a definition or a derivation in this section. Note: The derivation starts from reciprocity, the summation rule and `coaxial_disks`; `coaxial_disks` is itself in the gap list.

## frustum_lateral_to_lateral

`pub fn frustum_lateral_to_lateral<T: Float>(r1: T, r2: T, h: T) -> Result<T, Error>`

View factor from the lateral surface of a conical frustum to itself.

`F = 1 - F(lateral to end 1) - F(lateral to end 2)` (summation rule). Domain, units and
errors as for [`frustum_end_to_lateral`] (`r1`, `r2` in place of `r_end`, `r_other`).

### Errors

[`Error::InvalidInput`] for an input outside the domain; [`Error::NoValue`] for a nonfinite result.

Kind: derived. No outside source: a definition or a derivation in this section. Note: The derivation starts from reciprocity, the summation rule and `coaxial_disks`; `coaxial_disks` is itself in the gap list.
