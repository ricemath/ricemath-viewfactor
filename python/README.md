# pyrmathviewfactor

**Languages:** [Rust](https://github.com/ricemath/ricemath-viewfactor/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-viewfactor/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-viewfactor/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-viewfactor/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-viewfactor/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-viewfactor/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-viewfactor/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-viewfactor/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-viewfactor/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-viewfactor/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-viewfactor/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-viewfactor/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-viewfactor/blob/main/vb/README.md)

When two surfaces are at different temperatures, heat travels between them as radiation. A view factor tells you how much of the radiation that leaves one surface lands on the other. It is a number from 0 (the surfaces cannot see each other) to 1 (the first surface sees only the second one). This library gives that number for many common shapes, such as plates, pipes, balls and boxes. Engineers use it to design ovens, furnaces, boilers, heaters, lamps and spacecraft. Scientists and students use it to check their own work. For example, you have two square walls, each 1 metre by 1 metre, that face each other 1 metre apart. You call `parallel_rectangles` with 1, 1 and 1. The answer is about 0.2. This means that one fifth of the radiation that leaves one wall lands on the other wall. You can use any length unit, but you must use the same unit for all lengths in one call.

## Install

```sh
pip install pyrmathviewfactor
```

The package needs CPython 3.11 or later.
One wheel for each platform serves these Python versions.
A wheel is a package file that you can install.
The wheel has no runtime dependency.

Read the [install guide](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/python-notes.md).

| Operating system | Architectures |
| --- | --- |
| Linux (manylinux and musllinux) | x86_64, aarch64 |
| macOS | x86_64, arm64 |
| Windows | x64 |

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (listed above) | wheel | on PyPI |
| Other systems with Rust (for example FreeBSD, riscv64 or ppc64le) | source package | build from source |
| Free-threaded Python 3.14t on Linux, macOS and Windows | wheel | install with `pip install pyrmathviewfactor`; if the registry does not have this version, build from source |

Import the package with `import pyrmathviewfactor as vf`.

## Quick start

This complete program uses a cube with sides of one metre.

```python
import pyrmathviewfactor as vf

opposite = vf.parallel_rectangles(1.0, 1.0, 1.0)
adjacent = vf.perpendicular_rectangles(1.0, 1.0, 1.0)
print(f"opposite face: {opposite:.6f}")
print(f"adjacent face: {adjacent:.6f}")
print(f"sum of five faces: {opposite + 4 * adjacent:.6f}")
```

Output:

```text
opposite face: 0.199825
adjacent face: 0.200044
sum of five faces: 1.000000
```

This complete program shows an input error.

```python
import pyrmathviewfactor as vf

try:
    vf.concentric_spheres(2.0, 1.0)
except vf.InvalidInputError as error:
    print(f"{error.name}: {error.reason}")
```

Output:

```text
r_outer: must be greater than r_inner
```

## Functions

Use one length unit for all lengths in a call, for example metres.
Areas use the square of that unit.
Angles are in radians: pi radians is a half turn.
View factors and exchange factors have no unit.
The package does not convert units.
A closed form is a formula that gives the result directly.
Reciprocity links opposite directions: `area1 * F12 = area2 * F21`.
The summation rule says that view factors from one surface in an enclosure add up to 1.
Hottel's crossed strings use distances between strip ends to find a view factor.
Coaxial shapes share a centre line.
Concentric shapes share a centre.
An annulus is a flat ring.
A differential element is a very small flat patch.
A strip or a 2D cylinder is so long that its ends do not matter.
An enclosure is a closed space bounded by surfaces.
A gray surface absorbs the same share of radiation at each wavelength.
Its emissivity is the fraction of black-body radiation that it emits at the same temperature.
A black body absorbs all radiation that reaches it.
Diffuse radiation spreads equally in direction after allowing for the angle to the surface.
These functions assume diffuse radiation.
An adiabatic surface has no net heat flow through it.
A solid angle measures how large a target looks from a point.

The `_f32` form in each section has the same input limits and result meaning.
`Sequence` means a sequence such as a list or tuple.
`MutableSequence` means a sequence that you can change, such as a list.

**Rectangles**

- [`parallel_rectangles`](#parallel_rectangles): equal rectangles, directly opposed.
- [`perpendicular_rectangles`](#perpendicular_rectangles): perpendicular rectangles with a common edge.
- [`parallel_rectangles_offset`](#parallel_rectangles_offset): parallel rectangles with offsets (two `Rect` values).
- [`perpendicular_rectangles_offset`](#perpendicular_rectangles_offset): perpendicular rectangles with offsets (two `Rect` values).

**Disks and annuli**

- [`coaxial_disks`](#coaxial_disks): disk to a parallel disk on the same axis.
- [`disk_to_coaxial_annulus`](#disk_to_coaxial_annulus): disk to a ring on the same axis.
- [`annulus_to_coaxial_disk`](#annulus_to_coaxial_disk): ring to a disk on the same axis.
- [`annulus_to_coaxial_annulus`](#annulus_to_coaxial_annulus): ring to a ring on the same axis.

**Closed cylinders**

- [`cylinder_end_to_end`](#cylinder_end_to_end): one end to the opposite end.
- [`cylinder_end_to_side`](#cylinder_end_to_side): one end to the side.
- [`cylinder_side_to_end`](#cylinder_side_to_end): side to one end.
- [`cylinder_side_to_self`](#cylinder_side_to_self): side to itself.

**Coaxial cylinders of finite length**

- [`coaxial_cylinders_outer_to_inner`](#coaxial_cylinders_outer_to_inner): outer cylinder to inner cylinder.
- [`coaxial_cylinders_inner_to_outer`](#coaxial_cylinders_inner_to_outer): inner cylinder to outer cylinder.
- [`coaxial_cylinders_outer_to_self`](#coaxial_cylinders_outer_to_self): outer cylinder to itself.
- [`coaxial_cylinders_outer_to_end`](#coaxial_cylinders_outer_to_end): outer cylinder to one annular end.

**Differential elements**

- [`element_to_parallel_rectangle`](#element_to_parallel_rectangle): to a parallel rectangle, with a corner on its normal.
- [`element_to_parallel_rectangle_offset`](#element_to_parallel_rectangle_offset): to a parallel rectangle with offsets.
- [`element_to_perpendicular_rectangle`](#element_to_perpendicular_rectangle): to a perpendicular rectangle.
- [`element_to_perpendicular_rectangle_offset`](#element_to_perpendicular_rectangle_offset): to a perpendicular rectangle with offsets.
- [`element_to_coaxial_disk`](#element_to_coaxial_disk): to a parallel disk on its normal.
- [`element_to_parallel_disk_offset`](#element_to_parallel_disk_offset): to a parallel disk with an offset.
- [`element_to_parallel_annulus_offset`](#element_to_parallel_annulus_offset): to a parallel ring with an offset.
- [`element_to_sphere`](#element_to_sphere): to a sphere on its normal.

**Spheres**

- [`sphere_to_coaxial_disk`](#sphere_to_coaxial_disk): sphere to a disk.
- [`sphere_to_coaxial_annulus`](#sphere_to_coaxial_annulus): sphere to a ring.
- [`sphere_to_rectangle_corner`](#sphere_to_rectangle_corner): sphere to a rectangle, with a corner on the normal from the center.
- [`sphere_to_parallel_rectangle_offset`](#sphere_to_parallel_rectangle_offset): sphere to a rectangle with offsets.
- [`sphere_to_triangle`](#sphere_to_triangle): sphere to a triangle.
- [`polygon_view_factor`](#polygon_view_factor): two flat polygons in any position.
- [`concentric_spheres`](#concentric_spheres): outer sphere to inner sphere.

**Long strips, cylinders and tubes (2D)**

- [`crossed_strings`](#crossed_strings): Hottel's crossed-strings rule.
- [`parallel_strips`](#parallel_strips): equal strips, directly opposed.
- [`parallel_strips_offset`](#parallel_strips_offset): parallel strips with an offset.
- [`strips_common_edge`](#strips_common_edge): strips with a common edge at an angle.
- [`parallel_cylinders`](#parallel_cylinders): parallel cylinders with equal radii.
- [`parallel_cylinders_unequal`](#parallel_cylinders_unequal): parallel cylinders with unequal radii.
- [`concentric_cylinders`](#concentric_cylinders): outer cylinder to inner cylinder.
- [`plane_to_tube_row`](#plane_to_tube_row): plane to a row of tubes.
- [`strip_to_cylinder`](#strip_to_cylinder): strip to a cylinder.

**Cones and frusta**

- [`cone_lateral_to_base`](#cone_lateral_to_base): cone side to its base.
- [`cone_lateral_to_lateral`](#cone_lateral_to_lateral): cone side to itself.
- [`frustum_end_to_lateral`](#frustum_end_to_lateral): frustum end to its side.
- [`frustum_lateral_to_end`](#frustum_lateral_to_end): frustum side to an end.
- [`frustum_lateral_to_lateral`](#frustum_lateral_to_lateral): frustum side to itself.

**Enclosure rules and gray surface exchange**

- [`reciprocity`](#reciprocity): the view factor in the reverse direction.
- [`summation_remainder`](#summation_remainder): one minus the sum of the known view factors.
- [`two_surface_exchange`](#two_surface_exchange): exchange factor of two gray surfaces.
- [`reradiating_exchange`](#reradiating_exchange): the same, with a third surface that is adiabatic.
- [`shielded_plates_exchange`](#shielded_plates_exchange): parallel gray plates with radiation shields.
- [`gray_enclosure_heat_flows`](#gray_enclosure_heat_flows): heat flows in a gray enclosure.

All functions return a `float`, except `gray_enclosure_heat_flows`.
That function returns `None` and fills two lists that you supply.

### parallel_rectangles

**In plain words:** How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other.

**Call:**

`parallel_rectangles(a: float, b: float, c: float) -> float`

`parallel_rectangles_f32(a: float, b: float, c: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `float` | length | First side of both rectangles. | Finite and greater than 0. |
| `b` | `float` | length | Second side of both rectangles. | Finite and greater than 0. |
| `c` | `float` | length | Distance between the two rectangles. | Finite and greater than 0. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.parallel_rectangles(1.0, 1.0, 1.0):.6f}")
```

Output:

```text
0.199825
```

**Method:** It uses the closed form for equal, directly opposed rectangles, written so that it stays accurate for small and large rectangles.

### perpendicular_rectangles

**In plain words:** How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box.

**Call:**

`perpendicular_rectangles(w: float, h: float, l: float) -> float`

`perpendicular_rectangles_f32(w: float, h: float, l: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `w` | `float` | length | Width of the first rectangle, across the shared edge. | Finite and greater than 0. |
| `h` | `float` | length | Height of the second rectangle, away from the shared edge. | Finite and greater than 0. |
| `l` | `float` | length | Length of the shared edge. | Finite and greater than 0. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.perpendicular_rectangles(1.0, 1.0, 1.0):.6f}")
```

Output:

```text
0.200044
```

**Method:** It uses the closed form for two rectangles with a common edge at a right angle.

### parallel_rectangles_offset

**In plain words:** How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles.

**Call:**

`parallel_rectangles_offset(r1: Rect, r2: Rect, z: float) -> float`

`parallel_rectangles_offset_f32(r1: Rect, r2: Rect, z: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r1` | `Rect` | lengths | Source rectangle in the plane z = 0. | All fields finite; `x0 < x1` and `y0 < y1`. |
| `r2` | `Rect` | lengths | Target rectangle in a parallel plane at distance `z`. | All fields finite; `x0 < x1` and `y0 < y1`. |
| `z` | `float` | length | Distance between the two planes. | Finite and greater than 0. |

`Rect(x0: float, x1: float, y0: float, y1: float)` is an immutable rectangle object.
Its fields are lengths in the same unit:

| Field | Type | Meaning | Limits |
| --- | --- | --- | --- |
| `x0` | `float` | Lower x bound. | Finite; less than `x1`. |
| `x1` | `float` | Upper x bound. | Finite; greater than `x0`. |
| `y0` | `float` | Lower y bound. | Finite; less than `y1`. |
| `y1` | `float` | Upper y bound. | Finite; greater than `y0`. |

The constructor stores these fields. The calculation checks their limits.

**Result:** `float`. The view factor: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(
    f"{vf.parallel_rectangles_offset(vf.Rect(0.0, 1.0, 0.0, 1.0), vf.Rect(0.5, 1.5, 0.0, 1.0), 1.0):.6f}"
)
```

Output:

```text
0.160030
```

**Method:** It adds and subtracts the closed form for corner pieces of the two rectangles.

### perpendicular_rectangles_offset

**In plain words:** How much of the radiation that leaves one rectangle lands on another rectangle in a plane at a right angle? The rectangles can have different sizes and positions.

**Call:**

`perpendicular_rectangles_offset(r1: Rect, r2: Rect) -> float`

`perpendicular_rectangles_offset_f32(r1: Rect, r2: Rect) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r1` | `Rect` | lengths | Source in z = 0; x is distance from the shared plane edge. | Finite ordered bounds; `x0 >= 0`. |
| `r2` | `Rect` | lengths | Target in x = 0; its x fields give z; its y fields give y. | Finite ordered bounds; `x0 >= 0`. |

**Result:** `float`. The view factor from the first surface to the second, from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) when an input is not finite or does not meet the limits in the table. `NoValueError` (`ArithmeticError`) when arithmetic does not give a finite result. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(
    f"{vf.perpendicular_rectangles_offset(vf.Rect(0.0, 1.0, 0.0, 1.0), vf.Rect(0.0, 2.0, 0.5, 1.5)):.6f}"
)
```

Output:

```text
0.160253
```

**Method:** It adds and subtracts 16 corner terms for perpendicular rectangles.

### coaxial_disks

**In plain words:** How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target.

**Call:**

`coaxial_disks(r1: float, r2: float, h: float) -> float`

`coaxial_disks_f32(r1: float, r2: float, h: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r1` | `float` | length | Radius of the first disk. | Finite and greater than 0. |
| `r2` | `float` | length | Radius of the second disk. | Finite and greater than 0. |
| `h` | `float` | length | Distance between the two disks. | Finite and greater than 0. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.coaxial_disks(0.5, 0.3, 1.0):.6f}")
```

Output:

```text
0.068028
```

**Method:** It uses the closed form for two coaxial disks.

### disk_to_coaxial_annulus

**In plain words:** How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle.

**Call:**

`disk_to_coaxial_annulus(r1: float, r_inner: float, r_outer: float, h: float) -> float`

`disk_to_coaxial_annulus_f32(r1: float, r_inner: float, r_outer: float, h: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r1` | `float` | length | Radius of the disk. | Finite and greater than 0. |
| `r_inner` | `float` | length | Inner radius of the ring. | Finite and at least 0. |
| `r_outer` | `float` | length | Outer radius of the ring. | Finite, greater than 0 and greater than `r_inner`. |
| `h` | `float` | length | Distance between the disk and the ring. | Finite and greater than 0. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.disk_to_coaxial_annulus(0.5, 0.2, 0.5, 1.0):.6f}")
```

Output:

```text
0.140377
```

**Method:** It takes the view factor of the disk to a disk of the outer radius and removes the part for a disk of the inner radius.

### annulus_to_coaxial_disk

**In plain words:** How much of the radiation that leaves a flat ring lands on a round plate that faces it on the same centre line?

**Call:**

`annulus_to_coaxial_disk(r_inner: float, r_outer: float, r2: float, h: float) -> float`

`annulus_to_coaxial_disk_f32(r_inner: float, r_outer: float, r2: float, h: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r_inner` | `float` | length | Inner radius. | Finite and at least 0. |
| `r_outer` | `float` | length | Outer radius. | Finite and greater than `r_inner`. |
| `r2` | `float` | length | Target disk radius. | Finite and greater than 0. |
| `h` | `float` | length | Distance between planes, or from sphere centre to target plane. | Finite and greater than 0. |

**Result:** `float`. The view factor from the first surface to the second, from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) when an input is not finite or does not meet the limits in the table. `NoValueError` (`ArithmeticError`) when arithmetic does not give a finite result. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.annulus_to_coaxial_disk(0.2, 0.5, 0.5, 1.0):.6f}")
```

Output:

```text
0.167115
```

**Method:** It subtracts the inner disk contribution from the outer disk contribution and divides by the ring area.

### annulus_to_coaxial_annulus

**In plain words:** How much of the radiation that leaves one flat ring lands on a second ring that faces it on the same centre line?

**Call:**

`annulus_to_coaxial_annulus(r1_inner: float, r1_outer: float, r2_inner: float, r2_outer: float, h: float) -> float`

`annulus_to_coaxial_annulus_f32(r1_inner: float, r1_outer: float, r2_inner: float, r2_outer: float, h: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r1_inner` | `float` | length | Inner radius. | Finite and at least 0. |
| `r1_outer` | `float` | length | Outer radius. | Finite and greater than `r1_inner`. |
| `r2_inner` | `float` | length | Inner radius. | Finite and at least 0. |
| `r2_outer` | `float` | length | Outer radius. | Finite and greater than `r2_inner`. |
| `h` | `float` | length | Distance between planes, or from sphere centre to target plane. | Finite and greater than 0. |

**Result:** `float`. The view factor from the first surface to the second, from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) when an input is not finite or does not meet the limits in the table. `NoValueError` (`ArithmeticError`) when arithmetic does not give a finite result. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.annulus_to_coaxial_annulus(0.2, 0.5, 0.1, 0.4, 1.0):.6f}")
```

Output:

```text
0.104764
```

**Method:** It uses disk subtraction for both rings and weights the source terms by their areas.

### cylinder_end_to_end

**In plain words:** How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity.

**Call:**

`cylinder_end_to_end(r: float, h: float) -> float`

`cylinder_end_to_end_f32(r: float, h: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `float` | length | Radius of the cylinder. | Finite and greater than 0. |
| `h` | `float` | length | Height of the cylinder (distance between the two end disks). | Finite and greater than 0. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.cylinder_end_to_end(1.0, 1.0):.6f}")
```

Output:

```text
0.381966
```

**Method:** It uses the closed form for two coaxial disks of the same radius.

### cylinder_end_to_side

**In plain words:** How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall.

**Call:**

`cylinder_end_to_side(r: float, h: float) -> float`

`cylinder_end_to_side_f32(r: float, h: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `float` | length | Radius of the cylinder. | Finite and greater than 0. |
| `h` | `float` | length | Height of the cylinder (distance between the two end disks). | Finite and greater than 0. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.cylinder_end_to_side(1.0, 1.0):.6f}")
```

Output:

```text
0.618034
```

**Method:** It uses the summation rule: what does not reach the other end reaches the side.

### cylinder_side_to_end

**In plain words:** How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction.

**Call:**

`cylinder_side_to_end(r: float, h: float) -> float`

`cylinder_side_to_end_f32(r: float, h: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `float` | length | Radius of the cylinder. | Finite and greater than 0. |
| `h` | `float` | length | Height of the cylinder (distance between the two end disks). | Finite and greater than 0. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.cylinder_side_to_end(1.0, 1.0):.6f}")
```

Output:

```text
0.309017
```

**Method:** It uses reciprocity with the area of the side and the area of the end.

### cylinder_side_to_self

**In plain words:** How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can.

**Call:**

`cylinder_side_to_self(r: float, h: float) -> float`

`cylinder_side_to_self_f32(r: float, h: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `float` | length | Radius of the cylinder. | Finite and greater than 0. |
| `h` | `float` | length | Height of the cylinder (distance between the two end disks). | Finite and greater than 0. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.cylinder_side_to_self(1.0, 1.0):.6f}")
```

Output:

```text
0.381966
```

**Method:** It uses the summation rule: the side sees itself and the two ends.

### coaxial_cylinders_outer_to_inner

**In plain words:** How much of the radiation that leaves the outer pipe lands on the inner pipe? The two pipes have the same centre line and length.

**Call:**

`coaxial_cylinders_outer_to_inner(r_inner: float, r_outer: float, l: float) -> float`

`coaxial_cylinders_outer_to_inner_f32(r_inner: float, r_outer: float, l: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r_inner` | `float` | length | Inner radius. | Finite and greater than 0. |
| `r_outer` | `float` | length | Outer radius. | Finite and greater than `r_inner`. |
| `l` | `float` | length | Length of both cylinders. | Finite and greater than 0. |

**Result:** `float`. The view factor from the first surface to the second, from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) when an input is not finite or does not meet the limits in the table. `NoValueError` (`ArithmeticError`) when arithmetic does not give a finite result. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.coaxial_cylinders_outer_to_inner(0.1, 0.2, 0.5):.6f}")
```

Output:

```text
0.429440
```

**Method:** It uses the closed form for finite coaxial cylinders.

### coaxial_cylinders_inner_to_outer

**In plain words:** How much of the radiation that leaves the inner pipe lands on the outer pipe? The two pipes have the same centre line and length.

**Call:**

`coaxial_cylinders_inner_to_outer(r_inner: float, r_outer: float, l: float) -> float`

`coaxial_cylinders_inner_to_outer_f32(r_inner: float, r_outer: float, l: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r_inner` | `float` | length | Inner radius. | Finite and greater than 0. |
| `r_outer` | `float` | length | Outer radius. | Finite and greater than `r_inner`. |
| `l` | `float` | length | Length of both cylinders. | Finite and greater than 0. |

**Result:** `float`. The view factor from the first surface to the second, from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) when an input is not finite or does not meet the limits in the table. `NoValueError` (`ArithmeticError`) when arithmetic does not give a finite result. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.coaxial_cylinders_inner_to_outer(0.1, 0.2, 0.5):.6f}")
```

Output:

```text
0.858880
```

**Method:** It uses reciprocity with the outer-to-inner closed form.

### coaxial_cylinders_outer_to_self

**In plain words:** How much of the radiation that leaves the outer pipe lands on the same outer pipe? The two pipes have the same centre line and length.

**Call:**

`coaxial_cylinders_outer_to_self(r_inner: float, r_outer: float, l: float) -> float`

`coaxial_cylinders_outer_to_self_f32(r_inner: float, r_outer: float, l: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r_inner` | `float` | length | Inner radius. | Finite and greater than 0. |
| `r_outer` | `float` | length | Outer radius. | Finite and greater than `r_inner`. |
| `l` | `float` | length | Length of both cylinders. | Finite and greater than 0. |

**Result:** `float`. The view factor from the first surface to the second, from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) when an input is not finite or does not meet the limits in the table. `NoValueError` (`ArithmeticError`) when arithmetic does not give a finite result. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.coaxial_cylinders_outer_to_self(0.1, 0.2, 0.5):.6f}")
```

Output:

```text
0.357046
```

**Method:** It uses the closed form for the outer cylindrical wall with the inner pipe shadow.

### coaxial_cylinders_outer_to_end

**In plain words:** How much of the radiation that leaves the outer pipe lands on one flat ring at an end? The two pipes have the same centre line and length.

**Call:**

`coaxial_cylinders_outer_to_end(r_inner: float, r_outer: float, l: float) -> float`

`coaxial_cylinders_outer_to_end_f32(r_inner: float, r_outer: float, l: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r_inner` | `float` | length | Inner radius. | Finite and greater than 0. |
| `r_outer` | `float` | length | Outer radius. | Finite and greater than `r_inner`. |
| `l` | `float` | length | Length of both cylinders. | Finite and greater than 0. |

**Result:** `float`. The view factor from the first surface to the second, from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) when an input is not finite or does not meet the limits in the table. `NoValueError` (`ArithmeticError`) when arithmetic does not give a finite result. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.coaxial_cylinders_outer_to_end(0.1, 0.2, 0.5):.6f}")
```

Output:

```text
0.106757
```

**Method:** It uses the enclosure summation rule with two equal annular ends.

### element_to_parallel_rectangle

**In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall.

**Call:**

`element_to_parallel_rectangle(a: float, b: float, c: float) -> float`

`element_to_parallel_rectangle_f32(a: float, b: float, c: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `float` | length | First side of the rectangle. | Finite and greater than 0. |
| `b` | `float` | length | Second side of the rectangle. | Finite and greater than 0. |
| `c` | `float` | length | Distance from the patch to the plane of the rectangle. | Finite and greater than 0. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.element_to_parallel_rectangle(1.0, 1.0, 1.0):.6f}")
```

Output:

```text
0.138532
```

**Method:** It uses the closed form for a small element and a parallel rectangle.

### element_to_parallel_rectangle_offset

**In plain words:** How much of the radiation that leaves a small flat patch lands on a parallel rectangle that can be shifted sideways?

**Call:**

`element_to_parallel_rectangle_offset(x0: float, x1: float, y0: float, y1: float, c: float) -> float`

`element_to_parallel_rectangle_offset_f32(x0: float, x1: float, y0: float, y1: float, c: float) -> float`

**Inputs:**

The patch is at the origin and faces +z. The target is in the plane z = c.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x0` | `float` | length | Lower x coordinate. | Finite; less than `x1`. |
| `x1` | `float` | length | Upper x coordinate. | Finite; greater than `x0`. |
| `y0` | `float` | length | Lower y coordinate. | Finite; less than `y1`. |
| `y1` | `float` | length | Upper y coordinate. | Finite; greater than `y0`. |
| `c` | `float` | length | Distance to the target plane. | Finite and greater than 0. |

**Result:** `float`. The view factor from the first surface to the second, from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) when an input is not finite or does not meet the limits in the table. `NoValueError` (`ArithmeticError`) when arithmetic does not give a finite result. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.element_to_parallel_rectangle_offset(-0.5, 0.5, -0.5, 0.5, 1.0):.6f}")
```

Output:

```text
0.239456
```

**Method:** It adds and subtracts four parallel rectangle corner terms.

### element_to_perpendicular_rectangle

**In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall.

**Call:**

`element_to_perpendicular_rectangle(a: float, b: float, c: float) -> float`

`element_to_perpendicular_rectangle_f32(a: float, b: float, c: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `float` | length | Length of the rectangle side that lies in the plane of the patch. | Finite and greater than 0. |
| `b` | `float` | length | Height of the rectangle, away from the plane of the patch. | Finite and greater than 0. |
| `c` | `float` | length | Distance from the patch to the plane of the rectangle. | Finite and greater than 0. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.element_to_perpendicular_rectangle(1.0, 1.0, 1.0):.6f}")
```

Output:

```text
0.055734
```

**Method:** It uses a closed form with two positive terms, so it stays accurate for a low rectangle.

### element_to_perpendicular_rectangle_offset

**In plain words:** How much of the radiation that leaves a small flat patch lands on a rectangle in a plane at a right angle, with shifted edges?

**Call:**

`element_to_perpendicular_rectangle_offset(d: float, y0: float, y1: float, z0: float, z1: float) -> float`

`element_to_perpendicular_rectangle_offset_f32(d: float, y0: float, y1: float, z0: float, z1: float) -> float`

**Inputs:**

The patch is at the origin and faces +z. The target is in the plane x = d. Its y and z bounds set its edges.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `float` | length | Distance from the patch at the origin to the plane x = d. | Finite and greater than 0. |
| `y0` | `float` | length | Lower y coordinate. | Finite; less than `y1`. |
| `y1` | `float` | length | Upper y coordinate. | Finite; greater than `y0`. |
| `z0` | `float` | length | Lower height above the patch plane. | Finite; `0 <= z0 < z1`. |
| `z1` | `float` | length | Upper height above the patch plane. | Finite and greater than `z0`. |

**Result:** `float`. The view factor from the first surface to the second, from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) when an input is not finite or does not meet the limits in the table. `NoValueError` (`ArithmeticError`) when arithmetic does not give a finite result. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.element_to_perpendicular_rectangle_offset(1.0, -0.5, 0.5, 0.0, 1.0):.6f}")
```

Output:

```text
0.071093
```

**Method:** It adds and subtracts four perpendicular rectangle corner terms.

### element_to_coaxial_disk

**In plain words:** How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window.

**Call:**

`element_to_coaxial_disk(r: float, h: float) -> float`

`element_to_coaxial_disk_f32(r: float, h: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `float` | length | Radius of the disk. | Finite and greater than 0. |
| `h` | `float` | length | Distance from the patch to the disk. | Finite and greater than 0. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.element_to_coaxial_disk(1.0, 1.0):.6f}")
```

Output:

```text
0.500000
```

**Method:** It uses the closed form: the square of the ratio r over h, divided by one plus that square.

### element_to_parallel_disk_offset

**In plain words:** How much of the radiation that leaves a small flat patch lands on a parallel round plate whose centre is shifted sideways?

**Call:**

`element_to_parallel_disk_offset(r: float, h: float, e: float) -> float`

`element_to_parallel_disk_offset_f32(r: float, h: float, e: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `float` | length | Disk radius. | Finite and greater than 0. |
| `h` | `float` | length | Distance between planes, or from sphere centre to target plane. | Finite and greater than 0. |
| `e` | `float` | length | Sideways distance from the patch normal to the disk centre. | Finite and at least 0. |

**Result:** `float`. The view factor from the first surface to the second, from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) when an input is not finite or does not meet the limits in the table. `NoValueError` (`ArithmeticError`) when arithmetic does not give a finite result. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.element_to_parallel_disk_offset(0.5, 1.0, 0.25):.6f}")
```

Output:

```text
0.184704
```

**Method:** It uses the closed form for an element and an off-axis parallel disk.

### element_to_parallel_annulus_offset

**In plain words:** How much of the radiation that leaves a small flat patch lands on a parallel ring whose centre is shifted sideways?

**Call:**

`element_to_parallel_annulus_offset(r_inner: float, r_outer: float, h: float, e: float) -> float`

`element_to_parallel_annulus_offset_f32(r_inner: float, r_outer: float, h: float, e: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r_inner` | `float` | length | Inner radius. | Finite and greater than 0. |
| `r_outer` | `float` | length | Outer radius. | Finite and greater than `r_inner`. |
| `h` | `float` | length | Distance between planes, or from sphere centre to target plane. | Finite and greater than 0. |
| `e` | `float` | length | Sideways distance from the patch normal to the ring centre. | Finite and at least 0. |

**Result:** `float`. The view factor from the first surface to the second, from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) when an input is not finite or does not meet the limits in the table. `NoValueError` (`ArithmeticError`) when arithmetic does not give a finite result. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.element_to_parallel_annulus_offset(0.2, 0.5, 1.0, 0.25):.6f}")
```

Output:

```text
0.150342
```

**Method:** It uses a stable difference of the outer and inner off-axis disk forms.

### element_to_sphere

**In plain words:** How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank.

**Call:**

`element_to_sphere(r: float, d: float) -> float`

`element_to_sphere_f32(r: float, d: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `float` | length | Radius of the sphere. | Finite and greater than 0. |
| `d` | `float` | length | Distance from the patch to the centre of the sphere. | Finite and greater than `r` (the patch is outside the ball). |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.element_to_sphere(0.1, 0.5):.6f}")
```

Output:

```text
0.040000
```

**Method:** It uses the closed form: the square of the ratio r over d.

### sphere_to_coaxial_disk

**In plain words:** How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target.

**Call:**

`sphere_to_coaxial_disk(r: float, h: float) -> float`

`sphere_to_coaxial_disk_f32(r: float, h: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `float` | length | Radius of the disk. | Finite and greater than 0. |
| `h` | `float` | length | Distance from the centre of the sphere to the plane of the disk. | Finite and greater than 0. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.sphere_to_coaxial_disk(1.0, 1.0):.6f}")
```

Output:

```text
0.146447
```

**Method:** It uses the closed form for a sphere and a coaxial disk.

### sphere_to_coaxial_annulus

**In plain words:** How much of the radiation that leaves a ball lands on a flat ring whose centre line passes through the ball centre?

**Call:**

`sphere_to_coaxial_annulus(r_inner: float, r_outer: float, h: float) -> float`

`sphere_to_coaxial_annulus_f32(r_inner: float, r_outer: float, h: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r_inner` | `float` | length | Inner radius. | Finite and at least 0. |
| `r_outer` | `float` | length | Outer radius. | Finite and greater than `r_inner`. |
| `h` | `float` | length | Distance between planes, or from sphere centre to target plane. | Finite and greater than 0. |

**Result:** `float`. The view factor from the first surface to the second, from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) when an input is not finite or does not meet the limits in the table. `NoValueError` (`ArithmeticError`) when arithmetic does not give a finite result. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.sphere_to_coaxial_annulus(0.2, 0.5, 1.0):.6f}")
```

Output:

```text
0.043077
```

**Method:** It uses a stable difference of the outer and inner sphere-to-disk forms.

### sphere_to_rectangle_corner

**In plain words:** How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre.

**Call:**

`sphere_to_rectangle_corner(a: float, b: float, h: float) -> float`

`sphere_to_rectangle_corner_f32(a: float, b: float, h: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `float` | length | First side of the rectangle. | Finite and greater than 0. |
| `b` | `float` | length | Second side of the rectangle. | Finite and greater than 0. |
| `h` | `float` | length | Distance from the centre of the sphere to the plane of the rectangle. | Finite and greater than 0. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.sphere_to_rectangle_corner(1.0, 1.0, 1.0):.6f}")
```

Output:

```text
0.041667
```

**Method:** It uses the closed form with an arc tangent for a sphere and a rectangle.

### sphere_to_parallel_rectangle_offset

**In plain words:** How much of the radiation that leaves a ball lands on a rectangle that can be shifted sideways from the ball centre?

**Call:**

`sphere_to_parallel_rectangle_offset(x0: float, x1: float, y0: float, y1: float, h: float) -> float`

`sphere_to_parallel_rectangle_offset_f32(x0: float, x1: float, y0: float, y1: float, h: float) -> float`

**Inputs:**

The sphere centre is at the origin. The target is in the plane z = h.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x0` | `float` | length | Lower x coordinate. | Finite; less than `x1`. |
| `x1` | `float` | length | Upper x coordinate. | Finite; greater than `x0`. |
| `y0` | `float` | length | Lower y coordinate. | Finite; less than `y1`. |
| `y1` | `float` | length | Upper y coordinate. | Finite; greater than `y0`. |
| `h` | `float` | length | Distance to the target plane. | Finite and greater than 0. |

**Result:** `float`. The view factor from the first surface to the second, from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) when an input is not finite or does not meet the limits in the table. `NoValueError` (`ArithmeticError`) when arithmetic does not give a finite result. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.sphere_to_parallel_rectangle_offset(-0.5, 0.5, -0.5, 0.5, 1.0):.6f}")
```

Output:

```text
0.064094
```

**Method:** It adds and subtracts four solid-angle corner terms and divides by four pi.

### sphere_to_triangle

**In plain words:** How much of the radiation that leaves a ball lands on a flat triangle? Give the three corners relative to the ball centre.

**Call:**

`sphere_to_triangle(p0: Sequence[float], p1: Sequence[float], p2: Sequence[float]) -> float`

`sphere_to_triangle_f32(p0: Sequence[float], p1: Sequence[float], p2: Sequence[float]) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p0` | `Sequence[float]` | lengths | Vertex [x, y, z] relative to the sphere centre. | Exactly 3 finite coordinates; triangle has nonzero area; its plane does not pass through the centre. |
| `p1` | `Sequence[float]` | lengths | Vertex [x, y, z] relative to the sphere centre. | Exactly 3 finite coordinates; triangle has nonzero area; its plane does not pass through the centre. |
| `p2` | `Sequence[float]` | lengths | Vertex [x, y, z] relative to the sphere centre. | Exactly 3 finite coordinates; triangle has nonzero area; its plane does not pass through the centre. |

**Result:** `float`. The view factor from the first surface to the second, from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) when an input is not finite or does not meet the limits in the table. `NoValueError` (`ArithmeticError`) when arithmetic does not give a finite result. `ValueError` means that a vertex does not have exactly three coordinates; supply [x, y, z]. `InvalidInputError` (`ValueError`) also means that the triangle has zero area or its plane passes through the centre; correct the vertices. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.sphere_to_triangle([0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [0.0, 1.0, 1.0]):.6f}")
```

Output:

```text
0.027043
```

**Method:** It calculates the unsigned solid angle from the three vertex vectors and divides by four pi.

### polygon_view_factor

**In plain words:** How much of the radiation that leaves one flat polygon lands on another flat polygon, in any position? Give the corners of each polygon in order; the front side is the side from which the corners run counterclockwise.

**Call:**

`polygon_view_factor(a: Sequence[Sequence[float]], b: Sequence[Sequence[float]], flat_tol: float | None, rel_tol: float | None, max_depth: int, max_leaves: int) -> tuple[float, float, float, float, float]`

`polygon_view_factor_f32(a: Sequence[Sequence[float]], b: Sequence[Sequence[float]], flat_tol: float | None, rel_tol: float | None, max_depth: int, max_leaves: int) -> tuple[float, float, float, float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `Sequence[Sequence[float]]` | lengths | Corners [x, y, z] of the first polygon, in order. | At least 3 finite corners; flat; not on one line. |
| `b` | `Sequence[Sequence[float]]` | lengths | Corners [x, y, z] of the second polygon, in order. | At least 3 finite corners; flat; not on one line. If it crosses the plane of the other polygon it must be convex. |
| `flat_tol` | `float | None` | none | Largest distance of a corner from the plane, as a fraction of the largest corner distance. | Greater than 0. Default 1e-8 (1e-4 for f32). |
| `rel_tol` | `float | None` | none | Target absolute error of the result. | Greater than 0. Default 1e-10 (1e-5 for f32). |
| `max_depth` | `int` | none | Largest depth of the bisection of an interval. | 1 to 48. Default 40. |
| `max_leaves` | `int` | none | Largest number of accepted intervals for each edge of the first polygon. | At least 1. Default 2048. |

**Result:** `tuple[float, float, float, float, float]`: `F_ab`, `F_ba`, the area of `a`, the area of `b` and an error estimate. The view factors run from 0 to 1 with no unit. Areas use the square of the length unit.

**Errors:** `InvalidInputError` (`ValueError`) when an input is not finite or does not meet the limits in the table. `NoValueError` (`ArithmeticError`) when a sum is not finite. `ValueError` means that a corner does not have exactly three coordinates; supply [x, y, z].

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

a = [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0]]
b = [[0, 1, 1], [1, 1, 1], [1, 0, 1], [0, 0, 1]]
print(f"{vf.polygon_view_factor(a, b)[0]:.6f}")
```

Output:

```text
0.199825
```

**Method:** It integrates around the edges of both polygons (Stokes' theorem) with an adaptive Gauss-Legendre rule. A polygon that crosses the plane of the other is cut at that plane.

### concentric_spheres

**In plain words:** How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell.

**Call:**

`concentric_spheres(r_inner: float, r_outer: float) -> float`

`concentric_spheres_f32(r_inner: float, r_outer: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r_inner` | `float` | length | Radius of the inner sphere. | Finite and greater than 0. |
| `r_outer` | `float` | length | Radius of the outer sphere. | Finite, greater than 0 and greater than `r_inner`. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit. It is the share of the outer sphere that the inner sphere takes.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.concentric_spheres(0.1, 0.2):.6f}")
```

Output:

```text
0.250000
```

**Method:** It is the ratio of the two areas: the square of the inner radius over the square of the outer radius.

### crossed_strings

**In plain words:** How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides.

**Call:**

`crossed_strings(crossed: float, uncrossed: float, w1: float) -> float`

`crossed_strings_f32(crossed: float, uncrossed: float, w1: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `crossed` | `float` | length | Sum of the lengths of the two crossed strings. | Finite and greater than 0. |
| `uncrossed` | `float` | length | Sum of the lengths of the two uncrossed strings. | Finite and greater than 0. |
| `w1` | `float` | length | Width of the first strip. | Finite and greater than 0. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) when an input is not a finite number greater than 0. `NoValueError` (`ArithmeticError`) when the result is outside the range 0 to 1 (the lengths do not fit one real shape), or is not finite. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.crossed_strings(2.8284271247461903, 2.0, 1.0):.6f}")
```

Output:

```text
0.414214
```

**Method:** It uses the crossed-strings rule of Hottel: crossed minus uncrossed, divided by two times the width.

### parallel_strips

**In plain words:** How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width.

**Call:**

`parallel_strips(w: float, h: float) -> float`

`parallel_strips_f32(w: float, h: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `w` | `float` | length | Width of both strips. | Finite and greater than 0. |
| `h` | `float` | length | Distance between the strips. | Finite and greater than 0. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.parallel_strips(1.0, 1.0):.6f}")
```

Output:

```text
0.414214
```

**Method:** It uses the closed form for two equal, directly opposed strips.

### parallel_strips_offset

**In plain words:** How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips.

**Call:**

`parallel_strips_offset(w1: float, w2: float, s: float, h: float) -> float`

`parallel_strips_offset_f32(w1: float, w2: float, s: float, h: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `w1` | `float` | length | Width of the first strip. | Finite and greater than 0. |
| `w2` | `float` | length | Width of the second strip. | Finite and greater than 0. |
| `s` | `float` | length | Sideways shift of the start of the second strip; it can be negative. | Finite number, any sign. |
| `h` | `float` | length | Distance between the strips. | Finite and greater than 0. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.parallel_strips_offset(1.0, 2.0, 0.5, 1.0):.6f}")
```

Output:

```text
0.444903
```

**Method:** It uses the crossed-strings rule on the four distances between the strip ends.

### strips_common_edge

**In plain words:** How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof.

**Call:**

`strips_common_edge(w1: float, w2: float, angle: float) -> float`

`strips_common_edge_f32(w1: float, w2: float, angle: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `w1` | `float` | length | Width of the first strip. | Finite and greater than 0. |
| `w2` | `float` | length | Width of the second strip. | Finite and greater than 0. |
| `angle` | `float` | radian | Angle between the two strips. | Finite, greater than 0 and less than pi. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.strips_common_edge(1.0, 2.0, 1.5707963267948966):.6f}")
```

Output:

```text
0.381966
```

**Method:** It uses the closed form for two strips with a common edge.

### parallel_cylinders

**In plain words:** How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side.

**Call:**

`parallel_cylinders(r: float, d: float) -> float`

`parallel_cylinders_f32(r: float, d: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `float` | length | Radius of both cylinders. | Finite and greater than 0. |
| `d` | `float` | length | Distance between the two axes. | Finite and at least `2 r` (the pipes may touch, but not overlap). |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.parallel_cylinders(0.1, 0.3):.6f}")
```

Output:

```text
0.110696
```

**Method:** It uses the closed form for two equal cylinders.

### parallel_cylinders_unequal

**In plain words:** How much of the radiation that leaves one long pipe lands on a parallel pipe with a different radius?

**Call:**

`parallel_cylinders_unequal(r1: float, r2: float, d: float) -> float`

`parallel_cylinders_unequal_f32(r1: float, r2: float, d: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r1` | `float` | length | Source cylinder radius. | Finite and greater than 0. |
| `r2` | `float` | length | Target cylinder radius. | Finite and greater than 0. |
| `d` | `float` | length | Distance between the cylinder axes. | Finite and at least `r1 + r2`. |

**Result:** `float`. The view factor from the first surface to the second, from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) when an input is not finite or does not meet the limits in the table. `NoValueError` (`ArithmeticError`) when arithmetic does not give a finite result. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.parallel_cylinders_unequal(0.1, 0.2, 0.5):.6f}")
```

Output:

```text
0.132125
```

**Method:** It uses Hottel's crossed strings with lengths of open and crossed belts around the cylinders.

### cone_lateral_to_base

**In plain words:** How much of the radiation that leaves the inside of a closed cone's sloping side lands on its flat base?

**Call:**

`cone_lateral_to_base(half_angle: float) -> float`

`cone_lateral_to_base_f32(half_angle: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `half_angle` | `float` | radian | Half angle at the apex of the cone. | Finite, greater than 0 and less than `pi / 2`. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit. The view is from the inside of a closed body.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres and the angle is in radians.

```python
import math

import pyrmathviewfactor as vf

print(f"{vf.cone_lateral_to_base(math.pi / 6):.6f}")
```

Output:

```text
0.500000
```

**Method:** It uses the closed form `sin(half_angle)`, from reciprocity and the summation rule.

### cone_lateral_to_lateral

**In plain words:** How much of the radiation that leaves the inside of a closed cone's sloping side lands on the sloping side again?

**Call:**

`cone_lateral_to_lateral(half_angle: float) -> float`

`cone_lateral_to_lateral_f32(half_angle: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `half_angle` | `float` | radian | Half angle at the apex of the cone. | Finite, greater than 0 and less than `pi / 2`. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit. The view is from the inside of a closed body.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres and the angle is in radians.

```python
import math

import pyrmathviewfactor as vf

print(f"{vf.cone_lateral_to_lateral(math.pi / 6):.6f}")
```

Output:

```text
0.500000
```

**Method:** It uses `1 - sin(half_angle)`, from the summation rule.

### frustum_end_to_lateral

**In plain words:** How much of the radiation that leaves one flat end of a closed truncated cone lands on its sloping side?

**Call:**

`frustum_end_to_lateral(r_end: float, r_other: float, h: float) -> float`

`frustum_end_to_lateral_f32(r_end: float, r_other: float, h: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r_end` | `float` | length | Radius of the end disk that is the source. | Finite and greater than 0. |
| `r_other` | `float` | length | Radius of the other end disk. | Finite and greater than 0. |
| `h` | `float` | length | Height of the frustum along its axis. | Finite and greater than 0. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit. The view is from the inside of a closed body.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres and the angle is in radians.

```python
import math

import pyrmathviewfactor as vf

print(f"{vf.frustum_end_to_lateral(0.2, 0.1, 0.3):.6f}")
```

Output:

```text
0.927051
```

**Method:** It subtracts the coaxial disk view factor from 1 (summation rule).

### frustum_lateral_to_end

**In plain words:** How much of the radiation that leaves the sloping side of a closed truncated cone lands on one flat end?

**Call:**

`frustum_lateral_to_end(r_end: float, r_other: float, h: float) -> float`

`frustum_lateral_to_end_f32(r_end: float, r_other: float, h: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r_end` | `float` | length | Radius of the end disk that is the source. | Finite and greater than 0. |
| `r_other` | `float` | length | Radius of the other end disk. | Finite and greater than 0. |
| `h` | `float` | length | Height of the frustum along its axis. | Finite and greater than 0. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit. The view is from the inside of a closed body.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres and the angle is in radians.

```python
import math

import pyrmathviewfactor as vf

print(f"{vf.frustum_lateral_to_end(0.2, 0.1, 0.3):.6f}")
```

Output:

```text
0.390879
```

**Method:** It applies reciprocity to the end-to-side factor, with the area ratio of the surfaces.

### frustum_lateral_to_lateral

**In plain words:** How much of the radiation that leaves the sloping side of a closed truncated cone lands on the sloping side again?

**Call:**

`frustum_lateral_to_lateral(r1: float, r2: float, h: float) -> float`

`frustum_lateral_to_lateral_f32(r1: float, r2: float, h: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r1` | `float` | length | Radius of one end disk. | Finite and greater than 0. |
| `r2` | `float` | length | Radius of the other end disk. | Finite and greater than 0. |
| `h` | `float` | length | Height of the frustum along its axis. | Finite and greater than 0. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit. The view is from the inside of a closed body.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres and the angle is in radians.

```python
import math

import pyrmathviewfactor as vf

print(f"{vf.frustum_lateral_to_lateral(0.2, 0.1, 0.3):.6f}")
```

Output:

```text
0.534470
```

**Method:** It uses the summation rule: 1 minus the factors to both end disks.

### concentric_cylinders

**In plain words:** How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe.

**Call:**

`concentric_cylinders(r_inner: float, r_outer: float) -> float`

`concentric_cylinders_f32(r_inner: float, r_outer: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r_inner` | `float` | length | Radius of the inner cylinder. | Finite and greater than 0. |
| `r_outer` | `float` | length | Radius of the outer cylinder. | Finite, greater than 0 and greater than `r_inner`. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.concentric_cylinders(0.1, 0.2):.6f}")
```

Output:

```text
0.500000
```

**Method:** It is the ratio of the two radii.

### plane_to_tube_row

**In plain words:** How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger.

**Call:**

`plane_to_tube_row(d: float, s: float) -> float`

`plane_to_tube_row_f32(d: float, s: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `float` | length | Outer diameter of one tube. | Finite and greater than 0. |
| `s` | `float` | length | Distance between the centres of two next tubes (the pitch). | Finite and at least `d`. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.plane_to_tube_row(0.05, 0.1):.6f}")
```

Output:

```text
0.657573
```

**Method:** It uses the closed form for one pitch of a tube row.

### strip_to_cylinder

**In plain words:** How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees.

**Call:**

`strip_to_cylinder(r: float, b1: float, b2: float, c: float) -> float`

`strip_to_cylinder_f32(r: float, b1: float, b2: float, c: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `float` | length | Radius of the cylinder. | Finite and greater than 0. |
| `b1` | `float` | length | Start of the strip, measured on the plane from the foot of the pipe axis. | Finite number, any sign. |
| `b2` | `float` | length | End of the strip. | Finite and greater than `b1`. |
| `c` | `float` | length | Distance from the pipe axis to the plane. | Finite and greater than `r`. |

**Result:** `float`. The view factor: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) (with the name of the first bad input) when an input is not a finite number or is outside the range above. `NoValueError` (`ArithmeticError`) when the numbers are valid but the result is not a finite number. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.strip_to_cylinder(0.1, -0.5, 0.5, 0.3):.6f}")
```

Output:

```text
0.206075
```

**Method:** It uses the difference of two arc tangents, divided by the width of the strip.

### reciprocity

**In plain words:** You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas.

**Call:**

`reciprocity(f12: float, a1: float, a2: float) -> float`

`reciprocity_f32(f12: float, a1: float, a2: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f12` | `float` | no unit | View factor from surface 1 to surface 2. | Finite number from 0 to 1. |
| `a1` | `float` | area | Area of surface 1. | Finite and greater than 0. |
| `a2` | `float` | area | Area of surface 2. | Finite and greater than 0. |

**Result:** `float`. The view factor from surface 2 to surface 1: a number from 0 to 1 with no unit.

**Errors:** `InvalidInputError` (`ValueError`) when an input is outside the range above. `NoValueError` (`ArithmeticError`) when the result is greater than 1, because the three inputs do not fit one real shape. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Lengths below are in metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.reciprocity(0.2, 1.0, 2.0):.6f}")
```

Output:

```text
0.100000
```

**Method:** It uses reciprocity: F21 equals F12 times A1 over A2.

### summation_remainder

**In plain words:** You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left.

**Call:**

`summation_remainder(known: Sequence[float]) -> float`

`summation_remainder_f32(known: Sequence[float]) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `known` | `Sequence[float]` | none | View factors from one surface to the other surfaces, one for each surface that you know. | Each is finite and from 0 to 1. The list can be empty. |

**Result:** `float`. The view factor that is left: one minus the sum of the list, as a number from 0 to 1. A sum that is above 1 only by rounding gives 0.

**Errors:** `InvalidInputError` (`ValueError`) when a value in the list is outside 0 to 1. `NoValueError` (`ArithmeticError`) when the sum is clearly greater than 1. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** The factors below have no unit.

```python
import pyrmathviewfactor as vf

print(f"{vf.summation_remainder([0.2, 0.3]):.6f}")
```

Output:

```text
0.500000
```

**Method:** It uses the summation rule: all view factors from one surface in a closed space add up to 1.

### two_surface_exchange

**In plain words:** How strongly do two surfaces exchange radiation when they absorb only part of the radiation that reaches them?

**Call:**

`two_surface_exchange(e1: float, e2: float, a1: float, a2: float, f12: float) -> float`

`two_surface_exchange_f32(e1: float, e2: float, a1: float, a2: float, f12: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e1` | `float` | none | Emissivity of surface 1. | Finite; `0 < e1 <= 1`. |
| `e2` | `float` | none | Emissivity of surface 2. | Finite; `0 < e2 <= 1`. |
| `a1` | `float` | area | Area of surface 1. | Finite and greater than 0. |
| `a2` | `float` | area | Area of surface 2. | Finite and greater than 0. |
| `f12` | `float` | none | Direct view factor from surface 1 to surface 2. | Finite; `0 < f12 <= 1`. |

**Result:** `float`. The exchange factor relative to area `a1`, with no unit. Multiply it by `a1 * (eb1 - eb2)` to get net power from surface 1. Here `eb1` and `eb2` are black-body radiation powers per unit area at the surface temperatures.

**Errors:** `InvalidInputError` (`ValueError`) when an input is not finite or does not meet the limits in the table. `NoValueError` (`ArithmeticError`) when arithmetic does not give a finite result. `NoValueError` (`ArithmeticError`) also means that `f12 * a1 / a2 > 1`; correct the areas or the view factor to describe one real enclosure. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Areas below are in square metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.two_surface_exchange(0.8, 0.6, 1.0, 2.0, 0.5):.6f}")
```

Output:

```text
0.387097
```

**Method:** It adds the two surface resistances and the space resistance, then takes the reciprocal.

### reradiating_exchange

**In plain words:** How strongly do two surfaces exchange radiation when a third surface sends out all the heat that it receives?

**Call:**

`reradiating_exchange(e1: float, e2: float, a1: float, a2: float, f12: float) -> float`

`reradiating_exchange_f32(e1: float, e2: float, a1: float, a2: float, f12: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e1` | `float` | none | Emissivity of surface 1. | Finite; `0 < e1 <= 1`. |
| `e2` | `float` | none | Emissivity of surface 2. | Finite; `0 < e2 <= 1`. |
| `a1` | `float` | area | Area of surface 1. | Finite and greater than 0. |
| `a2` | `float` | area | Area of surface 2. | Finite and greater than 0. |
| `f12` | `float` | none | Direct view factor from surface 1 to surface 2. | Finite; `0 < f12 <= 1`. |

**Result:** `float`. The exchange factor relative to area `a1`, with no unit. Multiply it by `a1 * (eb1 - eb2)` to get net power from surface 1. Here `eb1` and `eb2` are black-body radiation powers per unit area at the surface temperatures.

**Errors:** `InvalidInputError` (`ValueError`) when an input is not finite or does not meet the limits in the table. `NoValueError` (`ArithmeticError`) when arithmetic does not give a finite result. `NoValueError` (`ArithmeticError`) also means that `f12 * a1 / a2 > 1`; correct the areas or the view factor to describe one real enclosure. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Areas below are in square metres.

```python
import pyrmathviewfactor as vf

print(f"{vf.reradiating_exchange(0.8, 0.6, 1.0, 2.0, 0.5):.6f}")
```

Output:

```text
0.579310
```

**Method:** It combines the direct path and the path through the third surface, then adds the surface resistances.

### shielded_plates_exchange

**In plain words:** How much radiation do two large parallel plates exchange when flat shields stand between them? The shields send out all the heat that they receive.

**Call:**

`shielded_plates_exchange(e1: float, e2: float, e_shield: float, shields: int) -> float`

`shielded_plates_exchange_f32(e1: float, e2: float, e_shield: float, shields: int) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e1` | `float` | none | Emissivity of plate 1. | Finite; greater than 0 and at most 1. |
| `e2` | `float` | none | Emissivity of plate 2. | Finite; greater than 0 and at most 1. |
| `e_shield` | `float` | none | Emissivity of both faces of each shield; checked even with no shields. | Finite; greater than 0 and at most 1. |
| `shields` | `int` | count | Number of identical shields. | Integer from 0 to 4294967295. |

**Result:** `float`. The exchange factor, with no unit. Multiply by plate area and the difference of black-body radiation powers per unit area to get net power.

**Errors:** `InvalidInputError` (`ValueError`) when an input is not finite or does not meet the limits in the table. `NoValueError` (`ArithmeticError`) when arithmetic does not give a finite result. `OverflowError` means that `shields` is outside 0 to 4294967295; supply a count in this range. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** The factors below have no unit.

```python
import pyrmathviewfactor as vf

print(f"{vf.shielded_plates_exchange(0.8, 0.6, 0.1, 2):.6f}")
```

Output:

```text
0.025052
```

**Method:** It adds the surface radiation resistances of the plates and shields, then takes the reciprocal.

### gray_enclosure_heat_flows

**In plain words:** How much net heat leaves each wall of a closed space? Give the view factors, areas, surface properties and radiation powers of all walls.

**Call:**

`gray_enclosure_heat_flows(n: int, f: Sequence[float], area: Sequence[float], emissivity: Sequence[float], eb: Sequence[float], work: MutableSequence[float], q: MutableSequence[float]) -> None`

`gray_enclosure_heat_flows_f32(n: int, f: Sequence[float], area: Sequence[float], emissivity: Sequence[float], eb: Sequence[float], work: MutableSequence[float], q: MutableSequence[float]) -> None`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | count | Number of surfaces. | At least 1; sizes must fit the platform integer range. |
| `f` | `Sequence[float]` | none | View factors in row order; includes each surface to itself. | `n*n` finite entries in [0, 1]; each row sum differs from 1 by at most 1/1024. |
| `area` | `Sequence[float]` | area | Area of each surface. | `n` finite positive entries. |
| `emissivity` | `Sequence[float]` | none | Emissivity of each surface. | `n` finite entries greater than 0 and at most 1. |
| `eb` | `Sequence[float]` | power/area | Black-body radiation power per unit area of each surface. | `n` finite nonnegative entries. |
| `work` | `MutableSequence[float]` | mixed | Writable storage used by the calculation; contents are replaced. | At least `n*(n+1)` entries; initial values are ignored. |
| `q` | `MutableSequence[float]` | power | Writable list for the net outward heat flows. | Exactly `n` entries; initial values are ignored. |

**Result:** `None`. The function replaces `q[i]` with net power leaving surface `i`, in the power unit set by `area * eb`. Positive values mean heat leaves the surface. Negative values mean heat enters it. It also replaces `work` with calculation storage; do not use those values as a result. You must supply view factors that obey reciprocity: `area[i] * f[i*n+j] = area[j] * f[j*n+i]`.

**Errors:** `InvalidInputError` (`ValueError`) when an input is not finite or does not meet the limits in the table. `NoValueError` (`ArithmeticError`) when arithmetic does not give a finite result. `NoValueError` (`ArithmeticError`) also means that the balance equations cannot be solved; check the enclosure data and surface properties. `OverflowError` means that `n` or its buffer sizes exceed the platform limit; use a smaller enclosure. Correct the named input to meet the table limits. If valid dimensions cause an arithmetic failure, reduce extreme size ratios. For a 32-bit call, try the 64-bit form. The [number conversion rules](#number-types) and [general exceptions](#errors) also apply.

**Example:** Two walls exchange heat. Areas are in square metres and `eb` values are in watts per square metre. The printed heat flows are in watts.

```python
import pyrmathviewfactor as vf

work = [0.0] * 6
q = [0.0] * 2
vf.gray_enclosure_heat_flows(
    2, [0.0, 1.0, 1.0, 0.0], [1.0, 1.0], [0.8, 0.6], [1000.0, 200.0], work, q
)
print([round(value, 6) for value in q])
```

Output:

```text
[417.391304, -417.391304]
```

Gaussian elimination removes one unknown at a time from a set of equations.
Partial pivoting selects the largest available coefficient for each step.

**Method:** It uses Gaussian elimination with partial pivoting to solve the surface radiation balance.

### concentric_spheres_batch (Rust only)

**In plain words:** The same as `concentric_spheres`, for many pairs of radii in one call. Use it when you have a long list of shells.

This function is in the Rust library only.

### reciprocity_batch (Rust only)

**In plain words:** The same as `reciprocity`, for many triples in one call.

This function is in the Rust library only.

### two_surface_exchange_batch (Rust only)

**In plain words:** The same as `two_surface_exchange`, for many cases in one call.

This function is in the Rust library only.

### batch_kernel (Rust only)

**In plain words:** It tells you which code runs the batch functions. The answer is `scalar`, `avx2`, or `neon`.

This function is in the Rust library only.

## Numbers with an uncertainty

The plain call above does not change. A later call can take objects that have the attributes
`nominal` and `std_dev`, mixed with plain numbers. Here `h` is such an object. Plain call and
uncertain call side by side:

```text
plain = vf.cylinder_end_to_end(1.0, 2.5)  # a float
result = vf.cylinder_end_to_end(1.0, h)  # an object with value, std_dev and gradient
```

Plain calls do not change: the package does not import an uncertainty library and gives the
same type and bits as before. An input near a limit gives `NearLimitWarning`. A bad `std_dev`
raises `InvalidInputError`. See [docs/python.md](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/python.md) for the rules.

The [guide for numbers with an uncertainty](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the same example in each language.

## Errors

`ViewfactorError` is the base class of the calculation errors.

| Exception | Also a subclass of | Meaning |
| --- | --- | --- |
| `InvalidInputError` | `ValueError` | An input is not finite or is outside the domain. |
| `NoValueError` | `ArithmeticError` | The function has no value for these inputs. |
| `NullPointerError` | `ValueError` | Required input storage was absent. |
| `PanicError` | `ArithmeticError` | An unexpected internal failure occurred. |
| `UnknownError` | `Exception` | The failure has no specific class. |

Each error has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
`name` is the name of the incorrect argument when one is identified.
`reason` explains the failure.
`status` is the numeric error code.
`kind` is the error category number, and `kind_name` is its text name.
It also has numeric detail fields, which are `None` when not set.
`LibraryNotFoundError` (`OSError`) means that a required package component is missing. Reinstall a wheel for your platform.

For `InvalidInputError`, correct the named argument.
For `NoValueError`, check that the geometry is possible and the size ratios are not extreme.
For `NullPointerError`, supply all required inputs.
For `PanicError` or `UnknownError`, report the call on the issues page.
`position` is the zero-based argument position, or `None` when absent.
`expected`, `found` and `index` give count or index details.
`expected_value` and `found_value` give numeric details.
A detail is `None` when it is not set.

```python
import pyrmathviewfactor as vf

try:
    vf.concentric_spheres(2.0, 1.0)
except vf.ViewfactorError as error:
    print(error.kind_name, error.name, error.position)
    print(error.reason)
    print(error.expected, error.found, error.index)
    print(error.expected_value, error.found_value)
```

Output:

```text
invalid_input r_outer 1
must be greater than r_inner
None None None
None None
```

## Number types

Use the same function name for Python `float`, `int`, `fractions.Fraction` and
NumPy `float32` inputs. All Python floats use 64-bit arithmetic and keep the same
results as before. If every real input is a NumPy `float32`, the function uses
32-bit arithmetic and returns a Python `float`. NumPy is optional: the package
does not import it. Existing names that end in `_f32` still select 32-bit arithmetic.

Integers and fractions select the ratio form. The current ratio forms return
rounded Python floats; none has an exact result. An exact result, when offered,
would be a `fractions.Fraction`. Each integer must fit a float without losing
its value. Thus `2**53 + 1` raises `ValueError`. A float beside an integer or a
fraction selects the plain form with the same integer checks. A fraction with
zero denominator raises `ZeroDivisionError` when it is made. The numerator and
denominator of a noninteger fraction must each fit a float exactly. `bool` is
refused as a real input. A finite input beyond the range of 32-bit values raises
`OverflowError` in an explicit `_f32` call.

```python
from fractions import Fraction
import pyrmathviewfactor as vf

print(vf.concentric_spheres(1.0, 2.0))
print(vf.concentric_spheres(1, 2))
print(vf.concentric_spheres(Fraction(1, 2), Fraction(1)))
```

Output:

```text
0.25
0.25
0.25
```

With NumPy already imported:

```python
import numpy as np
import pyrmathviewfactor as vf

print(vf.concentric_spheres(np.float32(1), np.float32(2)))
```

Output:

```text
0.25
```

Some forms need structures or caller-owned buffers that the scalar ratio
interface cannot carry. These are the exceptions:

| Functions | Forms not offered | Reason |
| --- | --- | --- |
| `parallel_rectangles_offset`, `summation_remainder` | ratio, integer | The C ratio interface has no entry point for rectangle structures or lists. Structured inputs use checked plain conversions. |
| `perpendicular_rectangles_offset`, `sphere_to_triangle`, `polygon_view_factor` | ratio, integer | The number-form list excludes rectangle structures and point arrays. |
| `gray_enclosure_heat_flows` | automatic f32, ratio, integer | The number-form list excludes forms with output buffers. The existing explicit `_f32` name remains available. |
| `concentric_spheres_batch`, `reciprocity_batch`, `two_surface_exchange_batch` | all | The Python binding uses individual calls and has no output-buffer batch entry point. |

Use the types and argument counts in each signature. Incorrect call arguments
raise `TypeError`. Counts such as `n` and `shields` must be integers. A count
outside its supported range raises `OverflowError`. Use writable lists for
`work` and `q`.

## Accuracy

The package adds no arithmetic to the calculation results.
The [validation report](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/validation-report.json) covers the functions of the Rust core that have reference rows, rather than the full API.
It covers 30 functions with 64-bit values (825 calculated values and 325 error cases) and 29 functions with 32-bit values (802 calculated values and 326 error cases).
The reference formulas were calculated with mpmath at 70 digits.
Independent numerical integration also checked selected cases.
The largest measured error, rounded to three decimal places, was 1.831 times `eps * scale` for 64-bit values and 1.682 times `eps * scale` for 32-bit values.
Here `eps` is the spacing of numbers near 1: `2**-52` or `2**-23`.
`scale` is the reference magnitude or the size of terms that are subtracted.
These figures leave out `polygon_view_factor` and `perpendicular_rectangles_offset` in 64-bit values: their reference rows use a wider bound of their own.
The allowed bound for the other functions was 16 times `eps * scale`.
Subtraction can lose digits when terms are close, so these figures are not a relative-error guarantee for every input.

## Release notes

**0.1.2 (2026-12-14)**

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

**0.1.1 (2026-12-11)**

- First release of `pyrmathviewfactor` on PyPI.
- Includes all functions in 64-bit and 32-bit forms.

Read the [full changelog](https://github.com/ricemath/ricemath-viewfactor/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-viewfactor/issues).
For source builds and technical details, read the [Python guide](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/python.md).

Not in this language: concentric_spheres_batch, reciprocity_batch, two_surface_exchange_batch, batch_kernel

The batch functions are in the Rust library only.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
