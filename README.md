# ricemath-viewfactor

Radiation view factors (configuration factors) in Rust for `f32` and `f64`: the closed forms of the
standard configurations (two rectangles parallel or perpendicular, parallel rectangles in any
position, coaxial disks and a disk to an annulus, the closed cylinder, a sphere to a disk and to a
rectangle, concentric spheres and cylinders, 2D strips and tubes with Hottel's crossed strings, a
differential element to a rectangle, a disk and a sphere), and the relations reciprocity and the
summation rule. `no_std`, no allocation, no unsafe code, results bit-identical on every platform
(all transcendental math through `libm`).

## Status: release 0.1 prepared, nothing published

Release 0.1 is prepared. All planned rows are done. Nothing is published; the crate has `publish = false`.

Every function is checked against an mpmath oracle at 70 digits, against a second independent
calculation (a numerical integral of the definition of the view factor at 30 digits), against scipy
quadrature in float64 where it applies, and by properties (reciprocity, the summation rule over an
enclosure, limits). Each tolerance is measured for the stated method, also where the catalogue forms
cancel (small or far surfaces).

```rust
use ricemath_viewfactor::{parallel_rectangles, perpendicular_rectangles, summation_remainder};

// The floor of a room 4 x 5, height 3: the ceiling and the four walls.
let ceiling = parallel_rectangles(4.0_f64, 5.0, 3.0).unwrap();
let long_walls = 2.0 * perpendicular_rectangles(4.0, 3.0, 5.0).unwrap();
let short_walls = 2.0 * perpendicular_rectangles(5.0, 3.0, 4.0).unwrap();
let rest = summation_remainder(&[ceiling, long_walls, short_walls]).unwrap();
assert!(rest < 1e-14);
```

The crate is unit-neutral: give all lengths of one call in one unit; a view factor depends only on
their ratios. Angles are in radians.

## Functions

| Function | Configuration | Worst agreement (fixture bounds) |
|---|---|---:|
| `reciprocity` | F21 from F12 and surface areas | 0.596 |
| `summation_remainder` | last view factor of an enclosure | 0.362 |
| `parallel_rectangles` | equal opposed parallel rectangles | 1.823 |
| `perpendicular_rectangles` | rectangles with common edge in perpendicular planes | 1.682 |
| `coaxial_disks` | coaxial parallel disks | 1.189 |
| `disk_to_coaxial_annulus` | disk to coaxial annulus | 0.941 |
| `cylinder_end_to_end` | closed cylinder, end to end | 1.115 |
| `cylinder_end_to_side` | closed cylinder, end to side | 1.307 |
| `cylinder_side_to_end` | closed cylinder, side to end | 1.563 |
| `cylinder_side_to_self` | closed cylinder, side to itself | 1.010 |
| `sphere_to_coaxial_disk` | sphere to coaxial disk | 1.419 |
| `sphere_to_rectangle_corner` | sphere to rectangle, center over corner | 1.227 |
| `concentric_spheres` | concentric spheres | 0.681 |
| `crossed_strings` | Hottel's crossed strings | 0.105 |
| `parallel_strips` | equal opposed infinite strips | 0.809 |
| `strips_common_edge` | infinite strips with common edge at angle | 1.435 |
| `parallel_strips_offset` | parallel infinite strips with offset | 0.999 |
| `parallel_cylinders` | two equal parallel infinite cylinders | 1.649 |
| `concentric_cylinders` | concentric infinite cylinders | 0.083 |
| `plane_to_tube_row` | plane to one pitch of a tube row | 0.914 |
| `strip_to_cylinder` | strip to parallel infinite cylinder | 1.111 |
| `element_to_parallel_rectangle` | element to parallel rectangle, normal through corner | 1.756 |
| `element_to_perpendicular_rectangle` | element to perpendicular rectangle | 1.831 |
| `element_to_coaxial_disk` | element to coaxial disk | 0.760 |
| `element_to_sphere` | element to sphere | 0.681 |
| `parallel_rectangles_offset` | parallel rectangles in any position with parallel edges | 0.490 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.

## Release owner checklist

Release 0.1 is prepared; nothing is published. Before first publish, review MIT and Apache-2.0 licence terms. Check Howell catalogue terms if citation will name it as read; it was not read for this release. Review `PROVENANCE.md` and `CITAT <<cut 162 chars by kit>>

Open points from `PLAN.md`: closed forms lack printed-catalogue comparison; route X covers 7 of 26 functions; MSRV 1.85 lacks a 1.85 toolchain run; CI is absent; speed is unmeasured. Adjustments 1 to 5: Monte Carlo and network solver deferr <<cut 222 chars by kit>>

Gate result for the release head: `tools/gate.sh` ended with `GATE GREEN`.

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 334 bytes)
