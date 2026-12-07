Not caught before this row: 17; killed by this row: 0; listed as equivalent: 17.

Locations are the lines of the supplied mutation list; the code may have moved since, so each
entry also names its function. The boundary tests are in
`tests/mutants_4_element_views_relations.rs`: they put inputs exactly at each compared limit and
check the result against exact mathematics, but no test can tell these mutants from the real code.

## Equivalent mutants

| Location | Mutation | Code fact that makes it equal |
|---|---|---|
| `src/disk_pairs.rs:130` col 28, `disk_to_coaxial_annulus` | `r_inner > 0` to `>=` | At `r_inner == 0` the helper `disk` returns `2*0*0/(positive) = +0`, the same `+0` as the `else` branch. |
| `src/disk_pairs.rs:165` col 28, `annulus_to_coaxial_disk` | `r_inner > 0` to `>=` | At `r_inner == 0` the term is `0*0*disk(0,r2,h)`, which is `+0`, or NaN only when `r2/h` overflows, and then `disk(r_outer,r2,h)` is NaN too, so both give `NoValue`. |
| `src/element_views.rs:211` col 14, `signed_corner` | `*` to `/` | `a / a.abs()` is exactly `+1` or `-1` (`a` is finite and nonzero here), and division by `±1` gives the same bits as multiplication by `±1`. |
| `src/element_views.rs:211` col 30, `signed_corner` | `*` to `/` | `b / b.abs()` is exactly `±1` for the same reason, so the result does not change. |
| `src/element_views.rs:284` col 18, `offset_parts` | `h > e` to `>=` | At `h == e` the two branches `e*e+(h-r)*(h+r)` and `h*h+(e-r)*(e+r)` are the same expression with equal operands. |
| `src/element_views.rs:318` col 22, `element_to_parallel_disk_offset` | `r > h` to `>=` | At `r == h` both branches pick the same value as `scale`. |
| `src/element_views.rs:319` col 22, `element_to_parallel_disk_offset` | `e > scale` to `>=` | At `e == scale` both branches pick the same value as `scale`. |
| `src/element_views.rs:364` col 28, `element_to_parallel_annulus_offset` | `r_outer > h` to `>=` | At `r_outer == h` both branches pick the same value as `scale`. |
| `src/element_views.rs:365` col 22, `element_to_parallel_annulus_offset` | `e > scale` to `>=` | At `e == scale` both branches pick the same value as `scale`. |
| `src/offset_rectangles.rs:175` col 30, `perpendicular_rectangles_offset` | `r1.x1 > r2.x1` to `>=` | At `r1.x1 == r2.x1` both branches give the same `scale` (both are positive because `x1 > x0 >= 0`, so there is no signed zero). |
| `src/offset_rectangles.rs:182` col 19, `perpendicular_rectangles_offset` | `extent > scale` to `>=` | At `extent == scale` the assignment writes the value that `scale` already holds. |
| `src/relations.rs:165` col 25, `reradiating_exchange` | `left > 0` to `>=` | `left == 0` only at `f12 == 1`, and then the extra term is `0*right/(0*ratio+right) = 0` with `right > 0`, so `space == f12`. |
| `src/relations.rs:165` col 35, `reradiating_exchange` | `&&` to `\|\|` | `exchange_inputs` rejects `f12 > 1` and `f12*ratio > 1`, so `left` and `right` are never negative; when only one of them is zero the extra term is `0/(positive) = 0`. |
| `src/relations.rs:165` col 44, `reradiating_exchange` | `right > 0` to `>=` | With `left > 0` and `right == 0` the extra term is `left*0/(left*ratio) = 0`; `ratio >= 1` here because `f12*ratio == 1` and `f12 <= 1`, so the divisor is not zero. |
| `src/relations.rs:304` col 20, `solve_radiosity` (pivot search `for i in k + 1..n`) | `+` to `*` | The search then also visits `i == k`, and `\|a_kk\| > \|a_kk\|` is false, so `pivot` stays `k`. |
| `src/sphere_views.rs:225` col 22, `sphere_to_coaxial_annulus` | `h > r_outer` to `>=` | At `h == r_outer` both branches pick the same value as `scale`. |
| `src/sphere_views.rs:257` col 46, `sphere_to_triangle` | `v.abs() > a` to `>=` | At `v.abs() == a` the fold keeps a value equal to the one it replaces (both are nonnegative, so there is no signed zero). |

The mutation at `solve_radiosity` is placed by its function, operator and column: the other
`k + 1` / `i + 1` loops of that function (elimination and back substitution) change the result
when mutated and are caught by the existing tests.
