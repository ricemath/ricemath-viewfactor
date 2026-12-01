# ricemath-viewfactor

Radiation view factors (configuration factors) in Rust for `f32` and `f64`: the closed forms of the
standard configurations (two rectangles parallel or perpendicular, parallel rectangles in any
position, coaxial disks and a disk to an annulus, the closed cylinder, a sphere to a disk and to a
rectangle, concentric spheres and cylinders, 2D strips and tubes with Hottel's crossed strings, a
differential element to a rectangle, a disk and a sphere), and the relations reciprocity and the
summation rule. `no_std`, no allocation, no unsafe code, results bit-identical on every platform
(all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, the relations, the two rectangle pairs, the oracle
fixtures of every planned function and the gate. The SkyBuild factory writes the other functions
row by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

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

The release row fills this table (function, configuration, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
