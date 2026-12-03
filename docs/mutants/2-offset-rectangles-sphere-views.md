Previously uncaught: 22; killed by this row: 16; equivalent: 6.

The locations below use the production source lines of the supplied mutation list.
The regression file is `tests/mutants_2_offset_rectangles_sphere_views.rs`.
The private series-threshold test is in `src/rectangle_pairs.rs`.

## Equivalent mutations

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `disk_pairs.rs:130`, `disk_to_coaxial_annulus` | `>` to `>=` | At either signed zero inner radius, `disk(r1, r_inner, h)` has a positive-zero numerator and a positive denominator (possibly infinite), so the added subtraction is still positive zero. |
| `disk_pairs.rs:165`, `annulus_to_coaxial_disk` | `>` to `>=` | At a zero inner radius the weighted disk contribution is positive zero unless its disk calculation is nonfinite, in which case the same target numerator also makes the outer contribution nonfinite and both versions return `NoValue`. |
| `offset_rectangles.rs:175`, `perpendicular_rectangles_offset` | `>` to `>=` | Equal finite positive upper x bounds have identical bits, so either branch selects the same scale. |
| `offset_rectangles.rs:182`, `perpendicular_rectangles_offset` | `>` to `>=` | The scale is strictly positive and an equal extent has identical bits, so assigning it leaves the scale unchanged. |
| `sphere_views.rs:225`, `sphere_to_coaxial_annulus` | `>` to `>=` | Equal positive finite height and outer radius have identical bits, so either branch selects the same scale. |
| `sphere_views.rs:257`, `sphere_to_triangle` | `>` to `>=` | The fold compares nonnegative absolute values, so ties select identical positive values or positive zero. |

For the zero-source annulus entry, let `x = r2/h`. Its zero-source disk
has denominator `1 + x*x + sqrt(1+x*x)*sqrt(1+x*x)`, which cannot be zero.
A nonfinite zero-source disk therefore requires an overflowing numerator
`2*x*x`; that numerator is shared by the outer disk, which then cannot
produce a finite result either. The error has the same reason in both paths.

## Killed mutations and observable checks

| Location | Mutation | Regression test |
|---|---|---|
| `cylinder_enclosure.rs:203`, `coaxial_parts` | `/` to `*` | `large_cylinder_lengths_preserve_similarity` checks identical result bits after uniform scaling to large finite lengths. |
| `cylinder_enclosure.rs:204`, `coaxial_parts` | `<` to `>` | `cylinder_f32_rounds_promoted_intermediates` checks the documented f64 promotion followed by f32 rounding. |
| `float.rs:166`, f32 `is_nan` | return `true` | `nan_predicate_distinguishes_numbers_and_infinities` rejects NaN classifications for finite values and infinities. |
| `float.rs:240`, f64 `is_nan` | return `true` | `nan_predicate_distinguishes_numbers_and_infinities` rejects NaN classifications for finite values and infinities. |
| `offset_rectangles.rs:177`, `perpendicular_rectangles_offset` | `-` to `+` | `perpendicular_translation_preserves_shared_edge_geometry` checks translation invariance where adding bounds overflows. |
| `offset_rectangles.rs:178`, `perpendicular_rectangles_offset` | `-` to `+` | `perpendicular_translation_preserves_shared_edge_geometry` checks translation invariance where adding bounds overflows. |
| `offset_rectangles.rs:179`, `perpendicular_rectangles_offset` | `-` to `+` | `perpendicular_translation_preserves_shared_edge_geometry` checks translation invariance where adding bounds overflows. |
| `offset_rectangles.rs:180`, `perpendicular_rectangles_offset` | `-` to `+` | `perpendicular_translation_preserves_shared_edge_geometry` checks translation invariance where adding bounds overflows. |
| `offset_rectangles.rs:180`, `perpendicular_rectangles_offset` | `-` to `/` | `perpendicular_intervals_touching_zero_preserve_translation` requires a finite positive value when an interval ends at zero. |
| `rectangle_pairs.rs:23`, `d_term` | `<` to `<=` | `series_limit_uses_closed_form_for_overflowed_square` checks nonfinite propagation at exactly one quarter in both precisions. |
| `rectangle_pairs.rs:40`, `d_term` | `>` to `>=` | `tiny_second_rectangle_side_has_exact_zero_limit` checks positive-zero result bits when the target side square underflows. |
| `sphere_views.rs:193`, `sphere_to_parallel_rectangle_offset` | `<` to `<=` | `zero_width_sphere_targets_are_invalid` checks the `x1` error for equal x bounds. |
| `sphere_views.rs:196`, `sphere_to_parallel_rectangle_offset` | `<` to `<=` | `zero_width_sphere_targets_are_invalid` checks the `y1` error for equal y bounds. |
| `sphere_views.rs:223`, `sphere_to_coaxial_annulus` | `>` to `>=` | `zero_width_sphere_targets_are_invalid` checks the `r_outer` error for equal radii. |
| `sphere_views.rs:225`, `sphere_to_coaxial_annulus` | `>` to `<` | `annulus_scale_avoids_overflow_at_extreme_aspect_ratios` requires finite positive-zero results at extreme ratios. |
| `sphere_views.rs:225`, `sphere_to_coaxial_annulus` | `>` to `==` | `annulus_scale_avoids_overflow_at_extreme_aspect_ratios` requires finite positive-zero results at extreme ratios. |

The threshold helper test does not duplicate its formula: it checks the
specified branch behavior for an infinite square of a finite side ratio.
The offset tests use translation invariance and the separate common-edge API;
no new fixture values or production formulas are embedded in the tests.

## Verification

With cargo-mutants 27.1.0, selecting exactly the 22 mutations listed in the
work packet completed in four minutes: 16 caught, six missed, no timeouts,
and no unviable mutations. Every missed mutation is in the equivalent table.
The subtraction-to-division mutation at `offset_rectangles.rs:180` was also
rerun separately against the final regression file and was caught.

The unrestricted six-file command found 849 mutations. Its initial baseline
run was interrupted after 72 outcomes because its measured throughput would
exceed the session time limit; it is not a completed unrestricted scan.
The two survivors reported before interruption were the two NaN predicates,
which the completed 22-case run subsequently caught.

With XDG_CACHE_HOME under target, tools/gate.sh exited 0 with final line GATE GREEN.
