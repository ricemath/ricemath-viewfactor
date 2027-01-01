# Math::RiceMath::Viewfactor

This module calculates radiation view factors and gray-body exchange for common shapes.
It calls a native C library through FFI::Platypus.

## Install

Install with `cpanm Math::RiceMath::Viewfactor`. If the registry does not have this version, build it from the source using the steps in
[docs/perl.md](https://github.com/ricemath/ricemath-viewfactor/blob/HEAD/docs/perl.md#install).
Set `RICEMATH_VIEWFACTOR_LIB` to the path of the C library file.

## Example

```perl
use strict;
use warnings;
use Math::RiceMath::Viewfactor qw(coaxial_disks);

print coaxial_disks( 1.0, 1.0, 1.0 ), "\n";
```

See [docs/perl.md](https://github.com/ricemath/ricemath-viewfactor/blob/HEAD/docs/perl.md).

License: MIT OR Apache-2.0.

## Polygon view factors

`polygon_view_factor(\@a, \@b, \@work, $flat_tol, $rel_tol, $max_depth, $max_leaves)`
and `polygon_view_factor_f32` accept packed `x, y, z` coordinate arrays in one
length unit. `work` needs at least `@a + @b + 6` numbers and is scratch space.
The return value is an array reference: `f_ab`, `f_ba`, `area_a`, `area_b`,
`error_estimate`. Areas use squared length units. Errors use the usual exception
classes. Integration controls are plain numbers; depth and leaf limits fit uint32.
