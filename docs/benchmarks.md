# Batch measurements

Processor family: Intel Xeon E5 v4 (Broadwell), x86-64, with AVX2.
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25).
Date: 2026-12-14. Kernel: avx2. The default release optimization settings apply.

Each time is nanoseconds per element. Lower is better.
The three columns measure a loop of scalar calls, a batch with the scalar kernel
forced, and a batch with the SIMD kernel enabled.
Both batch columns use the same binary, with the feature `simd` enabled.
The scalar batch column includes the dispatch check for this feature.

| Function | Type | Elements | Scalar loop | Scalar batch | SIMD batch |
|---|---|---:|---:|---:|---:|
| `concentric_spheres_batch` | f32 | 64 | 11.156 | 9.500 | 15.906 |
| `concentric_spheres_batch` | f32 | 1000 | 10.530 | 10.443 | 16.836 |
| `concentric_spheres_batch` | f32 | 100000 | 9.799 | 8.717 | 15.304 |
| `concentric_spheres_batch` | f64 | 64 | 9.234 | 9.984 | 22.406 |
| `concentric_spheres_batch` | f64 | 1000 | 7.916 | 5.953 | 22.853 |
| `concentric_spheres_batch` | f64 | 100000 | 14.799 | 21.693 | 31.753 |
| `reciprocity_batch` | f32 | 64 | 15.156 | 15.188 | 15.641 |
| `reciprocity_batch` | f32 | 1000 | 14.521 | 12.824 | 15.873 |
| `reciprocity_batch` | f32 | 100000 | 15.067 | 12.600 | 14.638 |
| `reciprocity_batch` | f64 | 64 | 13.250 | 12.891 | 20.406 |
| `reciprocity_batch` | f64 | 1000 | 13.436 | 12.691 | 20.661 |
| `reciprocity_batch` | f64 | 100000 | 13.199 | 11.866 | 20.606 |
| `two_surface_exchange_batch` | f32 | 64 | 23.047 | 25.062 | 18.641 |
| `two_surface_exchange_batch` | f32 | 1000 | 20.568 | 20.096 | 18.276 |
| `two_surface_exchange_batch` | f32 | 100000 | 20.131 | 23.994 | 21.380 |
| `two_surface_exchange_batch` | f64 | 64 | 24.297 | 28.344 | 26.891 |
| `two_surface_exchange_batch` | f64 | 1000 | 24.873 | 26.023 | 27.047 |
| `two_surface_exchange_batch` | f64 | 100000 | 25.957 | 27.483 | 28.947 |

The gain is smaller than expected. Most SIMD cases are slower than the scalar
batch here. The f32 exchange at 64 elements takes about 26% less time with SIMD
than with the scalar batch. This is no promise of a speed gain for other inputs
or processors. No NEON measurement was made in this run.

## Repeat

Run from the repository root on a processor with AVX2 or AArch64 NEON:

```sh
nice -n 10 cargo bench --offline --locked -j 2 --features simd --bench batch -- --test --ignored --nocapture
```

The program uses the built-in Rust test harness. `--test` selects its test mode;
`--ignored` runs the timing program. Normal tests skip the timing run.
It refuses to label a scalar fallback as SIMD.
It checks that both batch paths have the same result bits as the scalar calls
before it measures them.

The inputs are finite and valid. Each input repeats a pattern of 17 values.
The program varies each base value by a factor from 1 to 1 + 16/128.
The base values are in `benches/batch.rs`. Allocation and input setup are outside
the timed region. Each path gets one warm-up call, then five timed samples.
Each sample repeats the call `max(1000000 / elements, 10)` times.
The table gives the median sample time divided by the element count.
Input slices and written outputs pass through `black_box` on each call.
Processor load and clock changes can affect the times.
These measurements do not cover invalid inputs or their scalar fallback cost.

The gate runs the two document tests in `benches/batch.rs`.
They check the table header, all 18 rows, three positive times in each row,
the repeat command, and the README feature switch and bit guarantee.

## Plain scalar calls

Baseline source head: `73255ff996a7b40b7e1d048b6b91997a7e5a49f2`.
Measured 2026-12-23 with rustc 1.100.1, default release optimization,
using `benches/plain_calls.rs`. These three representative common operations cover
opposed rectangles, opposed disks, and reversal by reciprocity. The repository
has no call-frequency telemetry, so this selection is not a measured usage ranking.
No uncertainty interface is present at this head.

| Plain function | f64 ns/call | f32 ns/call |
|---|---:|---:|
| parallel_rectangles | 128.017 | 89.477 |
| coaxial_disks | 22.211 | 19.098 |
| reciprocity | 15.674 | 14.409 |

Repeat with:

```sh
nice -n 10 cargo bench --offline --locked -j 2 --bench plain_calls -- --test --ignored --nocapture
```

Each function and type gets a warm-up call and seven samples of 100000 calls.
The table reports the median elapsed sample time divided by the call count.
Every argument and result passes through `black_box` on every call. The timed
region includes validation, the Result success check, loop and black_box overhead;
it excludes setup, allocation, sorting and output. Rectangles and disks use
lengths `(1, 2, 1)`; reciprocity uses `(f12, a1, a2) = (0.5, 1, 2)`.
The same inputs repeat within a sample. System load and clock changes affect
the result; these numbers are a baseline, not a speed guarantee. Normal tests
skip the timing test.
