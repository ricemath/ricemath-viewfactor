Not caught before this row: 17; killed by this row: 0; listed as equivalent: 17.

The locations are the lines of the supplied mutation list (cargo-mutants 27.1.0). Each line was
checked against the code of this row, and each still holds the named operator. In this row the
command `cargo mutants` could not be run, so the mutants were checked by hand: these mutants were
applied one at a time, and with each the whole `cargo test --offline` suite passed:
`relations.rs:179` `&&`, `relations.rs:326` `+`, `element_views.rs:304`, `element_views.rs:223`
col 14, `disk_pairs.rs:136`, `offset_rectangles.rs:188` and `sphere_views.rs:278`.
The boundary tests are in `tests/mutants_6_element_views_relations.rs`. They put the inputs
exactly on each compared limit and compare the result with exact mathematics or a symmetry.

## Equivalent mutants

| Location | Mutation | Code fact that makes it equal |
|---|---|---|
| `src/disk_pairs.rs:136` col 28, `disk_to_coaxial_annulus` | `r_inner > 0` to `>=` | At `r_inner == 0`, `disk(r1, 0, h)` has `x2 == 0`, so it returns `2*0*0/(positive or inf) = +0`, which is the same value as the `else` branch. |
| `src/disk_pairs.rs:175` col 28, `annulus_to_coaxial_disk` | `r_inner > 0` to `>=` | At `r_inner == 0`, the term `0*0*disk(0,r2,h)` is `+0`. It is NaN only when `r2/h` overflows, and then `disk(r_outer,r2,h)` is also NaN, so both versions give `NoValue`. |
| `src/element_views.rs:223` col 14, `signed_corner` | `*` to `/` | `a` is finite and nonzero here, so `a / a.abs()` is exactly `±1`, and dividing by `±1` gives the same bits as multiplying by `±1`. |
| `src/element_views.rs:223` col 30, `signed_corner` | `*` to `/` | For the same reason, `b / b.abs()` is exactly `±1`. |
| `src/element_views.rs:304` col 18, `offset_parts` | `h > e` to `>=` | At `h == e`, the two branches `e*e+(h-r)*(h+r)` and `h*h+(e-r)*(e+r)` are the same expression with the same operands. |
| `src/element_views.rs:342` col 22, `element_to_parallel_disk_offset` | `r > h` to `>=` | At `r == h`, both branches choose the same positive value as `scale`. |
| `src/element_views.rs:343` col 22, `element_to_parallel_disk_offset` | `e > scale` to `>=` | At `e == scale`, both branches choose the same positive value. |
| `src/element_views.rs:392` col 28, `element_to_parallel_annulus_offset` | `r_outer > h` to `>=` | At `r_outer == h`, both branches choose the same positive value as `scale`. |
| `src/element_views.rs:393` col 22, `element_to_parallel_annulus_offset` | `e > scale` to `>=` | At `e == scale`, both branches choose the same positive value. |
| `src/offset_rectangles.rs:181` col 30, `perpendicular_rectangles_offset` | `r1.x1 > r2.x1` to `>=` | At `r1.x1 == r2.x1`, both branches give the same positive `scale`, because `x1 > x0 >= 0` and so there is no signed zero. |
| `src/offset_rectangles.rs:188` col 19, `perpendicular_rectangles_offset` | `extent > scale` to `>=` | At `extent == scale`, the assignment stores the value that `scale` already holds. |
| `src/relations.rs:179` col 25, `reradiating_exchange` | `left > 0` to `>=` | `left == 0` only when `f12 == 1`. Then with `right > 0` the extra term is `0*right/(0*ratio+right) = 0`, and with `right == 0` the condition stays false through `&& right > 0`. |
| `src/relations.rs:179` col 35, `reradiating_exchange` | `&&` to `\|\|` | `exchange_inputs` rejects `f12 > 1` and `f12*ratio > 1`, so `left, right >= 0`. When only one of them is 0, the extra term is `0/(positive) = 0`, and `f12 + 0 == f12`. |
| `src/relations.rs:179` col 44, `reradiating_exchange` | `right > 0` to `>=` | With `left > 0` and `right == 0`, the extra term is `left*0/(left*ratio) = 0`. The divisor is positive because `f12*ratio == 1` with `f12 <= 1` gives `ratio >= 1`. |
| `src/relations.rs:326` col 20, `solve_radiosity` (pivot search `for i in k + 1..n`) | `+` to `*` | `k * 1` makes the search also visit `i == k`, and `\|a_kk\| > \|a_kk\|` is false (also for NaN), so `pivot` does not change. |
| `src/sphere_views.rs:242` col 22, `sphere_to_coaxial_annulus` | `h > r_outer` to `>=` | At `h == r_outer`, both branches choose the same positive value as `scale`. |
| `src/sphere_views.rs:278` col 46, `sphere_to_triangle` | `v.abs() > a` to `>=` | At `v.abs() == a`, the fold stores a value equal to the one it replaces. Both values come from `abs` or the `+0` start, so their signs are also equal. |

No mutant showed a defect in the real code.
