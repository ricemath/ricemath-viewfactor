# Ada library

**Languages:** [Rust](https://github.com/ricemath/ricemath-viewfactor/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-viewfactor/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-viewfactor/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-viewfactor/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-viewfactor/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-viewfactor/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-viewfactor/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-viewfactor/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-viewfactor/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#vb)

`ricemath_viewfactor` is a native Ada 2022 library. It gives radiation view factors for rectangles, disks, rings,
cylinders, spheres, strips and tubes, and the relations that use them. It needs no library except the Ada
standard library. It works for `Float` and for `Long_Float`.

A view factor is the share of the radiation that leaves one surface and lands on another surface. It has no unit.

## Install

Make a copy of this repository first. The crate is not in the Alire index yet, so `alr with` needs the path of the copy:

```sh
git clone https://github.com/ricemath/ricemath-viewfactor
```

Then use Alire. In your own crate, add the crate `ricemath_viewfactor` (the name in `ada/alire.toml`) from the copy:

```sh
alr with ricemath_viewfactor --use=path/to/ricemath-viewfactor/ada
```

Or use the project file in `ada/` with `gprbuild`. Build the library, and add it to your own project file:

```sh
gprbuild -P ricemath-viewfactor/ada/ricemath_viewfactor.gpr
```

```ada
with "ricemath-viewfactor/ada/ricemath_viewfactor.gpr";
```

Use Ada 2022 (`-gnat2022`) and a recent GNAT.

## Use

Each function is in a package. The packages for `Long_Float` are named `Ricemath_Viewfactor.Double_<Group>`. The
packages for `Float` are named `Ricemath_Viewfactor.Single_<Group>`. The result type is
`Ricemath_Viewfactor.Double.Result` or `Ricemath_Viewfactor.Single.Result`.

A call returns a `Result`. It never raises an exception for a bad input. Check `Kind` before you read the value:

* `Success`: read `Value`.
* `Invalid_Input`: an input is out of range. `Failure` has the name and the reason.
* `No_Value`: the inputs are valid, but the result cannot be computed. `Failure` has the reason.

`Ricemath_Viewfactor.Display (Failure)` gives the text of an error.

Give all lengths in one unit. Areas use the square of that unit. Angles are in radians. The library does not
convert units. View factors, emissivities and exchange factors have no unit.

`Rect` holds the fields `X0`, `X1`, `Y0` and `Y1` of a rectangle `[X0, X1]` by `[Y0, Y1]`, with `X0 < X1` and
`Y0 < Y1`. `Point` is an array of three coordinates. `Values` is an array of view factors. `Shield_Count` is the
number of shields.

## Functions


### Cylinder_End_To_End

**In plain words:** How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity.

**Call:**

```ada
function Cylinder_End_To_End (R, H : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Cylinder_Enclosure` for `Long_Float` and `Ricemath_Viewfactor.Single_Cylinder_Enclosure` for `Float`.

**Units:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Cylinder_Enclosure;
R : constant Ricemath_Viewfactor.Double.Result := P.Cylinder_End_To_End (1.0, 1.0);
```

### Cylinder_End_To_Side

**In plain words:** How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall.

**Call:**

```ada
function Cylinder_End_To_Side (R, H : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Cylinder_Enclosure` for `Long_Float` and `Ricemath_Viewfactor.Single_Cylinder_Enclosure` for `Float`.

**Units:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Cylinder_Enclosure;
R : constant Ricemath_Viewfactor.Double.Result := P.Cylinder_End_To_Side (1.0, 1.0);
```

### Cylinder_Side_To_End

**In plain words:** How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction.

**Call:**

```ada
function Cylinder_Side_To_End (R, H : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Cylinder_Enclosure` for `Long_Float` and `Ricemath_Viewfactor.Single_Cylinder_Enclosure` for `Float`.

**Units:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Cylinder_Enclosure;
R : constant Ricemath_Viewfactor.Double.Result := P.Cylinder_Side_To_End (1.0, 1.0);
```

### Cylinder_Side_To_Self

**In plain words:** How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can.

**Call:**

```ada
function Cylinder_Side_To_Self (R, H : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Cylinder_Enclosure` for `Long_Float` and `Ricemath_Viewfactor.Single_Cylinder_Enclosure` for `Float`.

**Units:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Cylinder_Enclosure;
R : constant Ricemath_Viewfactor.Double.Result := P.Cylinder_Side_To_Self (1.0, 1.0);
```

### Coaxial_Cylinders_Outer_To_Inner

**In plain words:** How much of the radiation that leaves the inside of the outer pipe lands on the inner pipe? Both pipes share one centre line and one length.

**Call:**

```ada
function Coaxial_Cylinders_Outer_To_Inner (R_Inner, R_Outer, L : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Cylinder_Enclosure` for `Long_Float` and `Ricemath_Viewfactor.Single_Cylinder_Enclosure` for `Float`.

**Units:** `r_inner`, `r_outer` and `l` (length, one unit for all lengths): the radii and the common length. Each is finite and greater than 0, and `r_outer` is greater than `r_inner`.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Cylinder_Enclosure;
R : constant Ricemath_Viewfactor.Double.Result := P.Coaxial_Cylinders_Outer_To_Inner (1.0, 2.0, 1.0);
```

### Coaxial_Cylinders_Inner_To_Outer

**In plain words:** How much of the radiation that leaves the outside of the inner pipe lands on the outer pipe?

**Call:**

```ada
function Coaxial_Cylinders_Inner_To_Outer (R_Inner, R_Outer, L : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Cylinder_Enclosure` for `Long_Float` and `Ricemath_Viewfactor.Single_Cylinder_Enclosure` for `Float`.

**Units:** `r_inner`, `r_outer` and `l` (length, one unit for all lengths): the radii and the common length. Each is finite and greater than 0, and `r_outer` is greater than `r_inner`.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Cylinder_Enclosure;
R : constant Ricemath_Viewfactor.Double.Result := P.Coaxial_Cylinders_Inner_To_Outer (1.0, 2.0, 1.0);
```

### Coaxial_Cylinders_Outer_To_Self

**In plain words:** How much of the radiation that leaves the inside of the outer pipe lands on the outer pipe itself?

**Call:**

```ada
function Coaxial_Cylinders_Outer_To_Self (R_Inner, R_Outer, L : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Cylinder_Enclosure` for `Long_Float` and `Ricemath_Viewfactor.Single_Cylinder_Enclosure` for `Float`.

**Units:** `r_inner`, `r_outer` and `l` (length, one unit for all lengths): the radii and the common length. Each is finite and greater than 0, and `r_outer` is greater than `r_inner`.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Cylinder_Enclosure;
R : constant Ricemath_Viewfactor.Double.Result := P.Coaxial_Cylinders_Outer_To_Self (1.0, 2.0, 1.0);
```

### Coaxial_Cylinders_Outer_To_End

**In plain words:** How much of the radiation that leaves the inside of the outer pipe lands on one of the two end rings?

**Call:**

```ada
function Coaxial_Cylinders_Outer_To_End (R_Inner, R_Outer, L : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Cylinder_Enclosure` for `Long_Float` and `Ricemath_Viewfactor.Single_Cylinder_Enclosure` for `Float`.

**Units:** `r_inner`, `r_outer` and `l` (length, one unit for all lengths): the radii and the common length. Each is finite and greater than 0, and `r_outer` is greater than `r_inner`.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Cylinder_Enclosure;
R : constant Ricemath_Viewfactor.Double.Result := P.Coaxial_Cylinders_Outer_To_End (1.0, 2.0, 1.0);
```

### Coaxial_Disks

**In plain words:** How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target.

**Call:**

```ada
function Coaxial_Disks (R1, R2, H : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Disk_Pairs` for `Long_Float` and `Ricemath_Viewfactor.Single_Disk_Pairs` for `Float`.

**Units:** `r1` (length, one unit for all lengths): Radius of the first disk. Finite and greater than 0. `r2` (length, one unit for all lengths): Radius of the second disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance between the two disks. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Disk_Pairs;
R : constant Ricemath_Viewfactor.Double.Result := P.Coaxial_Disks (1.0, 1.0, 1.0);
```

### Disk_To_Coaxial_Annulus

**In plain words:** How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle.

**Call:**

```ada
function Disk_To_Coaxial_Annulus (R1, R_Inner, R_Outer, H : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Disk_Pairs` for `Long_Float` and `Ricemath_Viewfactor.Single_Disk_Pairs` for `Float`.

**Units:** `r1` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `r_inner` (length, same unit): Inner radius of the ring. Finite and at least 0. `r_outer` (length, one unit for all lengths): Outer radius of the ring. Finite, greater than 0 and greater than `r_inner`. `h` (length, one unit for all lengths): Distance between the disk and the ring. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Disk_Pairs;
R : constant Ricemath_Viewfactor.Double.Result := P.Disk_To_Coaxial_Annulus (1.0, 0.5, 1.5, 1.0);
```

### Annulus_To_Coaxial_Disk

**In plain words:** Annulus to coaxial disk. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```ada
function Annulus_To_Coaxial_Disk (R_Inner, R_Outer, R2, H : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Disk_Pairs` for `Long_Float` and `Ricemath_Viewfactor.Single_Disk_Pairs` for `Float`.

**Units:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` when an input is not finite or is outside its range. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Disk_Pairs;
R : constant Ricemath_Viewfactor.Double.Result := P.Annulus_To_Coaxial_Disk (0.5, 1.5, 1.0, 1.0);
```

### Annulus_To_Coaxial_Annulus

**In plain words:** Annulus to coaxial annulus. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```ada
function Annulus_To_Coaxial_Annulus (R1_Inner, R1_Outer, R2_Inner, R2_Outer, H : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Disk_Pairs` for `Long_Float` and `Ricemath_Viewfactor.Single_Disk_Pairs` for `Float`.

**Units:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` when an input is not finite or is outside its range. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Disk_Pairs;
R : constant Ricemath_Viewfactor.Double.Result := P.Annulus_To_Coaxial_Annulus (0.5, 1.0, 0.5, 1.0, 1.0);
```

### Element_To_Parallel_Rectangle

**In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall.

**Call:**

```ada
function Element_To_Parallel_Rectangle (A, B, C : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Element_Views` for `Long_Float` and `Ricemath_Viewfactor.Single_Element_Views` for `Float`.

**Units:** `a` (length, one unit for all lengths): First side of the rectangle. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of the rectangle. Finite and greater than 0. `c` (length, one unit for all lengths): Distance from the patch to the plane of the rectangle. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Element_Views;
R : constant Ricemath_Viewfactor.Double.Result := P.Element_To_Parallel_Rectangle (1.0, 1.0, 1.0);
```

### Element_To_Perpendicular_Rectangle

**In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall.

**Call:**

```ada
function Element_To_Perpendicular_Rectangle (A, B, C : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Element_Views` for `Long_Float` and `Ricemath_Viewfactor.Single_Element_Views` for `Float`.

**Units:** `a` (length, one unit for all lengths): Length of the rectangle side that lies in the plane of the patch. Finite and greater than 0. `b` (length, one unit for all lengths): Height of the rectangle, away from the plane of the patch. Finite and greater than 0. `c` (length, one unit for all lengths): Distance from the patch to the plane of the rectangle. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Element_Views;
R : constant Ricemath_Viewfactor.Double.Result := P.Element_To_Perpendicular_Rectangle (1.0, 1.0, 1.0);
```

### Element_To_Coaxial_Disk

**In plain words:** How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window.

**Call:**

```ada
function Element_To_Coaxial_Disk (R, H : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Element_Views` for `Long_Float` and `Ricemath_Viewfactor.Single_Element_Views` for `Float`.

**Units:** `r` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the patch to the disk. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Element_Views;
R : constant Ricemath_Viewfactor.Double.Result := P.Element_To_Coaxial_Disk (1.0, 1.0);
```

### Element_To_Sphere

**In plain words:** How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank.

**Call:**

```ada
function Element_To_Sphere (R, D : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Element_Views` for `Long_Float` and `Ricemath_Viewfactor.Single_Element_Views` for `Float`.

**Units:** `r` (length, one unit for all lengths): Radius of the sphere. Finite and greater than 0. `d` (length, one unit for all lengths): Distance from the patch to the centre of the sphere. Finite and greater than `r` (the patch is outside the ball).

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Element_Views;
R : constant Ricemath_Viewfactor.Double.Result := P.Element_To_Sphere (1.0, 2.0);
```

### Element_To_Parallel_Rectangle_Offset

**In plain words:** Element to parallel rectangle offset. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```ada
function Element_To_Parallel_Rectangle_Offset (X0, X1, Y0, Y1, C : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Element_Views` for `Long_Float` and `Ricemath_Viewfactor.Single_Element_Views` for `Float`.

**Units:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` when an input is not finite or is outside its range. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Element_Views;
R : constant Ricemath_Viewfactor.Double.Result := P.Element_To_Parallel_Rectangle_Offset (0.0, 1.0, 0.0, 1.0, 1.0);
```

### Element_To_Perpendicular_Rectangle_Offset

**In plain words:** Element to perpendicular rectangle offset. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```ada
function Element_To_Perpendicular_Rectangle_Offset (D, Y0, Y1, Z0, Z1 : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Element_Views` for `Long_Float` and `Ricemath_Viewfactor.Single_Element_Views` for `Float`.

**Units:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` when an input is not finite or is outside its range. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Element_Views;
R : constant Ricemath_Viewfactor.Double.Result := P.Element_To_Perpendicular_Rectangle_Offset (1.0, 0.0, 1.0, 0.0, 1.0);
```

### Element_To_Parallel_Disk_Offset

**In plain words:** Element to parallel disk offset. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```ada
function Element_To_Parallel_Disk_Offset (R, H, E : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Element_Views` for `Long_Float` and `Ricemath_Viewfactor.Single_Element_Views` for `Float`.

**Units:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` when an input is not finite or is outside its range. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Element_Views;
R : constant Ricemath_Viewfactor.Double.Result := P.Element_To_Parallel_Disk_Offset (1.0, 1.0, 0.5);
```

### Element_To_Parallel_Annulus_Offset

**In plain words:** Element to parallel annulus offset. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```ada
function Element_To_Parallel_Annulus_Offset (R_Inner, R_Outer, H, E : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Element_Views` for `Long_Float` and `Ricemath_Viewfactor.Single_Element_Views` for `Float`.

**Units:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` when an input is not finite or is outside its range. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Element_Views;
R : constant Ricemath_Viewfactor.Double.Result := P.Element_To_Parallel_Annulus_Offset (0.5, 1.0, 1.0, 0.5);
```

### Parallel_Rectangles_Offset

**In plain words:** How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles.

**Call:**

```ada
function Parallel_Rectangles_Offset (R1, R2 : Rect;
```

The package is `Ricemath_Viewfactor.Double_Offset_Rectangles` for `Long_Float` and `Ricemath_Viewfactor.Single_Offset_Rectangles` for `Float`.

**Units:** `r1` (`Rect`, lengths in one unit): First rectangle, given by the corners `x0`, `x1`, `y0`, `y1`. All four are finite, with `x0 < x1` and `y0 < y1`. `r2` (`Rect`): Second rectangle, with the same rules as `r1`. It lies in a plane parallel to the first. `z` (length, one unit for all lengths): Distance between the two planes. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Offset_Rectangles;
Square : constant Ricemath_Viewfactor.Double.Rect := (0.0, 1.0, 0.0, 1.0);
R : constant Ricemath_Viewfactor.Double.Result := P.Parallel_Rectangles_Offset (Square, Square, 1.0);
```

### Perpendicular_Rectangles_Offset

**In plain words:** Perpendicular rectangles offset. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```ada
function Perpendicular_Rectangles_Offset (R1, R2 : Rect) return Result;
```

The package is `Ricemath_Viewfactor.Double_Offset_Rectangles` for `Long_Float` and `Ricemath_Viewfactor.Single_Offset_Rectangles` for `Float`.

**Units:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` when an input is not finite or is outside its range. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Offset_Rectangles;
Square : constant Ricemath_Viewfactor.Double.Rect := (0.0, 1.0, 0.0, 1.0);
R : constant Ricemath_Viewfactor.Double.Result := P.Perpendicular_Rectangles_Offset (Square, Square);
```

### Parallel_Rectangles

**In plain words:** How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other.

**Call:**

```ada
function Parallel_Rectangles (A, B, C : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Rectangle_Pairs` for `Long_Float` and `Ricemath_Viewfactor.Single_Rectangle_Pairs` for `Float`.

**Units:** `a` (length, one unit for all lengths): First side of both rectangles. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of both rectangles. Finite and greater than 0. `c` (length, one unit for all lengths): Distance between the two rectangles. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Rectangle_Pairs;
R : constant Ricemath_Viewfactor.Double.Result := P.Parallel_Rectangles (1.0, 1.0, 1.0);
```

### Perpendicular_Rectangles

**In plain words:** How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box.

**Call:**

```ada
function Perpendicular_Rectangles (W, H, L : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Rectangle_Pairs` for `Long_Float` and `Ricemath_Viewfactor.Single_Rectangle_Pairs` for `Float`.

**Units:** `w` (length, one unit for all lengths): Width of the first rectangle, across the shared edge. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the second rectangle, away from the shared edge. Finite and greater than 0. `l` (length, one unit for all lengths): Length of the shared edge. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Rectangle_Pairs;
R : constant Ricemath_Viewfactor.Double.Result := P.Perpendicular_Rectangles (1.0, 1.0, 1.0);
```

### Reciprocity

**In plain words:** You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas.

**Call:**

```ada
function Reciprocity (F12, A1, A2 : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Relations` for `Long_Float` and `Ricemath_Viewfactor.Single_Relations` for `Float`.

**Units:** `f12` (no unit): View factor from surface 1 to surface 2. Finite number from 0 to 1. `a1` (area, any unit; same unit as `a2`): Area of surface 1. Finite and greater than 0. `a2` (area): Area of surface 2. Finite and greater than 0.

**Result:** The view factor from surface 2 to surface 1: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` when an input is outside the range above. `No_Value` when the result is greater than 1, because the three inputs do not fit one real shape.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Relations;
R : constant Ricemath_Viewfactor.Double.Result := P.Reciprocity (0.2, 1.0, 2.0);
```

### Summation_Remainder

**In plain words:** You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left.

**Call:**

```ada
function Summation_Remainder (Known : Values) return Result;
```

The package is `Ricemath_Viewfactor.Double_Relations` for `Long_Float` and `Ricemath_Viewfactor.Single_Relations` for `Float`.

**Units:** `known` (list of numbers, no unit): View factors from one surface to the other surfaces, one for each surface that you know. Each is finite and from 0 to 1. The list can be empty.

**Result:** The view factor that is left: one minus the sum of the list, as a number from 0 to 1. A sum that is above 1 only by rounding gives 0. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` when a value in the list is outside 0 to 1. `No_Value` when the sum is clearly greater than 1.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Relations;
R : constant Ricemath_Viewfactor.Double.Result := P.Summation_Remainder (P.Values'(0.2, 0.3));
```

### Two_Surface_Exchange

**In plain words:** Two surface exchange. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```ada
function Two_Surface_Exchange (E1, E2, A1, A2, F12 : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Relations` for `Long_Float` and `Ricemath_Viewfactor.Single_Relations` for `Float`.

**Units:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` when an input is not finite or is outside its range. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Relations;
R : constant Ricemath_Viewfactor.Double.Result := P.Two_Surface_Exchange (0.8, 0.8, 1.0, 1.0, 0.5);
```

### Reradiating_Exchange

**In plain words:** Reradiating exchange. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```ada
function Reradiating_Exchange (E1, E2, A1, A2, F12 : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Relations` for `Long_Float` and `Ricemath_Viewfactor.Single_Relations` for `Float`.

**Units:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` when an input is not finite or is outside its range. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Relations;
R : constant Ricemath_Viewfactor.Double.Result := P.Reradiating_Exchange (0.8, 0.8, 1.0, 1.0, 0.5);
```

### Shielded_Plates_Exchange

**In plain words:** Shielded plates exchange. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```ada
function Shielded_Plates_Exchange (E1, E2, E_Shield : Real;
```

The package is `Ricemath_Viewfactor.Double_Relations` for `Long_Float` and `Ricemath_Viewfactor.Single_Relations` for `Float`.

**Units:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` when an input is not finite or is outside its range. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Relations;
R : constant Ricemath_Viewfactor.Double.Result := P.Shielded_Plates_Exchange (0.8, 0.8, 0.1, 2);
```

### Gray_Enclosure_Heat_Flows

**In plain words:** Heat flow in a closed gray enclosure. It solves the radiosity equations of all surfaces at once and gives the net heat flow of each surface.

**Call:**

```ada
function Gray_Enclosure_Heat_Flows
  (F, Area, Emissivity, Eb : Values; Q : out Values) return Result;
```

The package is `Ricemath_Viewfactor.Double_Relations` for `Long_Float` and `Ricemath_Viewfactor.Single_Relations` for `Float`. The number of surfaces `n` is `Area'Length`. `F` holds the view factors row by row, so it has `n*n` entries. `Q` has `n` entries and is set only on success.

**Units:** Each row of `F` is a view factor, a number from 0 to 1 whose row sums to 1 within 2**-10. Areas are greater than 0 and use one area unit. Emissivities are in (0, 1]. Each `Eb` is a finite number that is not negative. `Q` has the units of `Eb` times the units of area.

**Result:** The `Result` holds the value 0 on success. The heat flows are in `Q`.

**Errors:** `Invalid_Input` names the first bad input, in the order `n`, `f`, `area`, `emissivity`, `eb`, `q`. `No_Value` when the system has a zero pivot or a result is not a finite number.

**Example:**

```ada
declare
   F    : constant Values := [0.0, 1.0, 1.0, 0.0];
   Area : constant Values := [1.0, 1.0];
   E    : constant Values := [1.0, 1.0];
   Eb   : constant Values := [1000.0, 500.0];
   Q    : Values (1 .. 2);
   R    : constant Ricemath_Viewfactor.Double.Result :=
     P.Gray_Enclosure_Heat_Flows (F, Area, E, Eb, Q);
begin
   null;
end;
```

### Sphere_To_Coaxial_Disk

**In plain words:** How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target.

**Call:**

```ada
function Sphere_To_Coaxial_Disk (R, H : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Sphere_Views` for `Long_Float` and `Ricemath_Viewfactor.Single_Sphere_Views` for `Float`.

**Units:** `r` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the centre of the sphere to the plane of the disk. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Sphere_Views;
R : constant Ricemath_Viewfactor.Double.Result := P.Sphere_To_Coaxial_Disk (1.0, 2.0);
```

### Sphere_To_Rectangle_Corner

**In plain words:** How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre.

**Call:**

```ada
function Sphere_To_Rectangle_Corner (A, B, H : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Sphere_Views` for `Long_Float` and `Ricemath_Viewfactor.Single_Sphere_Views` for `Float`.

**Units:** `a` (length, one unit for all lengths): First side of the rectangle. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of the rectangle. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the centre of the sphere to the plane of the rectangle. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Sphere_Views;
R : constant Ricemath_Viewfactor.Double.Result := P.Sphere_To_Rectangle_Corner (1.0, 1.0, 1.0);
```

### Concentric_Spheres

**In plain words:** How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell.

**Call:**

```ada
function Concentric_Spheres (R_Inner, R_Outer : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Sphere_Views` for `Long_Float` and `Ricemath_Viewfactor.Single_Sphere_Views` for `Float`.

**Units:** `r_inner` (length, one unit for all lengths): Radius of the inner sphere. Finite and greater than 0. `r_outer` (length, one unit for all lengths): Radius of the outer sphere. Finite, greater than 0 and greater than `r_inner`.

**Result:** The view factor: a number from 0 to 1 with no unit. It is the share of the outer sphere that the inner sphere takes. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Sphere_Views;
R : constant Ricemath_Viewfactor.Double.Result := P.Concentric_Spheres (1.0, 2.0);
```

### Sphere_To_Parallel_Rectangle_Offset

**In plain words:** Sphere to parallel rectangle offset. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```ada
function Sphere_To_Parallel_Rectangle_Offset (X0, X1, Y0, Y1, H : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Sphere_Views` for `Long_Float` and `Ricemath_Viewfactor.Single_Sphere_Views` for `Float`.

**Units:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` when an input is not finite or is outside its range. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Sphere_Views;
R : constant Ricemath_Viewfactor.Double.Result := P.Sphere_To_Parallel_Rectangle_Offset (0.0, 1.0, 0.0, 1.0, 1.0);
```

### Sphere_To_Coaxial_Annulus

**In plain words:** Sphere to coaxial annulus. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```ada
function Sphere_To_Coaxial_Annulus (R_Inner, R_Outer, H : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Sphere_Views` for `Long_Float` and `Ricemath_Viewfactor.Single_Sphere_Views` for `Float`.

**Units:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` when an input is not finite or is outside its range. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Sphere_Views;
R : constant Ricemath_Viewfactor.Double.Result := P.Sphere_To_Coaxial_Annulus (0.5, 1.0, 1.0);
```

### Sphere_To_Triangle

**In plain words:** Sphere to triangle. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```ada
function Sphere_To_Triangle (P0, P1, P2 : Point) return Result;
```

The package is `Ricemath_Viewfactor.Double_Sphere_Views` for `Long_Float` and `Ricemath_Viewfactor.Single_Sphere_Views` for `Float`.

**Units:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` when an input is not finite or is outside its range. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Sphere_Views;
R : constant Ricemath_Viewfactor.Double.Result := P.Sphere_To_Triangle (P.Point'(1.0, 0.0, 0.0), P.Point'(0.0, 1.0, 0.0), P.Point'(0.0, 0.0, 1.0));
```

### Crossed_Strings

**In plain words:** How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides.

**Call:**

```ada
function Crossed_Strings (Crossed, Uncrossed, W1 : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Strips_2D` for `Long_Float` and `Ricemath_Viewfactor.Single_Strips_2D` for `Float`.

**Units:** `crossed` (length, one unit for all lengths): Sum of the lengths of the two crossed strings. Finite and greater than 0. `uncrossed` (length, one unit for all lengths): Sum of the lengths of the two uncrossed strings. Finite and greater than 0. `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` when an input is not a finite number greater than 0. `No_Value` when the result is outside the range 0 to 1 (the lengths do not fit one real shape), or is not finite.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Strips_2D;
R : constant Ricemath_Viewfactor.Double.Result := P.Crossed_Strings (3.0, 2.0, 1.0);
```

### Parallel_Strips

**In plain words:** How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width.

**Call:**

```ada
function Parallel_Strips (W, H : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Strips_2D` for `Long_Float` and `Ricemath_Viewfactor.Single_Strips_2D` for `Float`.

**Units:** `w` (length, one unit for all lengths): Width of both strips. Finite and greater than 0. `h` (length, one unit for all lengths): Distance between the strips. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Strips_2D;
R : constant Ricemath_Viewfactor.Double.Result := P.Parallel_Strips (1.0, 1.0);
```

### Strips_Common_Edge

**In plain words:** How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof.

**Call:**

```ada
function Strips_Common_Edge (W1, W2, Angle : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Strips_2D` for `Long_Float` and `Ricemath_Viewfactor.Single_Strips_2D` for `Float`.

**Units:** `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0. `w2` (length, one unit for all lengths): Width of the second strip. Finite and greater than 0. `angle` (radian): Angle between the two strips. Finite, greater than 0 and less than pi.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Strips_2D;
R : constant Ricemath_Viewfactor.Double.Result := P.Strips_Common_Edge (1.0, 1.0, 1.5707963);
```

### Parallel_Strips_Offset

**In plain words:** How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips.

**Call:**

```ada
function Parallel_Strips_Offset (W1, W2, S, H : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Strips_2D` for `Long_Float` and `Ricemath_Viewfactor.Single_Strips_2D` for `Float`.

**Units:** `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0. `w2` (length, one unit for all lengths): Width of the second strip. Finite and greater than 0. `s` (length, same unit as the other lengths): Sideways shift of the start of the second strip; it can be negative. Finite number, any sign. `h` (length, one unit for all lengths): Distance between the strips. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Strips_2D;
R : constant Ricemath_Viewfactor.Double.Result := P.Parallel_Strips_Offset (1.0, 1.0, 0.5, 1.0);
```

### Parallel_Cylinders

**In plain words:** How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side.

**Call:**

```ada
function Parallel_Cylinders (R, D : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Tubes_2D` for `Long_Float` and `Ricemath_Viewfactor.Single_Tubes_2D` for `Float`.

**Units:** `r` (length, one unit for all lengths): Radius of both cylinders. Finite and greater than 0. `d` (length, one unit for all lengths): Distance between the two axes. Finite and at least `2 r` (the pipes may touch, but not overlap).

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Tubes_2D;
R : constant Ricemath_Viewfactor.Double.Result := P.Parallel_Cylinders (1.0, 3.0);
```

### Concentric_Cylinders

**In plain words:** How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe.

**Call:**

```ada
function Concentric_Cylinders (R_Inner, R_Outer : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Tubes_2D` for `Long_Float` and `Ricemath_Viewfactor.Single_Tubes_2D` for `Float`.

**Units:** `r_inner` (length, one unit for all lengths): Radius of the inner cylinder. Finite and greater than 0. `r_outer` (length, one unit for all lengths): Radius of the outer cylinder. Finite, greater than 0 and greater than `r_inner`.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Tubes_2D;
R : constant Ricemath_Viewfactor.Double.Result := P.Concentric_Cylinders (1.0, 2.0);
```

### Plane_To_Tube_Row

**In plain words:** How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger.

**Call:**

```ada
function Plane_To_Tube_Row (D, S : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Tubes_2D` for `Long_Float` and `Ricemath_Viewfactor.Single_Tubes_2D` for `Float`.

**Units:** `d` (length, one unit for all lengths): Outer diameter of one tube. Finite and greater than 0. `s` (length, one unit for all lengths): Distance between the centres of two next tubes (the pitch). Finite and at least `d`.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Tubes_2D;
R : constant Ricemath_Viewfactor.Double.Result := P.Plane_To_Tube_Row (1.0, 3.0);
```

### Strip_To_Cylinder

**In plain words:** How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees.

**Call:**

```ada
function Strip_To_Cylinder (R, B1, B2, C : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Tubes_2D` for `Long_Float` and `Ricemath_Viewfactor.Single_Tubes_2D` for `Float`.

**Units:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `b1` (length, same unit as the other lengths): Start of the strip, measured on the plane from the foot of the pipe axis. Finite number, any sign. `b2` (length, same unit as the other lengths): End of the strip. Finite and greater than `b1`. `c` (length, one unit for all lengths): Distance from the pipe axis to the plane. Finite and greater than `r`.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Tubes_2D;
R : constant Ricemath_Viewfactor.Double.Result := P.Strip_To_Cylinder (1.0, 0.0, 1.0, 3.0);
```

### Parallel_Cylinders_Unequal

**In plain words:** Parallel cylinders unequal. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```ada
function Parallel_Cylinders_Unequal (R1, R2, D : Real) return Result;
```

The package is `Ricemath_Viewfactor.Double_Tubes_2D` for `Long_Float` and `Ricemath_Viewfactor.Single_Tubes_2D` for `Float`.

**Units:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit. The `Result` holds it in `Value`.

**Errors:** `Invalid_Input` when an input is not finite or is outside its range. `No_Value` when the numbers are valid but the result is not a finite number.

**Example:**

```ada
package P renames Ricemath_Viewfactor.Double_Tubes_2D;
R : constant Ricemath_Viewfactor.Double.Result := P.Parallel_Cylinders_Unequal (1.0, 2.0, 4.0);
```

Not in this language: gray_enclosure_heat_flows, concentric_spheres_batch, reciprocity_batch, two_surface_exchange_batch, batch_kernel

### Cone_Lateral_To_Base
The inside of a closed cone: the share from the side wall to the base disk.\
**Call:** `Cone_Lateral_To_Base (Half_Angle)` from `Ricemath_Viewfactor.Double_Cones` or `Single_Cones`.\
**Units:** The half angle at the apex is in radians, above 0 and below pi/2. The result has no unit.

**Errors:** `Invalid_Input` names the first bad input. `No_Value` marks a result that is not finite.\
**Example:** `Ricemath_Viewfactor.Double_Cones.Cone_Lateral_To_Base (0.5)`
### Cone_Lateral_To_Lateral
The inside of a closed cone: the share from the side wall to itself.\
**Call:** `Cone_Lateral_To_Lateral (Half_Angle)` from `Ricemath_Viewfactor.Double_Cones` or `Single_Cones`.\
**Units:** The half angle at the apex is in radians, above 0 and below pi/2. The result has no unit.

**Errors:** `Invalid_Input` names the first bad input. `No_Value` marks a result that is not finite.\
**Example:** `Ricemath_Viewfactor.Double_Cones.Cone_Lateral_To_Lateral (0.5)`
### Frustum_End_To_Lateral
The inside of a closed frustum: the share from one end disk to the side wall.\
**Call:** `Frustum_End_To_Lateral (R_End, R_Other, H)` from `Ricemath_Viewfactor.Double_Cones` or `Single_Cones`.\
**Units:** The radii and the axial height use one length unit and are above 0. The result has no unit.

**Errors:** `Invalid_Input` names the first bad input. `No_Value` marks a result that is not finite.\
**Example:** `Ricemath_Viewfactor.Double_Cones.Frustum_End_To_Lateral (1.0, 2.0, 1.0)`
### Frustum_Lateral_To_End
The inside of a closed frustum: the share from the side wall to one end disk.\
**Call:** `Frustum_Lateral_To_End (R_End, R_Other, H)` from `Ricemath_Viewfactor.Double_Cones` or `Single_Cones`.\
**Units:** The radii and the axial height use one length unit and are above 0. The result has no unit.

**Errors:** `Invalid_Input` names the first bad input. `No_Value` marks a result that is not finite.\
**Example:** `Ricemath_Viewfactor.Double_Cones.Frustum_Lateral_To_End (1.0, 2.0, 1.0)`
### Frustum_Lateral_To_Lateral
The inside of a closed frustum: the share from the side wall to itself.\
**Call:** `Frustum_Lateral_To_Lateral (R1, R2, H)` from `Ricemath_Viewfactor.Double_Cones` or `Single_Cones`.\
**Units:** The radii and the axial height use one length unit and are above 0. The result has no unit.

**Errors:** `Invalid_Input` names the first bad input. `No_Value` marks a result that is not finite.\
**Example:** `Ricemath_Viewfactor.Double_Cones.Frustum_Lateral_To_Lateral (1.0, 2.0, 1.0)`
### Polygon_View_Factor
The view factor between two flat polygons in any position, by contour integration. Nothing between the two polygons is taken into account.\
**Call:** `Polygon_View_Factor (A, B, Work, Options)` from `Ricemath_Viewfactor.Double_Polygons` or `Single_Polygons`. `A` and `B` are `Point_Array` values of corner points in order; the front is the side from which the corners run counterclockwise. `Work` is a `Point_Array` of at least `Polygon_Work_Len (A'Length, B'Length)` points. The result has `F_Ab`, `F_Ba`, `Area_A`, `Area_B` and `Error_Estimate`.\
**Units:** All coordinates use one length unit. The areas are in its square. The view factors and the error estimate have no unit. A polygon that crosses the plane of the other is cut at the plane (convex only). Polygons that face away from each other give 0.

**Errors:** `Invalid_Input` names `a` or `b` (fewer than 3 corners, a value that is not finite, no area, not flat, or not convex and crossing the plane of the other), `work` (too short) or `options`. `No_Value` marks a sum that is not finite.\
**Example:** `Ricemath_Viewfactor.Double_Polygons.Polygon_View_Factor (A, B, Work, Default_Options)` for two unit squares at distance 1 that face each other gives `F_Ab` = 0.19982489569838738.
### Default_Options
The settings of `Polygon_View_Factor`.\
**Call:** `Default_Options` from `Ricemath_Viewfactor.Double_Polygons` or `Single_Polygons`. The result has `Flat_Tol`, `Rel_Tol`, `Max_Depth` and `Max_Leaves`.\
**Units:** `Flat_Tol` and `Rel_Tol` have no unit. `Long_Float`: 1.0E-8 and 1.0E-10. `Float`: 1.0E-4 and 1.0E-5. `Max_Depth` is 40 and `Max_Leaves` is 2048.

**Errors:** None. `Polygon_View_Factor` reports `Invalid_Input` named `options` for a tolerance that is not above 0, `Max_Depth` outside 1 to 48 or `Max_Leaves` of 0.\
**Example:** `Ricemath_Viewfactor.Double_Polygons.Default_Options.Max_Depth` gives 40.
### Polygon_Work_Len
The number of work points that `Polygon_View_Factor` needs.\
**Call:** `Polygon_Work_Len (Na, Nb)` from `Ricemath_Viewfactor.Double_Polygons` or `Single_Polygons`. `Na` and `Nb` are the corner counts.\
**Units:** The result is a count of points: `Na + Nb + 2`.

**Errors:** None.\
**Example:** `Ricemath_Viewfactor.Double_Polygons.Polygon_Work_Len (4, 3)` gives 9.

## Errors

A `Result` of kind `Invalid_Input` reports an input outside its domain, including NaN and infinity. Checks follow
the order of the arguments. A `Result` of kind `No_Value` reports inputs that are valid one by one but give no
value together, for example a reciprocity result greater than one. `Display` gives these texts:

```text
invalid input {name}: {reason}
no value: {reason}
```

## Example

The program `ada/examples/example_main.adb` runs the code below. The code is the function `Output` of
`ada/examples/doc_example.adb`. Build it with `gprbuild -P ada/examples/examples.gpr`. The last line shows an
error case: a reciprocity result greater than one gives `No_Value`. The numbers print with ten digits.

<!-- code of ada/examples/doc_example.adb -->
```ada
function Output return String is
   package Cylinder renames Ricemath_Viewfactor.Double_Cylinder_Enclosure;
   package Spheres renames Ricemath_Viewfactor.Double_Sphere_Views;
   package Strips renames Ricemath_Viewfactor.Double_Strips_2D;
   package Relations renames Ricemath_Viewfactor.Double_Relations;
   --  Lengths use one unit. View factors have no unit.
   Ends    : constant D.Result := Cylinder.Cylinder_End_To_End (1.0, 1.0);
   Sphere  : constant D.Result := Spheres.Concentric_Spheres (1.0, 2.0);
   Strip   : constant D.Result := Strips.Parallel_Strips (1.0, 1.0);
   Failure : constant D.Result :=
     Relations.Reciprocity (0.1, 1.0, 1.0E-6);
begin
   if Ends.Kind /= Success
     or else Sphere.Kind /= Success
     or else Strip.Kind /= Success
     or else Failure.Kind /= No_Value
   then
      return "unexpected result" & LF;
   end if;
   return
     "cylinder end to end: " & Image (Ends.Value) & LF
     & "concentric spheres: " & Image (Sphere.Value) & LF
     & "parallel strips: " & Image (Strip.Value) & LF
     & "error: " & Display (Failure.Failure) & LF;
end Output;
```

The program prints this text:

<!-- output of ada/examples/example_main.adb -->
```text
cylinder end to end: 3.819660113E-1
concentric spheres: 2.500000000E-1
parallel strips: 4.142135624E-1
error: no value: the reciprocity result is greater than 1
```

An AUnit test keeps the code and the text equal to the example program. It names the line of this page that
differs.

## Uncertainty

This section is for a caller whose inputs have a standard deviation. The plain calls above do not change:
same signature, same types, same error text and same result bits. A caller who does not need uncertainty
does not read this section.

An uncertain call has the same name as the plain call. It takes one `Measured` (a `Value` and a `Std_Dev`,
in the unit of the value) for each input, in the order of the plain call, and it gives an `Uncertain_Result`.
In this release the five functions of `Tubes_2D` have these forms: `Parallel_Cylinders`, `Concentric_Cylinders`,
`Plane_To_Tube_Row`, `Strip_To_Cylinder` and `Parallel_Cylinders_Unequal`.

The plain call and the uncertain call, side by side:

```ada
--  Plain call: a Result with a Value.
Plain : constant Result := Parallel_Cylinders (1.0, 3.0);

--  Uncertain call: one Measured (Value, Std_Dev) for each input.
Measured_Result : constant Uncertain_Result :=
  Parallel_Cylinders ((1.0, 0.01), (3.0, 0.03));
```

The `Value` of the uncertain result has the same bits as the plain result. `Std_Dev` is the standard deviation
of the output, `Gradient (I)` is the partial derivative for input `I` (`Count` inputs), and `Note` says what
the caller must know. A `Std_Dev` of 0 means an exact input.

To read the note, call `Image (Measured_Result)`. It gives `none`, `near_limit: r` (the input name is after
the colon) or `unavailable: <reason>`. A `near_limit` note says that the value plus or minus two standard
deviations of that input leaves its range. The result is complete and no exception is raised. `Value
(Measured_Result)` gives the value and raises `Uncertain_Error` for a failed call or an unavailable output.
A `Std_Dev` that is negative, infinite or NaN gives `Invalid_Input` with the name `std_dev`.

The uncertain forms exist for every function that has a `_u` or `_propagate` form in the C header, with the same name and one `Measured` for each input. `Perpendicular_Rectangles_Offset` takes two `Measured_Rect` records, like `Parallel_Rectangles_Offset`, but no `Z`. At a corner with `x = z = 0` its one-sided partial derivatives are the ones of the Rust core. `Parallel_Rectangles_Offset` takes two `Measured_Rect` records (four `Measured` coordinates each) and a `Measured` `Z`. `Shielded_Plates_Exchange` takes an exact shield count. The forms do not take a correlation matrix: the standard deviation uses the full gradient with uncorrelated inputs.

Plain calls do not change.

The [guide for numbers with an uncertainty](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the same example in each language.

## Release notes

* Unreleased: every function that has an uncertainty form in the C library has an uncertain form in Ada, including `Perpendicular_Rectangles_Offset`. The four coaxial cylinder functions are new. See the section Uncertainty.
* 0.1.1: the first release of the Ada library. It has the 40 functions above for `Float` and `Long_Float`.

## Help

Report a problem at https://github.com/ricemath/ricemath-viewfactor/issues. The guide for all languages is at
https://ricemath.com/viewfactor.

## Technical notes

The check program `tools/ada/check_uncertain_forms.py` lists each C function that has no Ada form; it prints nothing now, and the coverage test `tests/ada_uncertainty_coverage.rs` in `tools/gate.sh` fails when a function lacks a form.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

