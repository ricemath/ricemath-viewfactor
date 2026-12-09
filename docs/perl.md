# Perl binding

## Status

`Math::RiceMath::Viewfactor` version 0.1.1 is in `perl/`. It is not on CPAN.
The distribution is licensed MIT OR Apache-2.0. Build and use a local checkout;
the distribution tarball contains Perl sources and requires a separately built C library.

## Why this route

FFI::Platypus calls the shared [C library](c-api.md) from Perl. The binding contains
no view-factor formulas: calculations run in the Rust core through the C interface.
FFI::Platypus 2.00 or newer is the only runtime dependency outside the Perl core.
The tests use Test2::V0. Each call has its own error-detail record.

## Setup

Use Perl 5.20 or newer and install FFI::Platypus 2.00 or newer with your usual
Perl package manager. Install Test2::V0 to run tests; perlcritic and perltidy
provide the optional lint checks. A Rust toolchain and the locked dependencies
must be available to build the C library.

From the repository root on Linux:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-viewfactor-capi
export RICEMATH_VIEWFACTOR_LIB="$PWD/target/release/libricemath_viewfactor_capi.so"
perl -Iperl/lib perl/examples/example.pl
```

On macOS, use `target/release/libricemath_viewfactor_capi.dylib` instead.
Set `RICEMATH_VIEWFACTOR_LIB` to an absolute shared-library path **before** loading
the module. Without an override, the loader looks for the release library relative
to the source tree; installed distributions should set the override explicitly.
An invalid override raises `Math::RiceMath::Viewfactor::Error::LibraryNotFound`
and reports both the selected path and the repository default.

To install the Perl sources locally, run `perl Makefile.PL`, `make`, and
`make install` inside `perl/`, using your usual local install prefix if needed.
These commands do not build or bundle the C library.

## API

Functions are optional exports from `Math::RiceMath::Viewfactor`; nothing is
exported by default. Import names with `use Math::RiceMath::Viewfactor qw(...)`
or call fully qualified names. The table names every optional export. In each
row the second name has the same arguments and result shape as the first.
Unsuffixed functions compute in `f64`; `_f32` functions round inputs to `f32`,
compute in `f32`, then return the result as a Perl number. Successful scalar calls
return a number. Failure throws an exception.

Use one consistent length unit within a call. Areas use its square (or emitting
segment lengths for 2D geometries). Angles are in radians. View factors and
exchange coefficients are dimensionless. Lengths and areas must be positive
unless the geometry explicitly permits zero; signed coordinates and offsets are
allowed. See the [geometry guide](guide/index.md) and C API for geometry details.
`r_inner` must be below `r_outer`; `r_inner = 0` is allowed for annuli.

Arguments below are positional. Array and record arguments use these shapes:

- `known`: an array reference of known view factors; `[]` is valid and returns one.
- `r1`, `r2` in rectangle-offset calls: hash references with `x0`, `x1`, `y0`, `y1`.
  Each rectangle needs finite coordinates, `x0 < x1` and `y0 < y1`.
- `p0`, `p1`, `p2`: array references of exactly three coordinates each, relative
  to the sphere center, for `sphere_to_triangle`.
- `shields`: a nonnegative integer no larger than 4,294,967,295.
- `n`: a positive integer for the enclosure solver. `f` is a row-major
  `n*n` view-factor array; `area`, `emissivity`, `eb`, and `q` have `n` entries.
  `work` has at least `n*(n+1)` entries. All six buffers are array references.
  The solver returns `undef` on success and changes caller-owned `work` and `q`
  in place; `q` contains heat flows in the units implied by area and the blackbody
  powers `eb`. These output buffers may be partly changed on arithmetic failure.
  Input arrays are copied for conversion. Emissivities are in `(0, 1]`; `eb`
  values must be finite and nonnegative. Each row of `f` must sum to one within
  `2^-10`; callers must supply reciprocal view factors.

| Functions (f64 / f32) | Arguments in order | Result on success |
|---|---|---|
| `cylinder_end_to_end` / `cylinder_end_to_end_f32` | `r, h` | End-to-opposite-end view factor |
| `cylinder_end_to_side` / `cylinder_end_to_side_f32` | `r, h` | End-to-side view factor |
| `cylinder_side_to_end` / `cylinder_side_to_end_f32` | `r, h` | Side-to-one-end view factor |
| `cylinder_side_to_self` / `cylinder_side_to_self_f32` | `r, h` | Side-to-itself view factor |
| `coaxial_cylinders_outer_to_inner` / `coaxial_cylinders_outer_to_inner_f32` | `r_inner, r_outer, l` | Outer-side-to-inner-side view factor |
| `coaxial_cylinders_inner_to_outer` / `coaxial_cylinders_inner_to_outer_f32` | `r_inner, r_outer, l` | Inner-side-to-outer-side view factor |
| `coaxial_cylinders_outer_to_self` / `coaxial_cylinders_outer_to_self_f32` | `r_inner, r_outer, l` | Outer-side-to-itself view factor |
| `coaxial_cylinders_outer_to_end` / `coaxial_cylinders_outer_to_end_f32` | `r_inner, r_outer, l` | Outer-side-to-one-end view factor |
| `coaxial_disks` / `coaxial_disks_f32` | `r1, r2, h` | View factor F12 |
| `disk_to_coaxial_annulus` / `disk_to_coaxial_annulus_f32` | `r1, r_inner, r_outer, h` | View factor F12 |
| `annulus_to_coaxial_disk` / `annulus_to_coaxial_disk_f32` | `r_inner, r_outer, r2, h` | View factor F12 |
| `annulus_to_coaxial_annulus` / `annulus_to_coaxial_annulus_f32` | `r1_inner, r1_outer, r2_inner, r2_outer, h` | View factor F12 |
| `element_to_parallel_rectangle` / `element_to_parallel_rectangle_f32` | `a, b, c` | View factor F12 |
| `element_to_perpendicular_rectangle` / `element_to_perpendicular_rectangle_f32` | `a, b, c` | View factor F12 |
| `element_to_coaxial_disk` / `element_to_coaxial_disk_f32` | `r, h` | View factor F12 |
| `element_to_sphere` / `element_to_sphere_f32` | `r, d` | View factor F12 |
| `element_to_parallel_rectangle_offset` / `element_to_parallel_rectangle_offset_f32` | `x0, x1, y0, y1, c` | View factor F12 |
| `element_to_perpendicular_rectangle_offset` / `element_to_perpendicular_rectangle_offset_f32` | `d, y0, y1, z0, z1` | View factor F12 |
| `element_to_parallel_disk_offset` / `element_to_parallel_disk_offset_f32` | `r, h, e` | View factor F12 |
| `element_to_parallel_annulus_offset` / `element_to_parallel_annulus_offset_f32` | `r_inner, r_outer, h, e` | View factor F12 |
| `parallel_rectangles_offset` / `parallel_rectangles_offset_f32` | `r1, r2, z` | View factor F12 |
| `perpendicular_rectangles_offset` / `perpendicular_rectangles_offset_f32` | `r1, r2` | View factor F12 |
| `parallel_rectangles` / `parallel_rectangles_f32` | `a, b, c` | View factor F12 |
| `perpendicular_rectangles` / `perpendicular_rectangles_f32` | `w, h, l` | View factor F12 |
| `reciprocity` / `reciprocity_f32` | `f12, a1, a2` | Reverse view factor F21 |
| `summation_remainder` / `summation_remainder_f32` | `known` | Remaining view factor |
| `two_surface_exchange` / `two_surface_exchange_f32` | `e1, e2, a1, a2, f12` | Exchange coefficient |
| `reradiating_exchange` / `reradiating_exchange_f32` | `e1, e2, a1, a2, f12` | Exchange coefficient |
| `shielded_plates_exchange` / `shielded_plates_exchange_f32` | `e1, e2, e_shield, shields` | Exchange coefficient |
| `gray_enclosure_heat_flows` / `gray_enclosure_heat_flows_f32` | `n, f, area, emissivity, eb, work, q` | `undef`; heat flows written to `q` |
| `sphere_to_coaxial_disk` / `sphere_to_coaxial_disk_f32` | `r, h` | View factor F12 |
| `sphere_to_rectangle_corner` / `sphere_to_rectangle_corner_f32` | `a, b, h` | View factor F12 |
| `concentric_spheres` / `concentric_spheres_f32` | `r_inner, r_outer` | Outer-to-inner view factor |
| `sphere_to_parallel_rectangle_offset` / `sphere_to_parallel_rectangle_offset_f32` | `x0, x1, y0, y1, h` | View factor F12 |
| `sphere_to_coaxial_annulus` / `sphere_to_coaxial_annulus_f32` | `r_inner, r_outer, h` | View factor F12 |
| `sphere_to_triangle` / `sphere_to_triangle_f32` | `p0, p1, p2` | View factor F12 |
| `crossed_strings` / `crossed_strings_f32` | `crossed, uncrossed, w1` | View factor F12 |
| `parallel_strips` / `parallel_strips_f32` | `w, h` | View factor F12 |
| `strips_common_edge` / `strips_common_edge_f32` | `w1, w2, angle` | View factor F12 |
| `parallel_strips_offset` / `parallel_strips_offset_f32` | `w1, w2, s, h` | View factor F12 |
| `parallel_cylinders` / `parallel_cylinders_f32` | `r, d` | View factor F12 |
| `concentric_cylinders` / `concentric_cylinders_f32` | `r_inner, r_outer` | Outer-to-inner view factor |
| `plane_to_tube_row` / `plane_to_tube_row_f32` | `d, s` | View factor F12 |
| `strip_to_cylinder` / `strip_to_cylinder_f32` | `r, b1, b2, c` | View factor F12 |
| `parallel_cylinders_unequal` / `parallel_cylinders_unequal_f32` | `r1, r2, d` | View factor F12 |

## Errors

Catch calls with `eval`, save `$@` immediately, and use `->isa` to check the
exception type, as the example does. Exceptions derived from
`Math::RiceMath::Viewfactor::Error` stringify to a readable message.
The C status determines the subclass: `InvalidInput`, `NoValue`, `NullPointer`,
`Panic`, or `UnknownError`. Each full class name starts with
`Math::RiceMath::Viewfactor::Error::`. `LibraryNotFound` is a loader error.

C errors provide `status`, `kind`, `kind_name`, `position`, `field` and `reason`
accessors. `position` is the zero-based **C argument** position, or `undef` when
absent; slice lengths in the C interface affect those positions. `field` preserves
the core argument name. Optional detail accessors `expected`, `found`, `index`,
`expected_value` and `found_value` return `undef` unless set by the C detail bits.
Loader errors supply a message rather than C detail fields.

`InvalidInput` means an argument violates its domain. `NoValue` means valid
individual arguments yield no computable result, such as a sum of known view
factors above one or overflowing intermediate arithmetic. Perl-side checks
for argument count, array references, triangle length and integer counts throw
plain messages before C is called. Preserve unexpected exceptions when handling
an expected subclass.

## Lint and tests

Run the full repository gate from the root:

```sh
nice -n 10 tools/gate.sh
```

Its Perl steps compile each `.pm`, `.t`, `.pl` and `Makefile.PL` with
`perl -Iperl/lib -c`, check module POD with `podchecker -warnings -warnings`, run
`perlcritic --profile perl/.perlcriticrc` at severity 3, and compare
`perltidy --profile=perl/.perltidyrc -st` output with each original file.
A lint exception must name a specific policy and a reason:
`## no critic (Policy::Name) -- reason`.

The prove step runs `prove -I perl/lib -r perl/t` after building the release C
library and generating native Rust results. It sets `RICEMATH_VIEWFACTOR_LIB`
and `RICEMATH_VIEWFACTOR_RESULTS` for fixture replay. The gate reports a skip
when an optional tool or the Perl test dependencies are unavailable.

`perl/t/20-docs.t` checks the API export names, exact example source, exit status,
and each output line below. `perl/t/21-dist.t` copies the distribution to a
system temporary directory, runs `perl Makefile.PL`, `make distcheck` and
`make dist`, and checks the tarball includes the example. Its temporary files
are cleaned up; it skips with a reason if `make` is missing. This packaging
check creates no build products inside the checkout and uploads nothing.

To run only these checks after building the C library:

```sh
prove -I perl/lib perl/t/20-docs.t perl/t/21-dist.t
```

## Example

Run [perl/examples/example.pl](../perl/examples/example.pl) from the repository
root with `perl -Iperl/lib perl/examples/example.pl`. It covers rectangle pairs,
reciprocity, f32 disks, a cylinder enclosure, a differential element and a typed
error. The script is reproduced exactly here:

```perl
package main;

use strict;
use warnings;

use Carp                       qw(croak);
use Math::RiceMath::Viewfactor qw(
    parallel_rectangles reciprocity coaxial_disks_f32
    cylinder_end_to_side element_to_sphere
);

my $opposite = parallel_rectangles( 1, 1, 1 );
printf "opposed squares: %.6f\n",      $opposite;
printf "reverse direction: %.6f\n",    reciprocity( $opposite, 1, 1 );
printf "disks f32: %.6f\n",            coaxial_disks_f32( 1, 1, 1 );
printf "cylinder end to side: %.6f\n", cylinder_end_to_side( 1, 2 );
printf "element to sphere: %.6f\n",    element_to_sphere( 1, 2 );

my $ok = eval { element_to_sphere( 1, 1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    croak $error if !ref $error || !$error->isa('Math::RiceMath::Viewfactor::Error::InvalidInput');
    printf "caught %s: %s: %s\n", $error->kind_name, $error->field, $error->reason;
}

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
opposed squares: 0.199825
reverse direction: 0.199825
disks f32: 0.381966
cylinder end to side: 0.828427
element to sphere: 0.250000
caught invalid_input: d: must be greater than r
```
