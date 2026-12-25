# Methods of the functions of `batch`

Written by `tools/bibliography_methods.py --write` from the doc comments of `src/batch.rs`.

## batch_kernel

`pub fn batch_kernel() -> &'static str`
Kind: definition. No outside source: a definition or a derivation in this section.

The name of the lane kernel in use: `"scalar"`, or `"avx2"` with the feature `simd` on a
processor with AVX2.

### How it fits

Call it to see which code runs [`concentric_spheres_batch`], [`reciprocity_batch`] and
[`two_surface_exchange_batch`]. Background:
[SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).

## force_scalar_kernel

`pub fn force_scalar_kernel(on: bool)`
Kind: definition. No outside source: a definition or a derivation in this section.

Test hook: `true` forces the scalar kernel, `false` allows the SIMD kernel again.
