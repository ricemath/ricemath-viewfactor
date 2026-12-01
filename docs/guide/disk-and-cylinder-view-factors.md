# Compute disk and cylinder enclosure view factors

Use `coaxial_disks`, `disk_to_coaxial_annulus` and the `cylinder_*` functions to get the radiation view
factor (configuration factor) between parallel coaxial disks, a disk and a ring, or the ends and side of a
closed right circular cylinder. Results are dimensionless.

## Example: cylinder ends and side

```rust
use ricemath_viewfactor::{
    Error, coaxial_disks, cylinder_end_to_end, cylinder_end_to_side, cylinder_side_to_self,
};

// Closed cylinder, radius 1 m, height 1 m.
let end_end = cylinder_end_to_end(1.0_f64, 1.0).unwrap();
let end_side = cylinder_end_to_side(1.0_f64, 1.0).unwrap();
let side_self = cylinder_side_to_self(1.0_f64, 1.0).unwrap();
println!("end-end {end_end}, end-side {end_side}, side-self {side_self}");
// Summation rule for one end: the two parts add to one.
assert!((end_end + end_side - 1.0).abs() < 1e-12);
// Equal coaxial disks with r = h are the same geometry as the cylinder ends.
let disks = coaxial_disks(1.0_f64, 1.0, 1.0).unwrap();
assert!((disks - end_end).abs() < 1e-12);
assert!(side_self > 0.0 && side_self < 1.0);
assert!(matches!(
    cylinder_end_to_end(-1.0_f64, 1.0),
    Err(Error::InvalidInput { name: "r", .. })
));
```

## Inputs

| Function | Name | Unit | Valid range | Outside the range |
|---|---|---|---|---|
| `coaxial_disks` | `r1`, `r2` radii; `h` separation | L | finite, > 0 | `InvalidInput` |
| `disk_to_coaxial_annulus` | `r1`; `r_inner`; `r_outer`; `h` | L | `r_inner` >= 0, others > 0, `r_outer` > `r_inner` | `InvalidInput` |
| `cylinder_end_to_end`, `cylinder_end_to_side`, `cylinder_side_to_end`, `cylinder_side_to_self` | `r` radius, `h` height | L | finite, > 0 | `InvalidInput` |

## Errors

- `Error::InvalidInput { name, reason }`: checks run in argument order.
- `Error::NoValue { reason }`: only if intermediate arithmetic overflows the float type.

## Accuracy

Worst error in units of `eps * scale` from `docs/validation-report.json` (fixture k = 16):

| Function | f64 | f32 |
|---|---|---|
| `coaxial_disks` | 1.110 | 1.189 |
| `disk_to_coaxial_annulus` | 0.941 | 0.458 |
| `cylinder_end_to_end` | 0.944 | 1.115 |
| `cylinder_end_to_side` | 1.000 | 1.307 |
| `cylinder_side_to_end` | 1.563 | 1.242 |
| `cylinder_side_to_self` | 1.010 | 0.347 |

## Pitfalls

- Use radius, not diameter. Height `h` is the distance between the end disks.
- Side-to-end is for one end; the side summation is 2 F(side to end) + F(side to self) = 1.
- The annulus inner radius may be zero (then it is the disk); it must be less than `r_outer`.
- One length unit for all arguments; the crate does not convert.

## Related

- [Rectangle view factors](rectangle-view-factors.md), [Sphere view factors](sphere-view-factors.md)
- [Complete enclosure view factors](reciprocity-and-summation-rule.md)
- [Function index](../../README.md)
