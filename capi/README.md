# C library

The C99 interface is declared in `include/ricemath_viewfactor.h`.
See [the C API guide](../docs/c-api.md) for building, linking and error details.

## Number types

Plain calls take `double`. Calls ending in `_f32` take and return `float`.
Calls ending in `_ratio` take `rm_ratio { int64_t num; int64_t den; }` for
each real input. Calls ending in `_i64` take `int64_t` for each real input.
An `int32_t` converts to `_i64` without loss. C converts an `int64_t` to
`double` silently, including integers above 2^53; `_i64` refuses a value
that `double` cannot hold exactly. Integral ratios follow the same rule.
A zero denominator is an error. Nonintegral ratios round once to `double`.

The current index marks every ratio result as rounded, so these forms return
`double` through `out`. There are no exact-result formulas in the current index.
An exact-result form must return `rm_ratio` and report an error when its result
cannot fit. A new exact formula requires generator support before generation passes.

```c
double out;
float single;
rm_ratio one = {1, 1}, four = {4, 1};
rm_viewfactor_reciprocity(1.0, 1.0, 4.0, &out, NULL); /* 0.25 */
rm_viewfactor_reciprocity_f32(1.0f, 1.0f, 4.0f, &single, NULL); /* 0.25f */
rm_viewfactor_reciprocity_ratio(one, one, four, &out, NULL); /* 0.25 */
rm_viewfactor_reciprocity_i64(1, 1, 4, &out, NULL); /* 0.25 */
```

`summation_remainder` and `parallel_rectangles_offset` retain their existing
floating forms. Their ratio and integer forms need caller workspace for buffer
or structure conversion and are absent. [Generated exclusions](../docs/c-number-form-exclusions.md)
track these against `docs/number-forms.tsv`. A dash in the index never creates a form.
