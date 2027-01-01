# Python package

## Units, domains and method basis

Every mapped view-factor function uses its Rust mathematical contract: all lengths
in one call use one unit, areas use its square, and 2D areas mean cross-section
lengths per unit axial length. Angles are radians; view factors, exchange factors
and emissivities are dimensionless. `gray_enclosure_heat_flows` takes emissive
power per area and returns outward heat flow in that unit times the area unit.

The [public-item audit](sverif/report.md) records each of the original 45 functions'
geometry constraints and spec/test mapping. Finite-input and argument-order rules
apply to both precisions. Invalid inputs and arithmetic failures follow this
binding's error representation described below. Exact geometric forms have no
empirical validity interval. Methods use local derivations and spec provenance;
original sources marked unread remain unread. Names, records, statuses, counts,
indices, addresses and version strings are unitless API contracts. `Rect`
coordinates use the call's length unit and require finite ordered bounds.

The 45-function audit is historical. Later cone/frustum and polygon exports,
number forms and batch APIs are additions where listed in this guide
and its declarations. Installation examples describe interfaces, not evidence
of publication or upstream numerical verification.


The package `pyrmathviewfactor` in `python/` has two layers with the same public names, signatures and
exception classes:

- the compiled pyo3 module `pyrmathviewfactor._native_pyo3` (crate `python/pyo3/`, abi3 for CPython
  3.11 and later), which calls the Rust crate directly;
- the `ctypes` layer, which calls the C library `capi/` and uses the standard library only.

`import pyrmathviewfactor` uses the compiled pyo3 module when it is present and falls back to the
`ctypes` layer when it is not. `pyrmathviewfactor.BACKEND` is `"pyo3"` or `"ctypes"`.

## Install

```sh
pip install pyrmathviewfactor
```

```python
import pyrmathviewfactor
```

The package needs CPython 3.11 or later. Each wheel is an abi3 platform wheel
(`cp311-abi3-<platform>`). The wheels are for these platforms:

- Linux (manylinux and musllinux): x86_64 and aarch64.
- macOS: x86_64 and arm64.
- Windows: x64.

The wheel has no runtime dependency. It uses the compiled pyo3 module
`pyrmathviewfactor._native_pyo3`. It also holds the `ctypes` layer, which is the fallback.

To build from source, get the repository. Install a Rust toolchain and maturin. Then build the wheel:

```sh
cd python && maturin build --release --locked -o ../target/wheels
```

The `ctypes` fallback looks for the C library in this order: the file named by
`RICEMATH_VIEWFACTOR_LIB`, then `_lib/` next to the package, then `target/release/` of this
checkout. The wheel does not hold the C library, so outside the wheel the fallback needs
`RICEMATH_VIEWFACTOR_LIB` or a checkout build.

`.github/workflows/wheels.yml` builds the wheels with maturin-action. It replays the fixtures through
each installed wheel, except the musllinux wheels.

## Why a ctypes fallback

`ctypes` is in the standard library, so the package has no runtime dependency. The C
library already returns the bits of the Rust result, and the package adds no arithmetic.

## Setup

Build the C library, then point Python at the package:

```sh
cargo build --offline --locked --release -p ricemath-viewfactor-capi
PYTHONPATH=python RICEMATH_VIEWFACTOR_LIB=target/release/libricemath_viewfactor_capi.so python3 python/examples/example.py
```

`RICEMATH_VIEWFACTOR_LIB` names the shared library. Without it the package searches its own
locations and raises `LibraryNotFoundError` when it finds none.

## API

Each function takes the arguments of the core function by position or name, and returns a float.
The `_f32` form calls the C f32 function. `parallel_rectangles_offset` and
`perpendicular_rectangles_offset` take two `Rect` values. `gray_enclosure_heat_flows` returns
`None` and fills its two output lists. `summation_remainder` takes a list of floats.

| Python function | C function |
| --- | --- |
| `coaxial_disks`, `coaxial_disks_f32` | `rm_viewfactor_coaxial_disks`, `rm_viewfactor_coaxial_disks_f32` |
| `disk_to_coaxial_annulus`, `disk_to_coaxial_annulus_f32` | `rm_viewfactor_disk_to_coaxial_annulus`, `rm_viewfactor_disk_to_coaxial_annulus_f32` |
| `cylinder_end_to_end`, `cylinder_end_to_end_f32` | `rm_viewfactor_cylinder_end_to_end`, `rm_viewfactor_cylinder_end_to_end_f32` |
| `cylinder_end_to_side`, `cylinder_end_to_side_f32` | `rm_viewfactor_cylinder_end_to_side`, `rm_viewfactor_cylinder_end_to_side_f32` |
| `cylinder_side_to_end`, `cylinder_side_to_end_f32` | `rm_viewfactor_cylinder_side_to_end`, `rm_viewfactor_cylinder_side_to_end_f32` |
| `cylinder_side_to_self`, `cylinder_side_to_self_f32` | `rm_viewfactor_cylinder_side_to_self`, `rm_viewfactor_cylinder_side_to_self_f32` |
| `element_to_parallel_rectangle`, `element_to_parallel_rectangle_f32` | `rm_viewfactor_element_to_parallel_rectangle`, `rm_viewfactor_element_to_parallel_rectangle_f32` |
| `element_to_perpendicular_rectangle`, `element_to_perpendicular_rectangle_f32` | `rm_viewfactor_element_to_perpendicular_rectangle`, `rm_viewfactor_element_to_perpendicular_rectangle_f32` |
| `element_to_coaxial_disk`, `element_to_coaxial_disk_f32` | `rm_viewfactor_element_to_coaxial_disk`, `rm_viewfactor_element_to_coaxial_disk_f32` |
| `element_to_sphere`, `element_to_sphere_f32` | `rm_viewfactor_element_to_sphere`, `rm_viewfactor_element_to_sphere_f32` |
| `parallel_rectangles_offset`, `parallel_rectangles_offset_f32` | `rm_viewfactor_parallel_rectangles_offset`, `rm_viewfactor_parallel_rectangles_offset_f32` |
| `coaxial_cylinders_outer_to_inner`, `coaxial_cylinders_outer_to_inner_f32` | `rm_viewfactor_coaxial_cylinders_outer_to_inner`, `rm_viewfactor_coaxial_cylinders_outer_to_inner_f32` |
| `coaxial_cylinders_inner_to_outer`, `coaxial_cylinders_inner_to_outer_f32` | `rm_viewfactor_coaxial_cylinders_inner_to_outer`, `rm_viewfactor_coaxial_cylinders_inner_to_outer_f32` |
| `coaxial_cylinders_outer_to_self`, `coaxial_cylinders_outer_to_self_f32` | `rm_viewfactor_coaxial_cylinders_outer_to_self`, `rm_viewfactor_coaxial_cylinders_outer_to_self_f32` |
| `coaxial_cylinders_outer_to_end`, `coaxial_cylinders_outer_to_end_f32` | `rm_viewfactor_coaxial_cylinders_outer_to_end`, `rm_viewfactor_coaxial_cylinders_outer_to_end_f32` |
| `annulus_to_coaxial_disk`, `annulus_to_coaxial_disk_f32` | `rm_viewfactor_annulus_to_coaxial_disk`, `rm_viewfactor_annulus_to_coaxial_disk_f32` |
| `annulus_to_coaxial_annulus`, `annulus_to_coaxial_annulus_f32` | `rm_viewfactor_annulus_to_coaxial_annulus`, `rm_viewfactor_annulus_to_coaxial_annulus_f32` |
| `element_to_parallel_rectangle_offset`, `element_to_parallel_rectangle_offset_f32` | `rm_viewfactor_element_to_parallel_rectangle_offset`, `rm_viewfactor_element_to_parallel_rectangle_offset_f32` |
| `element_to_perpendicular_rectangle_offset`, `element_to_perpendicular_rectangle_offset_f32` | `rm_viewfactor_element_to_perpendicular_rectangle_offset`, `rm_viewfactor_element_to_perpendicular_rectangle_offset_f32` |
| `element_to_parallel_disk_offset`, `element_to_parallel_disk_offset_f32` | `rm_viewfactor_element_to_parallel_disk_offset`, `rm_viewfactor_element_to_parallel_disk_offset_f32` |
| `element_to_parallel_annulus_offset`, `element_to_parallel_annulus_offset_f32` | `rm_viewfactor_element_to_parallel_annulus_offset`, `rm_viewfactor_element_to_parallel_annulus_offset_f32` |
| `perpendicular_rectangles_offset`, `perpendicular_rectangles_offset_f32` | `rm_viewfactor_perpendicular_rectangles_offset`, `rm_viewfactor_perpendicular_rectangles_offset_f32` |
| `parallel_rectangles`, `parallel_rectangles_f32` | `rm_viewfactor_parallel_rectangles`, `rm_viewfactor_parallel_rectangles_f32` |
| `perpendicular_rectangles`, `perpendicular_rectangles_f32` | `rm_viewfactor_perpendicular_rectangles`, `rm_viewfactor_perpendicular_rectangles_f32` |
| `reciprocity`, `reciprocity_f32` | `rm_viewfactor_reciprocity`, `rm_viewfactor_reciprocity_f32` |
| `two_surface_exchange`, `two_surface_exchange_f32` | `rm_viewfactor_two_surface_exchange`, `rm_viewfactor_two_surface_exchange_f32` |
| `reradiating_exchange`, `reradiating_exchange_f32` | `rm_viewfactor_reradiating_exchange`, `rm_viewfactor_reradiating_exchange_f32` |
| `sphere_to_coaxial_disk`, `sphere_to_coaxial_disk_f32` | `rm_viewfactor_sphere_to_coaxial_disk`, `rm_viewfactor_sphere_to_coaxial_disk_f32` |
| `sphere_to_rectangle_corner`, `sphere_to_rectangle_corner_f32` | `rm_viewfactor_sphere_to_rectangle_corner`, `rm_viewfactor_sphere_to_rectangle_corner_f32` |
| `concentric_spheres`, `concentric_spheres_f32` | `rm_viewfactor_concentric_spheres`, `rm_viewfactor_concentric_spheres_f32` |
| `sphere_to_parallel_rectangle_offset`, `sphere_to_parallel_rectangle_offset_f32` | `rm_viewfactor_sphere_to_parallel_rectangle_offset`, `rm_viewfactor_sphere_to_parallel_rectangle_offset_f32` |
| `sphere_to_coaxial_annulus`, `sphere_to_coaxial_annulus_f32` | `rm_viewfactor_sphere_to_coaxial_annulus`, `rm_viewfactor_sphere_to_coaxial_annulus_f32` |
| `crossed_strings`, `crossed_strings_f32` | `rm_viewfactor_crossed_strings`, `rm_viewfactor_crossed_strings_f32` |
| `parallel_strips`, `parallel_strips_f32` | `rm_viewfactor_parallel_strips`, `rm_viewfactor_parallel_strips_f32` |
| `strips_common_edge`, `strips_common_edge_f32` | `rm_viewfactor_strips_common_edge`, `rm_viewfactor_strips_common_edge_f32` |
| `parallel_strips_offset`, `parallel_strips_offset_f32` | `rm_viewfactor_parallel_strips_offset`, `rm_viewfactor_parallel_strips_offset_f32` |
| `parallel_cylinders`, `parallel_cylinders_f32` | `rm_viewfactor_parallel_cylinders`, `rm_viewfactor_parallel_cylinders_f32` |
| `concentric_cylinders`, `concentric_cylinders_f32` | `rm_viewfactor_concentric_cylinders`, `rm_viewfactor_concentric_cylinders_f32` |
| `plane_to_tube_row`, `plane_to_tube_row_f32` | `rm_viewfactor_plane_to_tube_row`, `rm_viewfactor_plane_to_tube_row_f32` |
| `strip_to_cylinder`, `strip_to_cylinder_f32` | `rm_viewfactor_strip_to_cylinder`, `rm_viewfactor_strip_to_cylinder_f32` |
| `parallel_cylinders_unequal`, `parallel_cylinders_unequal_f32` | `rm_viewfactor_parallel_cylinders_unequal`, `rm_viewfactor_parallel_cylinders_unequal_f32` |
| `cone_lateral_to_base`, `cone_lateral_to_base_f32` | `rm_viewfactor_cone_lateral_to_base`, `rm_viewfactor_cone_lateral_to_base_f32` |
| `cone_lateral_to_lateral`, `cone_lateral_to_lateral_f32` | `rm_viewfactor_cone_lateral_to_lateral`, `rm_viewfactor_cone_lateral_to_lateral_f32` |
| `frustum_end_to_lateral`, `frustum_end_to_lateral_f32` | `rm_viewfactor_frustum_end_to_lateral`, `rm_viewfactor_frustum_end_to_lateral_f32` |
| `frustum_lateral_to_end`, `frustum_lateral_to_end_f32` | `rm_viewfactor_frustum_lateral_to_end`, `rm_viewfactor_frustum_lateral_to_end_f32` |
| `frustum_lateral_to_lateral`, `frustum_lateral_to_lateral_f32` | `rm_viewfactor_frustum_lateral_to_lateral`, `rm_viewfactor_frustum_lateral_to_lateral_f32` |
| `summation_remainder`, `summation_remainder_f32` | `rm_viewfactor_summation_remainder`, `rm_viewfactor_summation_remainder_f32` |
| `shielded_plates_exchange`, `shielded_plates_exchange_f32` | `rm_viewfactor_shielded_plates_exchange`, `rm_viewfactor_shielded_plates_exchange_f32` |
| `sphere_to_triangle`, `sphere_to_triangle_f32` | `rm_viewfactor_sphere_to_triangle`, `rm_viewfactor_sphere_to_triangle_f32` |
| `gray_enclosure_heat_flows`, `gray_enclosure_heat_flows_f32` | `rm_viewfactor_gray_enclosure_heat_flows`, `rm_viewfactor_gray_enclosure_heat_flows_f32` |
| `polygon_view_factor`, `polygon_view_factor_f32` | `rm_viewfactor_polygon_view_factor`, `rm_viewfactor_polygon_view_factor_f32` |

Result types: `float` (`None` for `gray_enclosure_heat_flows`). Other public names: `Rect`
(fields `x0`, `x1`, `y0`, `y1`), `ErrorKind`, `LibraryNotFoundError`.

Errors: `ViewfactorError` is the base class. Its subclasses are `InvalidInputError`,
`NoValueError`, `NullPointerError`, `PanicError` and `UnknownError`. Fields: `status` (the C code),
`kind`, `kind_name`, `name` (the argument name), `reason`, `position`, and the numeric detail
fields (`None` when not set).

## Numbers with an uncertainty

These APIs are later additions to the historical 45-function audit above.

Plain call and uncertain call side by side (`h` has the attributes `nominal` and `std_dev`):

```python
plain = vf.cylinder_end_to_end(1.0, 2.5)  # a float
result = vf.cylinder_end_to_end(1.0, h)  # value, std_dev and gradient
```

Plain calls do not change.

Each function that has a `_propagate` C form (all except `perpendicular_rectangles_offset`,
`summation_remainder`, `sphere_to_triangle` and `gray_enclosure_heat_flows`) accepts any object
with the attributes `nominal` and `std_dev`, mixed with plain numbers. The plain call is
unchanged: the attributes are looked for only when an argument is not a number. The package does
not import an uncertainty library. The result is `value + sum(g[i] * (x[i] - x[i].nominal))`,
built with the operators of your objects, so correlations between inputs stay. When two inputs
have a `covariance(other)` method, the correlation matrix goes to the C call.

`NearLimitWarning` (a `UserWarning`) names an input that is within two `std_dev` of its range
(a corner gives `std_dev = u + s`). A nominal value outside the range raises the error of the
plain call. A jump (a seam with a step larger than `0.01 u`) raises `NoValueError`, because
each function has one output. A `std_dev` that is negative, infinite or NaN raises
`InvalidInputError` with the name `std_dev`. An uncertain number in an array argument raises
`TypeError`. The Fourier functions of other libraries have no counterpart here.

The [guide for numbers with an uncertainty](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the same example in each language.

## Threads

Calls from several threads are safe. The C library has no state, each call makes its own detail
struct, and `ctypes` releases the interpreter lock during the call.
`python/tests/test_threads.py` runs every fixture call 4 times from 8 threads.

## Equal bits

`python/tests/test_replay.py` replays every native fixture line. Values equal the Rust core bit for
bit; errors carry the same status and argument name.

## Example

[python/examples/example.py](../python/examples/example.py) prints the same lines as the C example.
`python/tests/test_example.py` compares its output with the block below and the block of
[c-api.md](c-api.md).

<!-- expected output of python/examples/example.py -->
```text
opposite: 0.199824895698387
four sides: 0.800175104301613
cube remainder: 1.11022302462516e-16
reciprocity: 0.05
offset rectangles: 0.167210696884375
disks f32: 0.381966
error: 513 kind: 1 position: 1 name: invalid_input field: r_outer reason: must be greater than r_inner
```
