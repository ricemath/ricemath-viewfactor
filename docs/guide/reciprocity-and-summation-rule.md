# Complete enclosure view factors

Compute reverse dimensionless radiation view factors with reciprocity, or the last unknown configuration
factor from one surface with the closed-enclosure summation rule.

## Example: reverse a view factor and find the missing factor

```rust
use ricemath_viewfactor::{Error, reciprocity, summation_remainder};

// Inner sphere area 1 m², outer sphere area 4 m². Inner to outer is one.
let outer_to_inner = reciprocity(1.0_f64, 1.0, 4.0).unwrap();
assert_eq!(outer_to_inner, 0.25);
// The concave outer sphere sees the inner sphere and itself.
let outer_to_self = summation_remainder(&[outer_to_inner]).unwrap();
assert_eq!(outer_to_self, 0.75);
assert_eq!(summation_remainder::<f32>(&[]), Ok(1.0));
assert_eq!(summation_remainder(&[1.0_f64]), Ok(0.0));
// Valid individual inputs can still imply an impossible enclosure.
assert!(matches!(
    reciprocity(1.0_f64, 4.0, 1.0),
    Err(Error::NoValue { .. })
));
assert!(matches!(
    summation_remainder(&[0.75_f64, 0.5]),
    Err(Error::NoValue { .. })
));
```

## Inputs

| Function | Name | Unit | Valid range | Outside the range |
|---|---|---|---|---|
| `reciprocity` | `f12` from surface 1 to 2 | dimensionless | finite, [0, 1] | `InvalidInput` |
| `reciprocity` | `a1`, `a2` source and target areas | L²; cross-section lengths L for 2D | finite, > 0, same unit | `InvalidInput` |
| `summation_remainder` | `known` factors from one surface | dimensionless | each finite, [0, 1]; empty slice allowed | `InvalidInput` |

## Errors

- `Error::InvalidInput { name, reason }`: checks run in argument order; a bad slice item is named `known`.
- `Error::NoValue { reason }`: the reverse factor exceeds `1 + 2 * eps`, including overflow, or the known sum exceeds `1 + n * eps`, where n is the slice length.
- Rounding excesses within these limits give exactly one for reciprocity or zero for the remainder.

## Accuracy

The [validation report](../validation-report.json) gives these worst errors in units of `eps * scale`.
The fixture bound is `|y - o| <= 16 * eps * scale`. The summation scale is `1 + sum |known|`;
these results are not a universal relative-error bound.

| Function | f64 | f32 |
|---|---|---|
| `reciprocity` | 0.596 | 0.297 |
| `summation_remainder` | 0.329 | 0.362 |

## Pitfalls

- Reciprocity uses `F21 = F12 * A1 / A2`. Keep source and target areas in that order.
- The summation rule needs all other destinations from the same source, including self-view for a concave source. Do not count a destination twice.
- An empty slice returns one; it does not check whether the enclosure geometry is complete.
- These relations complete view factors. They do not solve a radiation heat-transfer network.

## Related

- [Disk and cylinder view factors](disk-and-cylinder-view-factors.md), [Sphere view factors](sphere-view-factors.md)
- [Strip and tube view factors](strip-and-tube-view-factors.md)
- [Choose a guide](index.md), [Function index](../../README.md)
