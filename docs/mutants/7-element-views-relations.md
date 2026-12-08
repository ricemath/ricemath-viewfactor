Not caught before this row: 17; killed by this row: 0; listed as equivalent: 17.

This mutation list names the same 17 places and operators as list 6
(`6-element-views-relations.md`). Its boundary tests, in
`tests/mutants_6_element_views_relations.rs`, already put inputs on the compared limits, so this
row adds no test: no test can tell an equivalent mutant from the real code.

The command `cargo mutants` was not permitted in the session of this row, so the mutants were
applied by hand. The whole test suite of the crate passed with the `||` mutant of
`relations.rs:179` and the 14 mutants outside that line applied together, and then with each `>=`
mutant of that line added to those 14 in turn. A passing run does not prove equivalence; the code
facts below do.

## Equivalent mutants

| Location | Mutation | Code fact that makes it equal |
|---|---|---|
| `src/disk_pairs.rs:136` col 28, `disk_to_coaxial_annulus` | `>` to `>=` | At `r_inner == 0`, `disk(r1, 0, h)` has a zero numerator over a denominator of at least 2, so it returns `+0`, the value of the `else` branch. |
| `src/disk_pairs.rs:175` col 28, `annulus_to_coaxial_disk` | `>` to `>=` | At `r_inner == 0`, the term `0 * 0 * disk(0, r2, h)` is `+0` unless `r2 / h` or its square overflows, and then `disk(r_outer, r2, h)` is NaN too, so both versions give `NoValue`. |
| `src/element_views.rs:223` col 14, `signed_corner` | `*` to `/` | `a` is finite and nonzero here, so `a / a.abs()` is exactly `±1`, and division by `±1` gives the same bits as multiplication. |
| `src/element_views.rs:223` col 30, `signed_corner` | `*` to `/` | `b` is finite and nonzero here, so `b / b.abs()` is exactly `±1`, and division by `±1` gives the same bits as multiplication. |
| `src/element_views.rs:304` col 18, `offset_parts` | `>` to `>=` | At `h == e`, the branches `e*e + (h-r)*(h+r)` and `h*h + (e-r)*(e+r)` have equal operands. |
| `src/element_views.rs:342` col 22, `element_to_parallel_disk_offset` | `>` to `>=` | At `r == h`, both branches give the same positive `scale`. |
| `src/element_views.rs:343` col 22, `element_to_parallel_disk_offset` | `>` to `>=` | At `e == scale`, both branches give the same positive `scale`. |
| `src/element_views.rs:392` col 28, `element_to_parallel_annulus_offset` | `>` to `>=` | At `r_outer == h`, both branches give the same positive `scale`. |
| `src/element_views.rs:393` col 22, `element_to_parallel_annulus_offset` | `>` to `>=` | At `e == scale`, both branches give the same positive `scale`. |
| `src/offset_rectangles.rs:181` col 30, `perpendicular_rectangles_offset` | `>` to `>=` | At `r1.x1 == r2.x1`, both branches give the same `scale`, which is positive because `x1 > x0 >= 0`. |
| `src/offset_rectangles.rs:188` col 19, `perpendicular_rectangles_offset` | `>` to `>=` | At `extent == scale`, the assignment stores the positive value that `scale` already holds. |
| `src/relations.rs:179` col 25, `reradiating_exchange` | `>` to `>=` | The change matters only at `left == 0` with `right > 0`, where the added term `0 * right / (0 * ratio + right)` is zero. |
| `src/relations.rs:179` col 35, `reradiating_exchange` | `&&` to `\|\|` | `exchange_inputs` makes `left` and `right` nonnegative, so when only one of them is zero the added term is zero over a positive divisor. |
| `src/relations.rs:179` col 44, `reradiating_exchange` | `>` to `>=` | The change matters only at `right == 0` with `left > 0`, where the added term is zero over `left * ratio`, which is positive because `f12 * ratio` rounds to 1 with `f12 <= 1`. |
| `src/relations.rs:326` col 20, `solve_radiosity` | `+` to `*` | `k * 1..n` only adds `i == k` to the pivot search, and the strict comparison of that element with itself is false while `pivot == k`. |
| `src/sphere_views.rs:242` col 22, `sphere_to_coaxial_annulus` | `>` to `>=` | At `h == r_outer`, both branches give the same positive `scale`. |
| `src/sphere_views.rs:278` col 46, `sphere_to_triangle` | `>` to `>=` | At `v.abs() == a`, the fold replaces `a` with the same bits, because both come from `abs` or from the `+0` start. |

No mutant showed a defect in the real code.
