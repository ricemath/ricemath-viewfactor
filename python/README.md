# pyrmathviewfactor

`pyrmathviewfactor` calculates radiation view factors (configuration factors) in Python.
A view factor is the fraction of radiation that leaves one surface and reaches another surface.
The package is for engineers and scientists who calculate radiation heat transfer.
It uses closed-form geometry, Hottel's crossed strings, reciprocity and the enclosure summation rule.

## Install

```sh
pip install pyrmathviewfactor
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
One abi3 wheel for each platform serves all these CPython versions.
The wheel has no runtime dependency.

Read the [install guide](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/python-notes.md).

| Operating system | Architectures |
| --- | --- |
| Linux (manylinux and musllinux) | x86_64, aarch64 |
| macOS | x86_64, arm64 |
| Windows | x64 |

## Example

This example uses a cube with sides of one unit.
It calculates the view factors from one face to the other faces.
Then it sends an incorrect input.

```python
import pyrmathviewfactor as vf

opposite = vf.parallel_rectangles(1.0, 1.0, 1.0)
adjacent = vf.perpendicular_rectangles(1.0, 1.0, 1.0)
print(f"opposite face: {opposite:.6f}")
print(f"adjacent face: {adjacent:.6f}")
print(f"sum of five faces: {opposite + 4 * adjacent:.6f}")

try:
    vf.concentric_spheres(2.0, 1.0)
except vf.InvalidInputError as error:
    print(f"{error.name}: {error.reason}")
```

Output:

```text
opposite face: 0.199825
adjacent face: 0.200044
sum of five faces: 1.000000
r_outer: must be greater than r_inner
```

## What you can calculate

Use one length unit for all lengths in a call, for example metres.
Areas use the square of that unit.
Angles are in radians.
View factors and exchange factors have no unit.
The package does not convert units.
Each function also has an `_f32` form, for example `coaxial_disks_f32`.

### Rectangles

- `parallel_rectangles`: equal rectangles, directly opposed.
- `perpendicular_rectangles`: perpendicular rectangles with a common edge.
- `parallel_rectangles_offset`: parallel rectangles with offsets (two `Rect` values).
- `perpendicular_rectangles_offset`: perpendicular rectangles with offsets (two `Rect` values).

`Rect` holds the bounds `x0`, `x1`, `y0` and `y1` of a rectangle in its plane.

### Disks and annuli

- `coaxial_disks`: disk to a parallel disk on the same axis.
- `disk_to_coaxial_annulus`: disk to a ring on the same axis.
- `annulus_to_coaxial_disk`: ring to a disk on the same axis.
- `annulus_to_coaxial_annulus`: ring to a ring on the same axis.

### Closed cylinders

- `cylinder_end_to_end`: one end to the opposite end.
- `cylinder_end_to_side`: one end to the side.
- `cylinder_side_to_end`: side to one end.
- `cylinder_side_to_self`: side to itself.

### Coaxial cylinders of finite length

- `coaxial_cylinders_outer_to_inner`: outer cylinder to inner cylinder.
- `coaxial_cylinders_inner_to_outer`: inner cylinder to outer cylinder.
- `coaxial_cylinders_outer_to_self`: outer cylinder to itself.
- `coaxial_cylinders_outer_to_end`: outer cylinder to one annular end.

### Differential elements

- `element_to_parallel_rectangle`: to a parallel rectangle, with a corner on its normal.
- `element_to_parallel_rectangle_offset`: to a parallel rectangle with offsets.
- `element_to_perpendicular_rectangle`: to a perpendicular rectangle.
- `element_to_perpendicular_rectangle_offset`: to a perpendicular rectangle with offsets.
- `element_to_coaxial_disk`: to a parallel disk on its normal.
- `element_to_parallel_disk_offset`: to a parallel disk with an offset.
- `element_to_parallel_annulus_offset`: to a parallel ring with an offset.
- `element_to_sphere`: to a sphere on its normal.

### Spheres

- `sphere_to_coaxial_disk`: sphere to a disk.
- `sphere_to_coaxial_annulus`: sphere to a ring.
- `sphere_to_rectangle_corner`: sphere to a rectangle, with a corner on the normal from the center.
- `sphere_to_parallel_rectangle_offset`: sphere to a rectangle with offsets.
- `sphere_to_triangle`: sphere to a triangle.
- `concentric_spheres`: outer sphere to inner sphere.

### Long strips, cylinders and tubes (2D)

- `crossed_strings`: Hottel's crossed-strings rule.
- `parallel_strips`: equal strips, directly opposed.
- `parallel_strips_offset`: parallel strips with an offset.
- `strips_common_edge`: strips with a common edge at an angle.
- `parallel_cylinders`: parallel cylinders with equal radii.
- `parallel_cylinders_unequal`: parallel cylinders with unequal radii.
- `concentric_cylinders`: outer cylinder to inner cylinder.
- `plane_to_tube_row`: plane to a row of tubes.
- `strip_to_cylinder`: strip to a cylinder.

### Enclosure rules and gray surface exchange

- `reciprocity`: the view factor in the reverse direction.
- `summation_remainder`: one minus the sum of the known view factors.
- `two_surface_exchange`: exchange factor of two gray surfaces.
- `reradiating_exchange`: the same, with a third surface that is adiabatic.
- `shielded_plates_exchange`: parallel gray plates with radiation shields.
- `gray_enclosure_heat_flows`: heat flows in a gray enclosure.

All functions return a `float`, except `gray_enclosure_heat_flows`.
That function returns `None` and fills two lists that you supply.
The [API table](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/python.md) lists all public names.

## Errors and number types

`ViewfactorError` is the base class of the calculation errors.

| Exception | Also a subclass of | Meaning |
| --- | --- | --- |
| `InvalidInputError` | `ValueError` | An input is not finite or is outside the domain. |
| `NoValueError` | `ArithmeticError` | The function has no value for these inputs. |
| `NullPointerError` | `ValueError` | A required pointer was null. |
| `PanicError` | `ArithmeticError` | The Rust core panicked. |
| `UnknownError` | `Exception` | The failure has no class. |

Each error has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
`name` is the name of the incorrect argument.
It also has numeric detail fields, which are `None` when not set.
`LibraryNotFoundError` (an `OSError`) means that the package cannot find its native library.

The functions accept real numbers, for example `int`, `float`, `fractions.Fraction` and `decimal.Decimal`.
The package converts each number to a floating-point number.
In the wheel, a `str` or `None` raises `TypeError`.
An `int` that is too large for a `float` raises `OverflowError`.
The functions without this suffix use 64-bit values.
The `_f32` functions take and give 32-bit values, in a Python `float`.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/validation-report.json) covers 26 functions of the Rust core, not all functions.
It has 1,063 fixture rows for each precision: 765 values and 298 error cases.
The reference values are closed forms that mpmath calculates with 70 digits.
The error bound is `|y - o| <= 16 * eps * scale`, where `y` is the result and `o` is the reference.
The `scale` term accounts for cancellation, so the bound is not a relative error for all inputs.

## Rust core

The package calls the Rust crate [`ricemath-viewfactor`](https://crates.io/crates/ricemath-viewfactor).
The wheel holds a compiled module that calls the crate directly.
The package adds no arithmetic, so the results have the same bits as the Rust results.

## Licence

`MIT OR Apache-2.0`
