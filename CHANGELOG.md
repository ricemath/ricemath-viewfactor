# Release notes

This file lists what is new for a user of `ricemath-viewfactor`, release by release. The newest release is first. For the full list of functions, see [docs/pages/functions.md](docs/pages/functions.md).

## Rust 0.1.2 and Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- Rust: new batch functions `concentric_spheres_batch`, `reciprocity_batch` and `two_surface_exchange_batch`. Each one computes its function for many inputs in one call. Each result has the same bits as the function for one input, or its error.
- Rust: if a slice has the wrong length, a batch call gives `BatchError`. `batch_kernel` gives the name of the code that the batch functions use.
- No change to the other functions or their results. The Python package has no change to its functions or their results.
- New cargo feature `simd` (off by default): AVX2 kernels for the batch functions on x86-64. The processor is checked at run time. Each result has the bits of the scalar function. The feature needs Rust 1.87. `batch::force_scalar_kernel` forces the scalar kernel.

- No change for users after the last release.

## JavaScript and TypeScript 0.1.1 (2026-12-12)

- First release of the npm package `@ricemath/viewfactor`.
- Gives all 45 functions for `f64` and `f32` numbers. It uses a WebAssembly module. See `docs/wasm.md`.

## Python 0.1.1 (2026-12-11)

- First release of the PyPI package `pyrmathviewfactor`.
- Gives all functions for `f64` and `f32` numbers. See `docs/python.md` and `docs/python-install.md`.

## Rust 0.1.1 (2026-12-08)

- The README now explains the library for a user, with examples.
- The functions are the same as in 0.1.0.

## Rust 0.1.0 (2026-12-08)

First release of the crate `ricemath-viewfactor` on crates.io. It works for `f32` and `f64`, needs no allocation and can run without the standard library.

- Relations: reciprocity and the enclosure summation rule.
- Rectangles: opposed parallel rectangles; perpendicular rectangles with a common edge; parallel rectangles in any position.
- Disks and cylinders: coaxial disks; a disk to a coaxial annulus; the closed right circular cylinder.
- Spheres: a sphere to a coaxial disk; a sphere to a rectangle; concentric spheres.
- 2D strips and tubes: crossed strings; opposed and common-edge strips; offset strips; parallel and concentric cylinders; a plane to a tube row; a strip to a cylinder.
- Differential elements: a parallel rectangle; a perpendicular rectangle; a coaxial disk; a sphere.
- A validation report checks all functions for `f32` and `f64`. See `docs/validation-report.json`.
