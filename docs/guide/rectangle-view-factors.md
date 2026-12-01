# Compute rectangle view factors

Use `parallel_rectangles` and `perpendicular_rectangles` to get the radiation view factor
(configuration factor, shape factor) F12 between two rectangles. The result is dimensionless.
Both are exact closed forms. For offset rectangles use `parallel_rectangles_offset`.

## Example: two opposed squares and two squares sharing an edge

```rust
use ricemath_viewfactor::{Error, parallel_rectangles, perpendicular_rectangles};

// Opposed 1 m x 1 m squares, 1 m apart. Inputs are lengths in one unit (here metres).
let opposed = parallel_rectangles(1.0_f64, 1.0, 1.0).unwrap();
// Two 1 m x 1 m squares in perpendicular planes with a common 1 m edge.
let corner = perpendicular_rectangles(1.0_f64, 1.0, 1.0).unwrap();
println!("opposed F12 = {opposed}, corner F12 = {corner}");
assert!(opposed > 0.15 && opposed < 0.25);
assert!(corner > 0.15 && corner < 0.25);
// A zero length is rejected, not returned as a number.
assert!(matches!(
    parallel_rectangles(0.0_f64, 1.0, 1.0),
    Err(Error::InvalidInput { name: "a", .. })
));
```

## Inputs

| Function | Name | Unit | Valid range | Outside the range |
|---|---|---|---|---|
| `parallel_rectangles` | `a`, `b` sides; `c` separation | L (one consistent unit) | finite, > 0 | `InvalidInput`, first bad argument |
| `perpendicular_rectangles` | `w` source width, `h` target width, `l` common edge | L | finite, > 0 | `InvalidInput`, first bad argument |

The spec states no validity range beyond this.

## Errors

- `Error::InvalidInput { name, reason }`: a length is nonfinite or not above zero. Checks run in argument order.
- `Error::NoValue { reason }`: only when a ratio of the inputs overflows the float type.
- Handle both with `match` or `?`. Do not substitute a default view factor.

## Accuracy

`docs/validation-report.json` lists the worst error in units of `eps * scale` (fixture bound k = 16):

| Function | f64 worst | f32 worst |
|---|---|---|
| `parallel_rectangles` | 1.823 | 1.532 |
| `perpendicular_rectangles` | 1.500 | 1.682 |
| `parallel_rectangles_offset` | 0.490 | 0.429 |

This is not a universal relative-error claim.

## Pitfalls

- All lengths in one call use one unit. The crate does not convert.
- `parallel_rectangles` needs equal, directly opposed rectangles. For offsets use `parallel_rectangles_offset` with `Rect`.
- In `perpendicular_rectangles` the order is source width, target width, edge length. Swapping `w` and `h` changes F12.
- Use `1.0_f32` or `1.0_f64` to pick the float type. All arguments share one type.

## Related

- [Complete enclosure view factors](reciprocity-and-summation-rule.md): reverse F12 or find the last factor
- [Sphere view factors](sphere-view-factors.md), [Disk and cylinder view factors](disk-and-cylinder-view-factors.md)
- [Function index](../../README.md)
