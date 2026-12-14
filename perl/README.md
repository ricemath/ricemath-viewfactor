# Math::RiceMath::Viewfactor

This module calculates radiation view factors and gray-body exchange for common shapes.
It calls a native C library through FFI::Platypus.

## Install

    cpanm Math::RiceMath::Viewfactor

The module needs the native library. Download a prebuilt archive from
https://github.com/ricemath/ricemath-viewfactor/releases.
Set `RICEMATH_VIEWFACTOR_LIB` to the path of the library file.

## Example

```perl
use strict;
use warnings;
use Math::RiceMath::Viewfactor qw(coaxial_disks);

print coaxial_disks( 1.0, 1.0, 1.0 ), "\n";
```

See [docs/perl.md](https://github.com/ricemath/ricemath-viewfactor/blob/HEAD/docs/perl.md).

License: MIT OR Apache-2.0.
