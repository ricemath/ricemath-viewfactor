# Notes demand-4d5cbd2cbb0f4115ac6bf1c76060380a

- Goal: make batch_kernel docs name scalar (no simd), avx2/neon (simd feature + CPU support).
- Plan: read src/batch.rs batch_kernel, fix docs/pages/functions.md batch_kernel section, resolve merge conflict markers in that file, mirror in language pages, check gate and tools/check_pages.py.
- No code changes; only comment lines in src may change.
