# Compute strip and tube view factors with crossed strings

Use `parallel_strips`, `strips_common_edge`, `parallel_strips_offset`, `crossed_strings` and the tube
functions to get 2D (infinitely long) radiation view factors. `crossed_strings` is Hottel's crossed-strings
rule (Hottel and Sarofim, *Radiative Transfer*). Results are dimensionless.

## Example: strips and cylinders

```rust
use ricemath_viewfactor::{Error, parallel_cylinders, parallel_strips, strips_common_edge};

// Equal strips 1 m wide, 1 m apart: sqrt(1 + H^2) - H with H = h / w.
let strips = parallel_strips(1.0_f64, 1.0).unwrap();
assert!((strips - (2.0_f64.sqrt() - 1.0)).abs() < 1e-12);
// Two strips of width 1 m sharing an edge, angle in radians (pi / 2).
let edge = strips_common_edge(1.0_f64, 1.0, core::f64::consts::FRAC_PI_2).unwrap();
// Equal cylinders of radius 0.1 m, axes 0.5 m apart.
let tubes = parallel_cylinders(0.1_f64, 0.5).unwrap();
println!("strips {strips}, edge {edge}, tubes {tubes}");
assert!(edge > 0.0 && edge < 1.0 && tubes > 0.0 && tubes < 1.0);
// An angle of zero is outside (0, pi).
assert!(matches!(
    strips_common_edge(1.0_f64, 1.0, 0.0),
    Err(Error::InvalidInput { .. })
));
```

## Inputs

| Function | Name | Unit | Valid range | Outside the range |
|---|---|---|---|---|
| `parallel_strips` | `w` width, `h` separation | L | finite, > 0 | `InvalidInput` |
| `strips_common_edge` | `w1`, `w2`; `angle` | L; rad | > 0; 0 < angle < pi | `InvalidInput` |
| `parallel_strips_offset` | `w1`, `w2`, `h`; offset `s` | L | > 0; `s` finite, may be negative | `InvalidInput` |
| `crossed_strings` | `crossed`, `uncrossed` sums; `w1` | L | `w1` > 0 | `InvalidInput`; result outside [0, 1] gives `NoValue` |
| `parallel_cylinders` | `r`, axis distance `d` | L | `d` >= 2 `r` | `InvalidInput` |

## Errors

- `Error::InvalidInput { name, reason }`: checks run in argument order.
- `Error::NoValue { reason }`: a crossed-strings result outside [0, 1].

## Accuracy

Worst error in units of `eps * scale` from `docs/validation-report.json` (fixture k = 16):

| Function | f64 | f32 |
|---|---|---|
| `parallel_strips` | 0.809 | 0.667 |
| `strips_common_edge` | 1.435 | 1.153 |
| `parallel_strips_offset` | 0.999 | 0.914 |
| `crossed_strings` | 0.000 | 0.105 |
| `parallel_cylinders` | 0.978 | 1.649 |

## Pitfalls

- The angle is in radians, not degrees.
- Strips and cylinders are infinitely long; widths are per unit length.
- Touching cylinders (`d` = 2 `r`) are allowed; overlapping ones are an error.
- In `crossed_strings`, `w1` is the source width, and the result is (crossed - uncrossed) / (2 `w1`).

## Related

- [Rectangle view factors](rectangle-view-factors.md), [Differential element view factors](differential-element-view-factors.md)
- [Complete enclosure view factors](reciprocity-and-summation-rule.md)
- [Function index](../../README.md)
