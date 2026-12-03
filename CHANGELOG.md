# Changelog

## Unreleased

- C library `capi/` (static and shared library, `no_std` static library, generated header `capi/include/ricemath_viewfactor.h`, every function in f64 and f32, optional caller-owned error details, not published).

- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` for all 45 functions in f64 and f32, with `docs/wasm.md` and a Node example (not published).

- Python package `python/ricemath_viewfactor` (ctypes over the C library, all functions in f64 and f32), with `docs/python.md`, a thread test and an example (not published).

## 0.1.0 (not published)

- Relations: reciprocity and the enclosure summation rule.
- Rectangles: opposed parallel rectangles; perpendicular rectangles with a common edge; parallel rectangles in any position.
- Disks and cylinders: coaxial disks; a disk to a coaxial annulus; the closed right circular cylinder.
- Spheres: a sphere to a coaxial disk; a sphere to a rectangle; concentric spheres.
- 2D strips and tubes: crossed strings; opposed and common-edge strips; offset strips; parallel and concentric cylinders; a plane to a tube row; a strip to a cylinder.
- Differential elements: a parallel rectangle; a perpendicular rectangle; a coaxial disk; a sphere.
- Validation report covers all 26 functions for f32 and f64. See `docs/validation-report.json`.
