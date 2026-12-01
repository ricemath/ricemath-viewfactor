# Compute sphere view factors

Use `sphere_to_coaxial_disk`, `sphere_to_rectangle_corner` and `concentric_spheres` to get the radiation
view factor from a sphere to a disk or rectangle, or between concentric spheres. Results are dimensionless.

## Example: sphere to a disk, and concentric spheres

```rust
use ricemath_viewfactor::{
    Error, concentric_spheres, sphere_to_coaxial_disk, sphere_to_rectangle_corner,
};

// Disk of radius 1 m, sphere centre 1 m from the disk plane.
let disk = sphere_to_coaxial_disk(1.0_f64, 1.0).unwrap();
// Rectangle 1 m x 1 m, centre 1 m from the plane, over one corner.
let rect = sphere_to_rectangle_corner(1.0_f64, 1.0, 1.0).unwrap();
// Outer sphere to inner sphere: (r_inner / r_outer)^2.
let shell = concentric_spheres(1.0_f64, 2.0).unwrap();
println!("disk {disk}, rectangle {rect}, shell {shell}");
assert!(disk > 0.0 && disk < 0.5);
assert!(rect > 0.0 && rect < 0.25);
assert!((shell - 0.25).abs() < 1e-12);
assert!(matches!(
    concentric_spheres(2.0_f64, 1.0),
    Err(Error::InvalidInput { .. })
));
```

## Inputs

| Function | Name | Unit | Valid range | Outside the range |
|---|---|---|---|---|
| `sphere_to_coaxial_disk` | `r` disk radius; `h` centre-to-plane distance | L | finite, > 0 | `InvalidInput` |
| `sphere_to_rectangle_corner` | `a`, `b` sides; `h` | L | finite, > 0 | `InvalidInput` |
| `concentric_spheres` | `r_inner`, `r_outer` | L | finite, > 0, `r_outer` > `r_inner` | `InvalidInput` |

## Errors

- `Error::InvalidInput { name, reason }`: checks run in argument order.
- `Error::NoValue { reason }`: only if intermediate arithmetic overflows the float type.

## Accuracy

Worst error in units of `eps * scale` from `docs/validation-report.json` (fixture k = 16):

| Function | f64 | f32 |
|---|---|---|
| `sphere_to_coaxial_disk` | 0.745 | 1.419 |
| `sphere_to_rectangle_corner` | 1.227 | 0.998 |
| `concentric_spheres` | 0.681 | 0.344 |

## Pitfalls

- The sphere radius is not an input to the sphere-to-surface functions. You must make sure the sphere does not cut the plane of the disk or rectangle.
- `h` is the distance from the sphere centre to the plane, not the gap to the surface.
- `concentric_spheres` returns outer to inner. Inner to outer is one.
- The rectangle function needs the sphere centre on the normal through a corner.

## Related

- [Differential element view factors](differential-element-view-factors.md)
- [Rectangle view factors](rectangle-view-factors.md)
- [Complete enclosure view factors](reciprocity-and-summation-rule.md)
- [Function index](../../README.md)
