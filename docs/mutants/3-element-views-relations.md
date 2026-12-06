Previously uncaught: 17; killed by this row: 0; equivalent: 17.

Locations use the production source lines of the supplied mutation list.
The boundary regression file is `tests/mutants_3_element_views_relations.rs`.

## Equivalent mutations

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `disk_pairs.rs:130`, `disk_to_coaxial_annulus` | `>` to `>=` | At a zero inner radius `disk` has a zero numerator and a positive denominator, so the subtracted term is zero. |
| `disk_pairs.rs:165`, `annulus_to_coaxial_disk` | `>` to `>=` | At a zero inner radius the weighted term is zero, or nonfinite only when the outer term is also nonfinite, so both return `NoValue`. |
| `element_views.rs:211`, `signed_corner` (col 14) | `*` to `/` | `a / a.abs()` is exactly +1 or -1, and division by +-1 equals multiplication by +-1. |
| `element_views.rs:211`, `signed_corner` (col 30) | `*` to `/` | `b / b.abs()` is exactly +1 or -1, so the same holds. |
| `element_views.rs:284`, `offset_parts` | `>` to `>=` | At `h == e` both branches compute `h*h + (h-r)(h+r)` with identical operands. |
| `element_views.rs:318`, `element_to_parallel_disk_offset` | `>` to `>=` | At `r == h` the scale picks the same value from either branch. |
| `element_views.rs:319`, `element_to_parallel_disk_offset` | `>` to `>=` | At `e == scale` the scale picks the same value from either branch. |
| `element_views.rs:364`, `element_to_parallel_annulus_offset` | `>` to `>=` | At `r_outer == h` the scale is the same value either way. |
| `element_views.rs:365`, `element_to_parallel_annulus_offset` | `>` to `>=` | At `e == scale` the scale is the same value either way. |
| `offset_rectangles.rs:175`, `perpendicular_rectangles_offset` | `>` to `>=` | At `r1.x1 == r2.x1` both branches return the same value. |
| `offset_rectangles.rs:182`, `perpendicular_rectangles_offset` | `>` to `>=` | At `extent == scale` assigning `extent` leaves `scale` unchanged. |
| `relations.rs:165`, `reradiating_exchange` (col 25) | `>` to `>=` | At `left == 0` the term `left * right / (...)` is zero, so the sum is `f12`; the case `right == 0` too needs `f12 == 1` and is not reached with the other operand changed. |
| `relations.rs:165`, `reradiating_exchange` (col 35) | `&&` to `\|\|` | `right` is never negative because `f12 * ratio <= 1` is checked, and `left` is never negative; the only extra true case has a zero `left` term, giving `f12`. |
| `relations.rs:165`, `reradiating_exchange` (col 44) | `>` to `>=` | At `right == 0` with `left > 0` the term is `left * 0 / (left * ratio)`, which is zero, so the sum is `f12`. |
| `relations.rs:304`, `solve_radiosity` | `+` to `*` | `k + 1..n` becomes `k * 1..n` = `k..n`; row `k` compared with itself with `>` never changes the pivot. |
| `sphere_views.rs:225`, `sphere_to_coaxial_annulus` | `>` to `>=` | At `h == r_outer` the scale is the same value either way. |
| `sphere_views.rs:257`, `sphere_to_triangle` | `>` to `>=` | At `v.abs() == a` the fold returns the same value. |

The mutation tool was not run in this session; the table comes from reading the code.
