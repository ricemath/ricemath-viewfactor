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
| `concentric_spheres_batch` | f32 | 64 | 24.906 | 14.719 | 23.156 |
| `concentric_spheres_batch` | f32 | 1000 | 15.556 | 20.097 | 13.527 |
| `concentric_spheres_batch` | f32 | 100000 | 12.983 | 11.791 | 13.360 |
| `concentric_spheres_batch` | f64 | 64 | 11.672 | 14.797 | 13.391 |
| `concentric_spheres_batch` | f64 | 1000 | 8.968 | 12.063 | 11.723 |
| `concentric_spheres_batch` | f64 | 100000 | 8.755 | 12.323 | 12.792 |
| `reciprocity_batch` | f32 | 64 | 12.906 | 14.219 | 16.672 |
| `reciprocity_batch` | f32 | 1000 | 12.890 | 22.337 | 13.490 |
| `reciprocity_batch` | f32 | 100000 | 14.042 | 14.096 | 14.046 |
| `reciprocity_batch` | f64 | 64 | 12.562 | 14.047 | 13.750 |
| `reciprocity_batch` | f64 | 1000 | 12.028 | 13.670 | 13.708 |
| `reciprocity_batch` | f64 | 100000 | 12.054 | 14.174 | 14.399 |
| `two_surface_exchange_batch` | f32 | 64 | 23.797 | 32.156 | 16.016 |
| `two_surface_exchange_batch` | f32 | 1000 | 23.153 | 31.683 | 15.048 |
| `two_surface_exchange_batch` | f32 | 100000 | 24.050 | 31.720 | 15.322 |
| `two_surface_exchange_batch` | f64 | 64 | 25.938 | 27.594 | 19.844 |
| `two_surface_exchange_batch` | f64 | 1000 | 25.620 | 26.634 | 19.287 |
| `two_surface_exchange_batch` | f64 | 100000 | 26.966 | 28.109 | 20.886 |

Date of this table: 2026-12-27, same processor family and settings.
Before the repair (table of 2026-12-14, SIMD batch column only, same row order):
spheres f32 15.906 16.836 15.304, f64 22.406 22.853 31.753; reciprocity f32 15.641 15.873
14.638, f64 20.406 20.661 20.606; exchange f32 18.641 18.276 21.380, f64 26.891 27.047 28.947.

Cause. The AVX2 driver copied each group of lanes into an array, converted every
element through `f64` (`T::from_f64(x.to_f64())`) and passed arrays through memory.
It now loads the input slices directly and copies result bits without a conversion.
The exchange kernel (f32 and f64) uses AVX2 and is faster than the loop at 1000
elements (f32 15.0 against 23.2, f64 19.3 against 25.6). The spheres and reciprocity
kernels do one divide and one multiply per element, so the `Result` write for each
element costs more than the arithmetic: AVX2 did not beat the loop at 1000 elements
after the repair (spheres f64 14.1 against 10.0, reciprocity f64 13.8 against 13.8),
so those two batch functions use the scalar kernel. The public functions and the
feature stay. Times vary on a shared machine; this run is one pass. The NEON kernels
were not measured here and are not changed. The bits of each result equal the scalar function.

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
