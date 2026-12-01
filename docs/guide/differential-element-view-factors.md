# Compute differential element view factors

Compute dimensionless radiation view factors (configuration factors, shape factors) from a differential
plane element to a rectangle, coaxial disk or sphere with the `element_to_*` closed forms.

## Example: compute element-to-surface view factors

```rust
use ricemath_viewfactor::{
    Error, element_to_coaxial_disk, element_to_parallel_rectangle,
    element_to_perpendicular_rectangle, element_to_sphere,
};

// One consistent length unit, here metres. The element normal passes through a corner.
let parallel = element_to_parallel_rectangle(1.0_f64, 1.0, 1.0).unwrap();
let perpendicular = element_to_perpendicular_rectangle(1.0_f64, 1.0, 1.0).unwrap();
assert!(parallel > 0.0 && parallel < 1.0);
assert!(perpendicular > 0.0 && perpendicular < 1.0);
// Disk radius equals axial distance: R^2 / (1 + R^2) = 1/2.
assert_eq!(element_to_coaxial_disk(1.0_f64, 1.0), Ok(0.5));
// Sphere radius 1 m, centre 2 m along the normal: (r / d)^2 = 1/4.
assert_eq!(element_to_sphere(1.0_f64, 2.0), Ok(0.25));
// Touching the element is outside the sphere function's domain.
assert!(matches!(
    element_to_sphere(1.0_f64, 1.0),
    Err(Error::InvalidInput { .. })
));
assert!(matches!(
    element_to_coaxial_disk(f64::NAN, 1.0),
    Err(Error::InvalidInput { name: "r", .. })
));
```

## Inputs

All lengths use one unit L, such as metres. Choose `f32` or `f64` with an input suffix.

| Function | Names and geometry | Unit | Valid range | Outside the range |
|---|---|---|---|---|
| `element_to_parallel_rectangle` | `a`, `b` sides; `c` plane separation; normal through a corner | L | finite, > 0 | `InvalidInput` |
| `element_to_perpendicular_rectangle` | `a`, `b` extents; `c` distance to plane y = c | L | finite, > 0 | `InvalidInput` |
| `element_to_coaxial_disk` | `r` radius; `h` axial distance to disk plane | L | finite, > 0 | `InvalidInput` |
| `element_to_sphere` | `r` radius; `d` centre distance along the normal | L | finite, > 0; d > r | `InvalidInput` |

## Errors

- `Error::InvalidInput { name, reason }`: an input is nonfinite or outside the stated domain. Checks run in argument order.
- `Error::NoValue { reason }`: input ratios or intermediate arithmetic produce a nonfinite result.

## Accuracy

The [validation report](../validation-report.json) gives these worst errors in units of `eps * scale`.
The fixture bound is `|y - o| <= 16 * eps * scale`. These are measured fixture results, not a universal relative-error bound.

| Function | f64 | f32 |
|---|---|---|
| `element_to_parallel_rectangle` | 1.756 | 1.162 |
| `element_to_perpendicular_rectangle` | 1.831 | 1.562 |
| `element_to_coaxial_disk` | 0.760 | 0.745 |
| `element_to_sphere` | 0.681 | 0.344 |

## Pitfalls

- These functions use a differential source. Use the finite rectangle or disk functions to average over a finite source.
- For the parallel rectangle, the normal meets a corner, not the centre.
- For the perpendicular rectangle, the element is at the origin with normal +z. The target is at y = c, with x in [0, a] and z in [0, b].
- Use sphere centre distance, not surface gap. The sphere centre must lie on the element normal.

## Related

- [Rectangle view factors](rectangle-view-factors.md), [Disk and cylinder view factors](disk-and-cylinder-view-factors.md)
- [Sphere view factors](sphere-view-factors.md)
- [Choose a guide](index.md), [Function index](../../README.md)
