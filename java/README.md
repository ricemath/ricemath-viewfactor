# viewfactor, for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-viewfactor/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-viewfactor/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-viewfactor/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-viewfactor/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-viewfactor/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-viewfactor/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-viewfactor/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-viewfactor/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-viewfactor/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-viewfactor/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-viewfactor/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-viewfactor/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-viewfactor/blob/main/vb/README.md)

When two surfaces are at different temperatures, heat travels between them as radiation. A view factor tells you how much of the radiation that leaves one surface lands on the other. It is a number from 0 (the surfaces cannot see each other) to 1 (the first surface sees only the second one). This library gives that number for many common shapes, such as plates, pipes, balls and boxes. Engineers use it to design ovens, furnaces, boilers, heaters, lamps and spacecraft. Scientists and students use it to check their own work. For example, you have two square walls, each 1 metre by 1 metre, that face each other 1 metre apart. You call `parallel_rectangles` with 1, 1 and 1. The answer is about 0.2. This means that one fifth of the radiation that leaves one wall lands on the other wall. You can use any length unit, but you must use the same unit for all lengths in one call.

The Java package is `com.ricemath.viewfactor`. Its class `ViewFactor` has 50 static methods. Each method takes `double` and most have an overload for `float`. It uses the Foreign Function and Memory API of Java 22 and no other package. It calls the C library `ricemath_viewfactor_capi`.

## Install

You need Java 22 or later.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-viewfactor</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```text
implementation("com.ricemath:ricemath-viewfactor:0.1.2")
```

If the registry does not have this version, build it from the source. From a copy of this repository:

1. Build the C library: `cargo build --release -p ricemath-viewfactor-capi`. This gives the file `libricemath_viewfactor_capi.so` (`.dylib` on macOS, `ricemath_viewfactor_capi.dll` on Windows) in `target/release/`.
2. Compile the classes: `javac --release 22 -d classes java/src/main/java/com/ricemath/viewfactor/*.java`.
3. Make a jar: `jar --create --file ricemath-viewfactor.jar -C classes .`.
4. Set the system property `ricemath.viewfactor.lib` to the full path of the C library file. The environment variable `RICEMATH_VIEWFACTOR_LIB` also works.

The jar holds the C library for each platform, so you install no separate library.

Platforms in the jar (folder `native/<os>-<arch>/`): linux-x86_64, linux-aarch64, macos-x86_64, macos-aarch64, windows-x86_64. On another platform the loader stops with an error that names the platform and the property `ricemath.viewfactor.lib`.

Compile and run with the classes of the package on the class path and with native access on:

```text
javac --release 22 -d classes java/src/main/java/com/ricemath/viewfactor/*.java
java --enable-native-access=ALL-UNNAMED -Dricemath.viewfactor.lib=/path/to/libricemath_viewfactor_capi.so -cp classes:. Example
```

The package looks for the C library in this order:

1. The file named by the system property `ricemath.viewfactor.lib`.
2. The file named by the environment variable `RICEMATH_VIEWFACTOR_LIB`.
3. The library packed in the jar, under `native/<os>-<arch>/`. It is copied to a private temporary folder, which is removed at the end.
4. The system library path.

When none works, the error message names the property and the expected file name.

## Quick start

Two squares of 1 metre by 1 metre face each other, 1 metre apart. The second call gives a side of -1, which is not allowed:

```java
import com.ricemath.viewfactor.ViewFactor;
import com.ricemath.viewfactor.ViewFactorException;

public final class Example {
    public static void main(String[] args) {
        double f = ViewFactor.parallelRectangles(1.0, 1.0, 1.0);
        System.out.printf("parallel rectangles: %.6f%n", f);
        try {
            ViewFactor.parallelRectangles(-1.0, 1.0, 1.0);
        } catch (ViewFactorException e) {
            System.out.println("kind: " + e.kind());
            System.out.println("field: " + e.field());
            System.out.println("reason: " + e.reason());
        }
    }
}
```

```text
parallel rectangles: 0.199825
kind: INVALID_INPUT
field: a
reason: must be at least 0
```

## How to read an error

A method that gets bad input throws `ViewFactorException`. It is an unchecked exception. The process does not stop. The method `kind()` gives an `ErrorKind`: `INVALID_INPUT` when an input is not a finite number or is out of range, and `NO_VALUE` when the numbers are valid but the result is not a finite number. The other methods give the details of the error: `field()` (the name of the bad input), `position()`, `reason()`, `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()`. A detail that the error does not have is an empty `Optional`, or an empty string. The package never gives a status code of the C library as a number.

## Threads and memory

Each call uses its own confined `Arena` and keeps no memory after the call. The methods are safe to call from more than one thread.

## Functions

All lengths use one unit of your choice. Angles are in radian. A result of a view factor has no unit.

Not in this language: concentric_spheres_batch, reciprocity_batch, two_surface_exchange_batch, batch_kernel. The C library has no entry for them: they are batch functions of the Rust crate that work on whole lists, and a Java program can call the single-value method in a loop.

Functions of the C library without a Java method:

- `rm_viewfactor_error_kind`: it works on a status code, and a status code never goes back to a Java caller. Read `ViewFactorException.kind()` instead.
- `rm_viewfactor_error_kind_name`: it names a status code, and the package gives the kind as the `ErrorKind` enum instead.

### polygonViewFactor

**In plain words:** Integrates radiation between two flat polygons.

**Inputs:** Two arrays of packed `x, y, z` coordinates in one length unit, planarity
and integration tolerances, maximum depth and maximum accepted intervals per edge.

**Result:** An array with five numbers: the two view factors, the two polygon areas
(in squared length units), and the integration error estimate.
Scratch space is private to each call. Complete coordinate triples are required;
the native library checks polygon shape and integration controls and reports errors
through the usual exception type. Both double and single precision are available.

### version

**In plain words:** Gives the version text of the C library.

**Inputs:** none.  
**Result:** The version text.  
**It fails when:** it does not fail.

### cylinderEndToEnd

**In plain words:** How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two coaxial disks of the same radius.

### cylinderEndToSide

**In plain words:** How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the summation rule: what does not reach the other end reaches the side.

### cylinderSideToEnd

**In plain words:** How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.  
**Method:** It uses reciprocity with the area of the side and the area of the end.

### cylinderSideToSelf

**In plain words:** How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the summation rule: the side sees itself and the two ends.

### coaxialDisks

**In plain words:** How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target.

**Inputs:** `r1` (length, one unit for all lengths): Radius of the first disk. Finite and greater than 0. `r2` (length, one unit for all lengths): Radius of the second disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance between the two disks. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two coaxial disks.

### diskToCoaxialAnnulus

**In plain words:** How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle.

**Inputs:** `r1` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `r_inner` (length, same unit): Inner radius of the ring. Finite and at least 0. `r_outer` (length, one unit for all lengths): Outer radius of the ring. Finite, greater than 0 and greater than `r_inner`. `h` (length, one unit for all lengths): Distance between the disk and the ring. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.  
**Method:** It takes the view factor of the disk to a disk of the outer radius and removes the part for a disk of the inner radius.

### parallelRectangles

**In plain words:** How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other.

**Inputs:** `a` (length, one unit for all lengths): First side of both rectangles. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of both rectangles. Finite and greater than 0. `c` (length, one unit for all lengths): Distance between the two rectangles. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for equal, directly opposed rectangles, written so that it stays accurate for small and large rectangles.

### parallelRectanglesOffset

**In plain words:** How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles.

**Inputs:** `r1` (`Rect`, lengths in one unit): First rectangle, given by the corners `x0`, `x1`, `y0`, `y1`. All four are finite, with `x0 < x1` and `y0 < y1`. `r2` (`Rect`): Second rectangle, with the same rules as `r1`. It lies in a plane parallel to the first. `z` (length, one unit for all lengths): Distance between the two planes. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.  
**Method:** It adds and subtracts the closed form for corner pieces of the two rectangles.

### perpendicularRectangles

**In plain words:** How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box.

**Inputs:** `w` (length, one unit for all lengths): Width of the first rectangle, across the shared edge. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the second rectangle, away from the shared edge. Finite and greater than 0. `l` (length, one unit for all lengths): Length of the shared edge. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two rectangles with a common edge at a right angle.

### sphereToCoaxialDisk

**In plain words:** How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target.

**Inputs:** `r` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the centre of the sphere to the plane of the disk. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for a sphere and a coaxial disk.

### sphereToRectangleCorner

**In plain words:** How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre.

**Inputs:** `a` (length, one unit for all lengths): First side of the rectangle. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of the rectangle. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the centre of the sphere to the plane of the rectangle. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form with an arc tangent for a sphere and a rectangle.

### concentricSpheres

**In plain words:** How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell.

**Inputs:** `r_inner` (length, one unit for all lengths): Radius of the inner sphere. Finite and greater than 0. `r_outer` (length, one unit for all lengths): Radius of the outer sphere. Finite, greater than 0 and greater than `r_inner`.  
**Result:** The view factor: a number from 0 to 1 with no unit. It is the share of the outer sphere that the inner sphere takes.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.  
**Method:** It is the ratio of the two areas: the square of the inner radius over the square of the outer radius.

### crossedStrings

**In plain words:** How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides.

**Inputs:** `crossed` (length, one unit for all lengths): Sum of the lengths of the two crossed strings. Finite and greater than 0. `uncrossed` (length, one unit for all lengths): Sum of the lengths of the two uncrossed strings. Finite and greater than 0. `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is not a finite number greater than 0. `ViewFactorException` of kind `NO_VALUE` when the result is outside the range 0 to 1 (the lengths do not fit one real shape), or is not finite.  
**Method:** It uses the crossed-strings rule of Hottel: crossed minus uncrossed, divided by two times the width.

### parallelStrips

**In plain words:** How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width.

**Inputs:** `w` (length, one unit for all lengths): Width of both strips. Finite and greater than 0. `h` (length, one unit for all lengths): Distance between the strips. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two equal, directly opposed strips.

### stripsCommonEdge

**In plain words:** How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof.

**Inputs:** `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0. `w2` (length, one unit for all lengths): Width of the second strip. Finite and greater than 0. `angle` (radian): Angle between the two strips. Finite, greater than 0 and less than pi.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two strips with a common edge.

### parallelStripsOffset

**In plain words:** How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips.

**Inputs:** `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0. `w2` (length, one unit for all lengths): Width of the second strip. Finite and greater than 0. `s` (length, same unit as the other lengths): Sideways shift of the start of the second strip; it can be negative. Finite number, any sign. `h` (length, one unit for all lengths): Distance between the strips. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the crossed-strings rule on the four distances between the strip ends.

### parallelCylinders

**In plain words:** How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side.

**Inputs:** `r` (length, one unit for all lengths): Radius of both cylinders. Finite and greater than 0. `d` (length, one unit for all lengths): Distance between the two axes. Finite and at least `2 r` (the pipes may touch, but not overlap).  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two equal cylinders.

### concentricCylinders

**In plain words:** How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe.

**Inputs:** `r_inner` (length, one unit for all lengths): Radius of the inner cylinder. Finite and greater than 0. `r_outer` (length, one unit for all lengths): Radius of the outer cylinder. Finite, greater than 0 and greater than `r_inner`.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.  
**Method:** It is the ratio of the two radii.

### planeToTubeRow

**In plain words:** How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger.

**Inputs:** `d` (length, one unit for all lengths): Outer diameter of one tube. Finite and greater than 0. `s` (length, one unit for all lengths): Distance between the centres of two next tubes (the pitch). Finite and at least `d`.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for one pitch of a tube row.

### stripToCylinder

**In plain words:** How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `b1` (length, same unit as the other lengths): Start of the strip, measured on the plane from the foot of the pipe axis. Finite number, any sign. `b2` (length, same unit as the other lengths): End of the strip. Finite and greater than `b1`. `c` (length, one unit for all lengths): Distance from the pipe axis to the plane. Finite and greater than `r`.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the difference of two arc tangents, divided by the width of the strip.

### elementToParallelRectangle

**In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall.

**Inputs:** `a` (length, one unit for all lengths): First side of the rectangle. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of the rectangle. Finite and greater than 0. `c` (length, one unit for all lengths): Distance from the patch to the plane of the rectangle. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for a small element and a parallel rectangle.

### elementToPerpendicularRectangle

**In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall.

**Inputs:** `a` (length, one unit for all lengths): Length of the rectangle side that lies in the plane of the patch. Finite and greater than 0. `b` (length, one unit for all lengths): Height of the rectangle, away from the plane of the patch. Finite and greater than 0. `c` (length, one unit for all lengths): Distance from the patch to the plane of the rectangle. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.  
**Method:** It uses a closed form with two positive terms, so it stays accurate for a low rectangle.

### elementToCoaxialDisk

**In plain words:** How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window.

**Inputs:** `r` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the patch to the disk. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form: the square of the ratio r over h, divided by one plus that square.

### elementToSphere

**In plain words:** How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank.

**Inputs:** `r` (length, one unit for all lengths): Radius of the sphere. Finite and greater than 0. `d` (length, one unit for all lengths): Distance from the patch to the centre of the sphere. Finite and greater than `r` (the patch is outside the ball).  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form: the square of the ratio r over d.

### reciprocity

**In plain words:** You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas.

**Inputs:** `f12` (no unit): View factor from surface 1 to surface 2. Finite number from 0 to 1. `a1` (area, any unit; same unit as `a2`): Area of surface 1. Finite and greater than 0. `a2` (area): Area of surface 2. Finite and greater than 0.  
**Result:** The view factor from surface 2 to surface 1: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside the range above. `ViewFactorException` of kind `NO_VALUE` when the result is greater than 1, because the three inputs do not fit one real shape.  
**Method:** It uses reciprocity: F21 equals F12 times A1 over A2.

### summationRemainder

**In plain words:** You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left.

**Inputs:** `known` (list of numbers, no unit): View factors from one surface to the other surfaces, one for each surface that you know. Each is finite and from 0 to 1. The list can be empty.  
**Result:** The view factor that is left: one minus the sum of the list, as a number from 0 to 1. A sum that is above 1 only by rounding gives 0.  
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when a value in the list is outside 0 to 1. `ViewFactorException` of kind `NO_VALUE` when the sum is clearly greater than 1.  
**Method:** It uses the summation rule: all view factors from one surface in a closed space add up to 1.

### annulusToCoaxialAnnulus

**In plain words:** View factor between coaxial parallel annuli, using disk superposition and reciprocity.

**Inputs:** `r1_inner`: the value of r1_inner, see the page of the library `r1_outer`: the value of r1_outer, see the page of the library `r2_inner`: the value of r2_inner, see the page of the library `r2_outer`: the value of r2_outer, see the page of the library `h`: the value of h, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

### annulusToCoaxialDisk

**In plain words:** View factor from a coaxial parallel annulus to a disk.

**Inputs:** `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `r2`: the value of r2, see the page of the library `h`: the value of h, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

### coaxialCylindersInnerToOuter

**In plain words:** The view factor from the convex inner side to the concave outer side of equal-length coaxial cylinders.

**Inputs:** `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `l`: the value of l, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

### coaxialCylindersOuterToEnd

**In plain words:** The view factor from the concave outer side to one end annulus of equal-length coaxial cylinders.

**Inputs:** `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `l`: the value of l, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

### coaxialCylindersOuterToInner

**In plain words:** The view factor from the concave outer side to the convex inner side of equal-length coaxial cylinders.

**Inputs:** `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `l`: the value of l, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

### coaxialCylindersOuterToSelf

**In plain words:** The view factor from the concave outer side to itself of equal-length coaxial cylinders.

**Inputs:** `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `l`: the value of l, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

### coneLateralToBase

**In plain words:** View factor from the lateral surface of a closed right circular cone to its base disk.

**Inputs:** `half_angle`: the value of half_angle, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

### coneLateralToLateral

**In plain words:** View factor from the lateral surface of a closed right circular cone to itself.

**Inputs:** `half_angle`: the value of half_angle, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

### elementToParallelAnnulusOffset

**In plain words:** View factor to a parallel annulus with radii <code>r_inner &lt; r_outer</code> and offset <code>e</code>.

**Inputs:** `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `h`: the value of h, see the page of the library `e`: the value of e, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

### elementToParallelDiskOffset

**In plain words:** View factor to a parallel disk of radius <code>r</code>, height <code>h</code>, and axis offset <code>e</code>.

**Inputs:** `r`: the value of r, see the page of the library `h`: the value of h, see the page of the library `e`: the value of e, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

### elementToParallelRectangleOffset

**In plain words:** View factor from the origin, normal +z, to a rectangle in the plane <code>z = c</code>.

**Inputs:** `x0`: the value of x0, see the page of the library `x1`: the value of x1, see the page of the library `y0`: the value of y0, see the page of the library `y1`: the value of y1, see the page of the library `c`: the value of c, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

### elementToPerpendicularRectangleOffset

**In plain words:** View factor from the origin, normal +z, to a rectangle facing it in <code>x = d &gt; 0</code>.

**Inputs:** `d`: the value of d, see the page of the library `y0`: the value of y0, see the page of the library `y1`: the value of y1, see the page of the library `z0`: the value of z0, see the page of the library `z1`: the value of z1, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

### frustumEndToLateral

**In plain words:** View factor from an end disk of a conical frustum to its lateral surface.

**Inputs:** `r_end`: the value of r_end, see the page of the library `r_other`: the value of r_other, see the page of the library `h`: the value of h, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

### frustumLateralToEnd

**In plain words:** View factor from the lateral surface of a conical frustum to one of its end disks.

**Inputs:** `r_end`: the value of r_end, see the page of the library `r_other`: the value of r_other, see the page of the library `h`: the value of h, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

### frustumLateralToLateral

**In plain words:** View factor from the lateral surface of a conical frustum to itself.

**Inputs:** `r1`: the value of r1, see the page of the library `r2`: the value of r2, see the page of the library `h`: the value of h, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

### grayEnclosureHeatFlows

**In plain words:** Net outward heat flows of an n-surface gray diffuse enclosure.

**Inputs:** `n`: Number of surfaces, at least 1. `f`: View factors, row by row, n by n. `area`: Surface areas, one per surface. `emissivity`: Emissivities, one per surface. `eb`: Black-body emissive powers, one per surface.  
**Result:** The heat flows, one per surface.
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

### parallelCylindersUnequal

**In plain words:** The view factor from cylinder 1 (radius <code>r1</code>) to cylinder 2 (radius <code>r2</code>), two

**Inputs:** `r1`: the value of r1, see the page of the library `r2`: the value of r2, see the page of the library `d`: the value of d, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

### perpendicularRectanglesOffset

**In plain words:** View factor between perpendicular rectangles with parallel edges.

**Inputs:** `r1`: A rectangle with the sides x0, x1, y0 and y1. `r2`: A rectangle with the sides x0, x1, y0 and y1.  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

### reradiatingExchange

**In plain words:** Exchange between two gray diffuse surfaces with a third, adiabatic surface.

**Inputs:** `e1`: the value of e1, see the page of the library `e2`: the value of e2, see the page of the library `a1`: the value of a1, see the page of the library `a2`: the value of a2, see the page of the library `f12`: the value of f12, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

### shieldedPlatesExchange

**In plain words:** Exchange factor for infinite parallel gray plates with <code>shields</code> identical shields.

**Inputs:** `e1`: the value of e1, see the page of the library `e2`: the value of e2, see the page of the library `e_shield`: the value of e_shield, see the page of the library `shields`: Number of shields, from 0.  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

### sphereToCoaxialAnnulus

**In plain words:** Sphere to a coaxial annulus, without subtracting nearly equal disk factors.

**Inputs:** `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `h`: the value of h, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

### sphereToParallelRectangleOffset

**In plain words:** Sphere at the origin to a rectangle in the plane <code>z = h</code>.

**Inputs:** `x0`: the value of x0, see the page of the library `x1`: the value of x1, see the page of the library `y0`: the value of y0, see the page of the library `y1`: the value of y1, see the page of the library `h`: the value of h, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

### sphereToTriangle

**In plain words:** Sphere at the origin to a triangle, using its unsigned solid angle and nested hypot norms.

**Inputs:** `p0`: A corner of the triangle as three coordinates x, y, z. `p1`: A corner of the triangle as three coordinates x, y, z. `p2`: A corner of the triangle as three coordinates x, y, z.  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

### twoSurfaceExchange

**In plain words:** Gray diffuse two-surface enclosure exchange factor, normalized to area <code>a1</code>.

**Inputs:** `e1`: the value of e1, see the page of the library `e2`: the value of e2, see the page of the library `a1`: the value of a1, see the page of the library `a2`: the value of a2, see the page of the library `f12`: the value of f12, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` of kind `INVALID_INPUT` when an input is outside its range. `ViewFactorException` of kind `NO_VALUE` when the numbers are valid but the result is not a finite number.

## Numbers with an uncertainty

You do not need this section for the plain calls above. Read it when your inputs come from measurements and you want to know how much the result can change.

**Plain calls do not change.** A call with `double` or `float` arguments has the same signature and gives the same bits as before. The uncertain call has the same method name. It takes one `Measured(value, stdDev)` for each input, in the order of the plain call, and gives a `MeasuredResult`. The plain call and the uncertain call side by side:

```java
import com.ricemath.viewfactor.Measured;
import com.ricemath.viewfactor.MeasuredResult;
import com.ricemath.viewfactor.ViewFactor;

public final class Uncertain {
    public static void main(String[] args) {
        double plain = ViewFactor.parallelRectangles(1.0, 1.0, 1.0);
        MeasuredResult r = ViewFactor.parallelRectangles(
                new Measured(1.0, 0.01), new Measured(1.0, 0.01), Measured.exact(1.0));
        System.out.printf("plain: %.6f%n", plain);
        System.out.printf("uncertain: %.6f +- %.6f%n", r.value(), r.stdDev());
        System.out.println("same bits: " + (Double.doubleToLongBits(plain) == Double.doubleToLongBits(r.value())));
        System.out.println("warnings: " + r.warnings());
        System.out.println("available: " + r.isAvailable());
    }
}
```

```text
plain: 0.199825
uncertain: 0.199825 +- 0.001858
same bits: true
warnings: []
available: true
```

- `Measured.exact(x)` is an input with no uncertainty (`stdDev` 0). Use it for a length that you know exactly.
- `warnings()` is a list of text. It is empty when there is no warning. An input that is within two standard deviations of its limit gives a `near_limit` warning that names the input.
- `isAvailable()` is `false` when the library gives no result for these inputs. Then `value()` is not a usable number and the result has a reason.
- Each function has a `Propagate` method, for example `parallelRectanglesPropagate(double[] value, double[] stdDev, double[] corr)`. The array `corr` is a row-major correlation matrix with one row and one column for each input, or `null` when the inputs are independent.
- `stdDev` has the unit of its input. For a temperature it is a difference of temperature, not a temperature.

The [guide for numbers with an uncertainty](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the same example in each language.

## Release notes

- The package gives 50 methods over the C library, for `double` and, where the library has it, for `float`.
- The Rust crate `ricemath-viewfactor` is on crates.io (0.1.0 and 0.1.1, both 2026-12-08). The Java package follows its functions.

The notes for the Rust crate are in the [CHANGELOG.md of the repository](https://github.com/ricemath/ricemath-viewfactor/blob/main/CHANGELOG.md). The source of this package is at https://github.com/ricemath/ricemath-viewfactor/tree/main/java .

## Measured inputs

The section Numbers with an uncertainty above shows the first steps. A caller who wants an uncertainty passes `Measured(value, stdDev)` for each input of a function, in the order of the plain method. `Measured.exact(x)` gives an exact input (stdDev 0). The result is a `MeasuredResult` with `value()`, `stdDev()`, `gradient()`, `warnings()` and `isAvailable()`. The value has the same bits as the plain call. When an input is within two standard deviations of its limit, the result has a `near_limit` warning that names the input, and one `System.Logger` WARNING is written. The C library does the calculation. This version covers every in-scope function of `docs/uncertainty-scope.md` that has a C `_propagate` export; `perpendicularRectanglesOffset` has no such export yet.

### reciprocityPropagate

**In plain words:** The lower-level form of `reciprocity` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `f12`, `a1`, `a2`) and a row-major correlation matrix, or `null` for the identity.

### parallelRectanglesPropagate

**In plain words:** The lower-level form of `parallelRectangles` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `a`, `b`, `c`) and a row-major correlation matrix, or `null` for the identity.

### perpendicularRectanglesPropagate

**In plain words:** The lower-level form of `perpendicularRectangles` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `w`, `h`, `l`) and a row-major correlation matrix, or `null` for the identity.

### coaxialDisksPropagate

**In plain words:** The lower-level form of `coaxialDisks` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r1`, `r2`, `h`) and a row-major correlation matrix, or `null` for the identity.

### diskToCoaxialAnnulusPropagate

**In plain words:** The lower-level form of `diskToCoaxialAnnulus` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r1`, `r_inner`, `r_outer`, `h`) and a row-major correlation matrix, or `null` for the identity.

### cylinderEndToEndPropagate

**In plain words:** The lower-level form of `cylinderEndToEnd` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r`, `h`) and a row-major correlation matrix, or `null` for the identity.

### cylinderEndToSidePropagate

**In plain words:** The lower-level form of `cylinderEndToSide` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r`, `h`) and a row-major correlation matrix, or `null` for the identity.

### cylinderSideToEndPropagate

**In plain words:** The lower-level form of `cylinderSideToEnd` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r`, `h`) and a row-major correlation matrix, or `null` for the identity.

### cylinderSideToSelfPropagate

**In plain words:** The lower-level form of `cylinderSideToSelf` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r`, `h`) and a row-major correlation matrix, or `null` for the identity.

### sphereToCoaxialDiskPropagate

**In plain words:** The lower-level form of `sphereToCoaxialDisk` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r`, `h`) and a row-major correlation matrix, or `null` for the identity.

### sphereToRectangleCornerPropagate

**In plain words:** The lower-level form of `sphereToRectangleCorner` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `a`, `b`, `h`) and a row-major correlation matrix, or `null` for the identity.

### concentricSpheresPropagate

**In plain words:** The lower-level form of `concentricSpheres` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r_inner`, `r_outer`) and a row-major correlation matrix, or `null` for the identity.

### crossedStringsPropagate

**In plain words:** The lower-level form of `crossedStrings` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `crossed`, `uncrossed`, `w1`) and a row-major correlation matrix, or `null` for the identity.

### parallelStripsPropagate

**In plain words:** The lower-level form of `parallelStrips` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `w`, `h`) and a row-major correlation matrix, or `null` for the identity.

### stripsCommonEdgePropagate

**In plain words:** The lower-level form of `stripsCommonEdge` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `w1`, `w2`, `angle`) and a row-major correlation matrix, or `null` for the identity.

### parallelStripsOffsetPropagate

**In plain words:** The lower-level form of `parallelStripsOffset` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `w1`, `w2`, `s`, `h`) and a row-major correlation matrix, or `null` for the identity.

### parallelCylindersPropagate

**In plain words:** The lower-level form of `parallelCylinders` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r`, `d`) and a row-major correlation matrix, or `null` for the identity.

### concentricCylindersPropagate

**In plain words:** The lower-level form of `concentricCylinders` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r_inner`, `r_outer`) and a row-major correlation matrix, or `null` for the identity.

### planeToTubeRowPropagate

**In plain words:** The lower-level form of `planeToTubeRow` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `d`, `s`) and a row-major correlation matrix, or `null` for the identity.

### stripToCylinderPropagate

**In plain words:** The lower-level form of `stripToCylinder` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r`, `b1`, `b2`, `c`) and a row-major correlation matrix, or `null` for the identity.

### elementToParallelRectanglePropagate

**In plain words:** The lower-level form of `elementToParallelRectangle` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `a`, `b`, `c`) and a row-major correlation matrix, or `null` for the identity.

### elementToPerpendicularRectanglePropagate

**In plain words:** The lower-level form of `elementToPerpendicularRectangle` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `a`, `b`, `c`) and a row-major correlation matrix, or `null` for the identity.

### elementToCoaxialDiskPropagate

**In plain words:** The lower-level form of `elementToCoaxialDisk` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r`, `h`) and a row-major correlation matrix, or `null` for the identity.

### elementToSpherePropagate

**In plain words:** The lower-level form of `elementToSphere` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r`, `d`) and a row-major correlation matrix, or `null` for the identity.

### coaxialCylindersOuterToInnerPropagate

**In plain words:** The lower-level form of `coaxialCylindersOuterToInner` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r_inner`, `r_outer`, `l`) and a row-major correlation matrix, or `null` for the identity.

### coaxialCylindersInnerToOuterPropagate

**In plain words:** The lower-level form of `coaxialCylindersInnerToOuter` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r_inner`, `r_outer`, `l`) and a row-major correlation matrix, or `null` for the identity.

### coaxialCylindersOuterToSelfPropagate

**In plain words:** The lower-level form of `coaxialCylindersOuterToSelf` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r_inner`, `r_outer`, `l`) and a row-major correlation matrix, or `null` for the identity.

### coaxialCylindersOuterToEndPropagate

**In plain words:** The lower-level form of `coaxialCylindersOuterToEnd` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r_inner`, `r_outer`, `l`) and a row-major correlation matrix, or `null` for the identity.

### annulusToCoaxialDiskPropagate

**In plain words:** The lower-level form of `annulusToCoaxialDisk` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r_inner`, `r_outer`, `r2`, `h`) and a row-major correlation matrix, or `null` for the identity.

### annulusToCoaxialAnnulusPropagate

**In plain words:** The lower-level form of `annulusToCoaxialAnnulus` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r1_inner`, `r1_outer`, `r2_inner`, `r2_outer`, `h`) and a row-major correlation matrix, or `null` for the identity.

### elementToParallelRectangleOffsetPropagate

**In plain words:** The lower-level form of `elementToParallelRectangleOffset` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `x0`, `x1`, `y0`, `y1`, `c`) and a row-major correlation matrix, or `null` for the identity.

### elementToPerpendicularRectangleOffsetPropagate

**In plain words:** The lower-level form of `elementToPerpendicularRectangleOffset` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `d`, `y0`, `y1`, `z0`, `z1`) and a row-major correlation matrix, or `null` for the identity.

### elementToParallelDiskOffsetPropagate

**In plain words:** The lower-level form of `elementToParallelDiskOffset` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r`, `h`, `e`) and a row-major correlation matrix, or `null` for the identity.

### elementToParallelAnnulusOffsetPropagate

**In plain words:** The lower-level form of `elementToParallelAnnulusOffset` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r_inner`, `r_outer`, `h`, `e`) and a row-major correlation matrix, or `null` for the identity.

### twoSurfaceExchangePropagate

**In plain words:** The lower-level form of `twoSurfaceExchange` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `e1`, `e2`, `a1`, `a2`, `f12`) and a row-major correlation matrix, or `null` for the identity.

### reradiatingExchangePropagate

**In plain words:** The lower-level form of `reradiatingExchange` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `e1`, `e2`, `a1`, `a2`, `f12`) and a row-major correlation matrix, or `null` for the identity.

### sphereToParallelRectangleOffsetPropagate

**In plain words:** The lower-level form of `sphereToParallelRectangleOffset` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `x0`, `x1`, `y0`, `y1`, `h`) and a row-major correlation matrix, or `null` for the identity.

### sphereToCoaxialAnnulusPropagate

**In plain words:** The lower-level form of `sphereToCoaxialAnnulus` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r_inner`, `r_outer`, `h`) and a row-major correlation matrix, or `null` for the identity.

### parallelCylindersUnequalPropagate

**In plain words:** The lower-level form of `parallelCylindersUnequal` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r1`, `r2`, `d`) and a row-major correlation matrix, or `null` for the identity.

### coneLateralToBasePropagate

**In plain words:** The lower-level form of `coneLateralToBase` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `half_angle`) and a row-major correlation matrix, or `null` for the identity.

### coneLateralToLateralPropagate

**In plain words:** The lower-level form of `coneLateralToLateral` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `half_angle`) and a row-major correlation matrix, or `null` for the identity.

### frustumEndToLateralPropagate

**In plain words:** The lower-level form of `frustumEndToLateral` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r_end`, `r_other`, `h`) and a row-major correlation matrix, or `null` for the identity.

### frustumLateralToEndPropagate

**In plain words:** The lower-level form of `frustumLateralToEnd` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r_end`, `r_other`, `h`) and a row-major correlation matrix, or `null` for the identity.

### frustumLateralToLateralPropagate

**In plain words:** The lower-level form of `frustumLateralToLateral` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r1`, `r2`, `h`) and a row-major correlation matrix, or `null` for the identity.

### parallelRectanglesOffsetPropagate

**In plain words:** The lower-level form of `parallelRectanglesOffset` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r1_x0`, `r1_x1`, `r1_y0`, `r1_y1`, `r2_x0`, `r2_x1`, `r2_y0`, `r2_y1`, `z`) and a row-major correlation matrix, or `null` for the identity.

### perpendicularRectanglesOffsetPropagate

**In plain words:** The lower-level form of `perpendicularRectanglesOffset` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `r1_x0`, `r1_x1`, `r1_y0`, `r1_y1`, `r2_x0`, `r2_x1`, `r2_y0`, `r2_y1`) and a row-major correlation matrix, or `null` for the identity.

### shieldedPlatesExchangePropagate

**In plain words:** The lower-level form of `shieldedPlatesExchange` with `Measured` arguments. It takes the arrays `value` and `stdDev` (order `e1`, `e2`, `e_shield`) and a row-major correlation matrix, or `null` for the identity. The count `shields` follows the matrix; it has no uncertainty.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### C number forms

- `rm_viewfactor_cone_lateral_to_base_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_cone_lateral_to_base_i64`: the forms of this language come with its own task.
- `rm_viewfactor_cone_lateral_to_lateral_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_cone_lateral_to_lateral_i64`: the forms of this language come with its own task.
- `rm_viewfactor_frustum_end_to_lateral_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_frustum_end_to_lateral_i64`: the forms of this language come with its own task.
- `rm_viewfactor_frustum_lateral_to_end_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_frustum_lateral_to_end_i64`: the forms of this language come with its own task.
- `rm_viewfactor_frustum_lateral_to_lateral_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_frustum_lateral_to_lateral_i64`: the forms of this language come with its own task.
- `rm_viewfactor_cylinder_end_to_end_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_cylinder_end_to_end_i64`: the forms of this language come with its own task.
- `rm_viewfactor_cylinder_end_to_side_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_cylinder_end_to_side_i64`: the forms of this language come with its own task.
- `rm_viewfactor_cylinder_side_to_end_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_cylinder_side_to_end_i64`: the forms of this language come with its own task.
- `rm_viewfactor_cylinder_side_to_self_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_cylinder_side_to_self_i64`: the forms of this language come with its own task.
- `rm_viewfactor_coaxial_cylinders_outer_to_inner_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_coaxial_cylinders_outer_to_inner_i64`: the forms of this language come with its own task.
- `rm_viewfactor_coaxial_cylinders_inner_to_outer_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_coaxial_cylinders_inner_to_outer_i64`: the forms of this language come with its own task.
- `rm_viewfactor_coaxial_cylinders_outer_to_self_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_coaxial_cylinders_outer_to_self_i64`: the forms of this language come with its own task.
- `rm_viewfactor_coaxial_cylinders_outer_to_end_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_coaxial_cylinders_outer_to_end_i64`: the forms of this language come with its own task.
- `rm_viewfactor_coaxial_disks_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_coaxial_disks_i64`: the forms of this language come with its own task.
- `rm_viewfactor_disk_to_coaxial_annulus_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_disk_to_coaxial_annulus_i64`: the forms of this language come with its own task.
- `rm_viewfactor_annulus_to_coaxial_disk_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_annulus_to_coaxial_disk_i64`: the forms of this language come with its own task.
- `rm_viewfactor_annulus_to_coaxial_annulus_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_annulus_to_coaxial_annulus_i64`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_parallel_rectangle_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_parallel_rectangle_i64`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_perpendicular_rectangle_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_perpendicular_rectangle_i64`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_coaxial_disk_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_coaxial_disk_i64`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_sphere_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_sphere_i64`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_parallel_rectangle_offset_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_parallel_rectangle_offset_i64`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_perpendicular_rectangle_offset_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_perpendicular_rectangle_offset_i64`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_parallel_disk_offset_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_parallel_disk_offset_i64`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_parallel_annulus_offset_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_parallel_annulus_offset_i64`: the forms of this language come with its own task.
- `rm_viewfactor_parallel_rectangles_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_parallel_rectangles_i64`: the forms of this language come with its own task.
- `rm_viewfactor_perpendicular_rectangles_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_perpendicular_rectangles_i64`: the forms of this language come with its own task.
- `rm_viewfactor_reciprocity_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_reciprocity_i64`: the forms of this language come with its own task.
- `rm_viewfactor_two_surface_exchange_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_two_surface_exchange_i64`: the forms of this language come with its own task.
- `rm_viewfactor_reradiating_exchange_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_reradiating_exchange_i64`: the forms of this language come with its own task.
- `rm_viewfactor_shielded_plates_exchange_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_shielded_plates_exchange_i64`: the forms of this language come with its own task.
- `rm_viewfactor_sphere_to_coaxial_disk_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_sphere_to_coaxial_disk_i64`: the forms of this language come with its own task.
- `rm_viewfactor_sphere_to_rectangle_corner_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_sphere_to_rectangle_corner_i64`: the forms of this language come with its own task.
- `rm_viewfactor_concentric_spheres_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_concentric_spheres_i64`: the forms of this language come with its own task.
- `rm_viewfactor_sphere_to_parallel_rectangle_offset_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_sphere_to_parallel_rectangle_offset_i64`: the forms of this language come with its own task.
- `rm_viewfactor_sphere_to_coaxial_annulus_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_sphere_to_coaxial_annulus_i64`: the forms of this language come with its own task.
- `rm_viewfactor_crossed_strings_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_crossed_strings_i64`: the forms of this language come with its own task.
- `rm_viewfactor_parallel_strips_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_parallel_strips_i64`: the forms of this language come with its own task.
- `rm_viewfactor_strips_common_edge_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_strips_common_edge_i64`: the forms of this language come with its own task.
- `rm_viewfactor_parallel_strips_offset_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_parallel_strips_offset_i64`: the forms of this language come with its own task.
- `rm_viewfactor_parallel_cylinders_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_parallel_cylinders_i64`: the forms of this language come with its own task.
- `rm_viewfactor_concentric_cylinders_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_concentric_cylinders_i64`: the forms of this language come with its own task.
- `rm_viewfactor_plane_to_tube_row_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_plane_to_tube_row_i64`: the forms of this language come with its own task.
- `rm_viewfactor_strip_to_cylinder_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_strip_to_cylinder_i64`: the forms of this language come with its own task.
- `rm_viewfactor_parallel_cylinders_unequal_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_parallel_cylinders_unequal_i64`: the forms of this language come with its own task.
