# viewfactor, for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-viewfactor/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-viewfactor/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-viewfactor/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-viewfactor/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-viewfactor/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-viewfactor/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-viewfactor/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-viewfactor/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-viewfactor/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-viewfactor/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-viewfactor/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-viewfactor/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-viewfactor/blob/main/vb/README.md)

When two surfaces are at different temperatures, heat travels between them as radiation. A view factor tells you how much of the radiation that leaves one surface lands on the other. It is a number from 0 (the surfaces cannot see each other) to 1 (the first surface sees only the second one). This library gives that number for many common shapes, such as plates, pipes, balls and boxes. Engineers use it to design ovens, furnaces, boilers, heaters, lamps and spacecraft. Scientists and students use it to check their own work. For example, you have two square walls, each 1 metre by 1 metre, that face each other 1 metre apart. You call `parallel_rectangles` with 1, 1 and 1. The answer is about 0.2. This means that one fifth of the radiation that leaves one wall lands on the other wall. You can use any length unit, but you must use the same unit for all lengths in one call.

The assembly is `RiceMath.Viewfactor` (namespace `RiceMath.Viewfactor`, target `net10.0`). Its static class `ViewFactor` has one method for each function of the C library `ricemath_viewfactor_capi`. Each method takes `double`, and most have an overload that takes `float`. The package uses source-generated P/Invoke (`LibraryImport`) and no other package.

## Install

You need .NET 10 or later.

Install with `dotnet add package RiceMath.Viewfactor`. If the registry does not have this version, build it from the source. From a copy of this repository:

1. Build the C library: `cargo build --release -p ricemath-viewfactor-capi`. This gives `target/release/libricemath_viewfactor_capi.so` on Linux, `libricemath_viewfactor_capi.dylib` on macOS, or `ricemath_viewfactor_capi.dll` on Windows.
2. Build the project: `dotnet build csharp/src/RiceMath.Viewfactor.csproj`.
3. Add a reference to the project from your own project: `dotnet add reference path/to/csharp/src/RiceMath.Viewfactor.csproj`.
4. Set the environment variable `RICEMATH_VIEWFACTOR_LIB` to the full path of the C library file from step 1.

```text
cargo build --release -p ricemath-viewfactor-capi
dotnet build csharp/src/RiceMath.Viewfactor.csproj
dotnet add reference path/to/csharp/src/RiceMath.Viewfactor.csproj
export RICEMATH_VIEWFACTOR_LIB=/path/to/target/release/libricemath_viewfactor_capi.so
```

Install the package with this command:

```text
dotnet add package RiceMath.Viewfactor
```

The package has the C library for these platforms (in `runtimes/<platform>/native/`): `linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64` and `win-x64`. The workflow `.github/workflows/nuget.yml` builds each one on a real runner and runs the test replay on the package on it. It uploads the package as the artifact `nuget-package` and publishes nothing. On another platform (for example `linux-musl-x64` or `win-arm64`), build the C library yourself and set `RICEMATH_VIEWFACTOR_LIB`.

To build and test the package on your machine, build the C library, then run `bash csharp/pack.sh`.

The assembly looks for the C library in this order:

1. The file named by the environment variable `RICEMATH_VIEWFACTOR_LIB`.
2. The file next to your program, or in `runtimes/<platform>/native/` next to your program.
3. The system search path of your operating system.

When none of them works, the error names the variable `RICEMATH_VIEWFACTOR_LIB` and the file name that the assembly expects.

## Quick start

Two squares of 1 metre by 1 metre face each other, 1 metre apart. The second call gives a side of -1, which is not allowed:

```csharp
using RiceMath.Viewfactor;

double f = ViewFactor.ParallelRectangles(1.0, 1.0, 1.0);
Console.WriteLine($"parallel rectangles: {f:F6}");
try
{
    ViewFactor.ParallelRectangles(-1.0, 1.0, 1.0);
}
catch (ViewFactorException e)
{
    Console.WriteLine($"kind: {e.Kind}");
    Console.WriteLine($"field: {e.Field}");
    Console.WriteLine($"reason: {e.Reason}");
}
```

```text
parallel rectangles: 0.199825
kind: InvalidInput
field: a
reason: must be at least 0
```

The same call in F#:

```fsharp
open System
open RiceMath.Viewfactor

let f = ViewFactor.ParallelRectangles(1.0, 1.0, 1.0)
printfn "parallel rectangles: %.6f" f
try
    ViewFactor.ParallelRectangles(-1.0, 1.0, 1.0) |> ignore
with :? ViewFactorException as e ->
    printfn "kind: %A" e.Kind
```

The same call in Visual Basic:

```vb
Imports System
Imports RiceMath.Viewfactor

Module Example
    Sub Main()
        Dim f As Double = ViewFactor.ParallelRectangles(1.0, 1.0, 1.0)
        Console.WriteLine("parallel rectangles: " & f.ToString("F6"))
        Try
            ViewFactor.ParallelRectangles(-1.0, 1.0, 1.0)
        Catch e As ViewFactorException
            Console.WriteLine("kind: " & e.Kind.ToString())
        End Try
    End Sub
End Module
```

## How to read an error

A method that gets bad input throws `ViewFactorException`. The process does not stop. The property `Kind` is an `ErrorKind`: `InvalidInput` when an input is not a finite number or is out of range, and `NoValue` when the numbers are valid but the result is not a finite number. The library can also report `NullPointer`, `Panic` and `UnknownError`. The other properties give the details of the error: `Field` (the name of the bad input), `Position`, `Reason`, `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`. A detail that the error does not have is `null`, or an empty string. The package never gives a status code of the C library as a number.

The C library has no callback in its interface, so no method takes a delegate.

## Threads and memory

Each call keeps no memory after the call, and the C library keeps no state. The methods are safe to call from more than one thread. A slice is a `ReadOnlySpan<double>` or a `ReadOnlySpan<float>`. A rectangle is a `Rect` or a `RectF32` (a `readonly record struct` with `X0`, `X1`, `Y0` and `Y1`).

## Functions

All lengths use one unit of your choice. Angles are in radian. A result of a view factor has no unit.

Not in this language: concentric_spheres_batch, reciprocity_batch, two_surface_exchange_batch, batch_kernel. The C library has no entry for them: they are batch functions of the Rust crate that work on whole lists, and a C# program can call the single-value method in a loop.

Functions of the C library without a C# method:

- `rm_viewfactor_error_kind`: it works on a status code, and a status code never goes back to a C# caller. Read `ViewFactorException.Kind` instead.
- `rm_viewfactor_error_kind_name`: it names a status code, and the package gives the kind as the `ErrorKind` enum instead.

### PolygonViewFactor

**In plain words:** Integrates radiation between two flat polygons.

**Inputs:** Two arrays of packed `x, y, z` coordinates in one length unit, planarity
and integration tolerances, maximum depth and maximum accepted intervals per edge.
The last four arguments default to `1e-8`, `1e-10`, `40`, `2048` for double
precision, and `1e-4`, `1e-5`, `40`, `2048` for single precision.

**Result:** An array with five numbers: the two view factors, the two polygon areas
(in squared length units), and the integration error estimate.
Scratch space is private to each call. Complete coordinate triples are required;
the native library checks polygon shape and integration controls and reports errors
through the usual exception type. Both double and single precision are available.

### Version

**In plain words:** Gives the version text of the C library.

**Inputs:** none.  
**Result:** The version text.  
**It fails when:** it does not fail.

### CylinderEndToEnd

**In plain words:** How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two coaxial disks of the same radius.

### CylinderEndToSide

**In plain words:** How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the summation rule: what does not reach the other end reaches the side.

### CylinderSideToEnd

**In plain words:** How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses reciprocity with the area of the side and the area of the end.

### CylinderSideToSelf

**In plain words:** How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the summation rule: the side sees itself and the two ends.

### CoaxialDisks

**In plain words:** How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target.

**Inputs:** `r1` (length, one unit for all lengths): Radius of the first disk. Finite and greater than 0. `r2` (length, one unit for all lengths): Radius of the second disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance between the two disks. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two coaxial disks.

### DiskToCoaxialAnnulus

**In plain words:** How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle.

**Inputs:** `r1` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `r_inner` (length, same unit): Inner radius of the ring. Finite and at least 0. `r_outer` (length, one unit for all lengths): Outer radius of the ring. Finite, greater than 0 and greater than `r_inner`. `h` (length, one unit for all lengths): Distance between the disk and the ring. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It takes the view factor of the disk to a disk of the outer radius and removes the part for a disk of the inner radius.

### ParallelRectangles

**In plain words:** How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other.

**Inputs:** `a` (length, one unit for all lengths): First side of both rectangles. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of both rectangles. Finite and greater than 0. `c` (length, one unit for all lengths): Distance between the two rectangles. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for equal, directly opposed rectangles, written so that it stays accurate for small and large rectangles.

### ParallelRectanglesOffset

**In plain words:** How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles.

**Inputs:** `r1` (`Rect`, lengths in one unit): First rectangle, given by the corners `x0`, `x1`, `y0`, `y1`. All four are finite, with `x0 < x1` and `y0 < y1`. `r2` (`Rect`): Second rectangle, with the same rules as `r1`. It lies in a plane parallel to the first. `z` (length, one unit for all lengths): Distance between the two planes. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It adds and subtracts the closed form for corner pieces of the two rectangles.

### PerpendicularRectangles

**In plain words:** How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box.

**Inputs:** `w` (length, one unit for all lengths): Width of the first rectangle, across the shared edge. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the second rectangle, away from the shared edge. Finite and greater than 0. `l` (length, one unit for all lengths): Length of the shared edge. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two rectangles with a common edge at a right angle.

### SphereToCoaxialDisk

**In plain words:** How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target.

**Inputs:** `r` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the centre of the sphere to the plane of the disk. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for a sphere and a coaxial disk.

### SphereToRectangleCorner

**In plain words:** How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre.

**Inputs:** `a` (length, one unit for all lengths): First side of the rectangle. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of the rectangle. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the centre of the sphere to the plane of the rectangle. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form with an arc tangent for a sphere and a rectangle.

### ConcentricSpheres

**In plain words:** How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell.

**Inputs:** `r_inner` (length, one unit for all lengths): Radius of the inner sphere. Finite and greater than 0. `r_outer` (length, one unit for all lengths): Radius of the outer sphere. Finite, greater than 0 and greater than `r_inner`.  
**Result:** The view factor: a number from 0 to 1 with no unit. It is the share of the outer sphere that the inner sphere takes.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It is the ratio of the two areas: the square of the inner radius over the square of the outer radius.

### CrossedStrings

**In plain words:** How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides.

**Inputs:** `crossed` (length, one unit for all lengths): Sum of the lengths of the two crossed strings. Finite and greater than 0. `uncrossed` (length, one unit for all lengths): Sum of the lengths of the two uncrossed strings. Finite and greater than 0. `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is not a finite number greater than 0. `ViewFactorException` with `Kind` `NoValue` when the result is outside the range 0 to 1 (the lengths do not fit one real shape), or is not finite.  
**Method:** It uses the crossed-strings rule of Hottel: crossed minus uncrossed, divided by two times the width.

### ParallelStrips

**In plain words:** How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width.

**Inputs:** `w` (length, one unit for all lengths): Width of both strips. Finite and greater than 0. `h` (length, one unit for all lengths): Distance between the strips. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two equal, directly opposed strips.

### StripsCommonEdge

**In plain words:** How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof.

**Inputs:** `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0. `w2` (length, one unit for all lengths): Width of the second strip. Finite and greater than 0. `angle` (radian): Angle between the two strips. Finite, greater than 0 and less than pi.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two strips with a common edge.

### ParallelStripsOffset

**In plain words:** How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips.

**Inputs:** `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0. `w2` (length, one unit for all lengths): Width of the second strip. Finite and greater than 0. `s` (length, same unit as the other lengths): Sideways shift of the start of the second strip; it can be negative. Finite number, any sign. `h` (length, one unit for all lengths): Distance between the strips. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the crossed-strings rule on the four distances between the strip ends.

### ParallelCylinders

**In plain words:** How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side.

**Inputs:** `r` (length, one unit for all lengths): Radius of both cylinders. Finite and greater than 0. `d` (length, one unit for all lengths): Distance between the two axes. Finite and at least `2 r` (the pipes may touch, but not overlap).  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two equal cylinders.

### ConcentricCylinders

**In plain words:** How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe.

**Inputs:** `r_inner` (length, one unit for all lengths): Radius of the inner cylinder. Finite and greater than 0. `r_outer` (length, one unit for all lengths): Radius of the outer cylinder. Finite, greater than 0 and greater than `r_inner`.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It is the ratio of the two radii.

### PlaneToTubeRow

**In plain words:** How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger.

**Inputs:** `d` (length, one unit for all lengths): Outer diameter of one tube. Finite and greater than 0. `s` (length, one unit for all lengths): Distance between the centres of two next tubes (the pitch). Finite and at least `d`.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for one pitch of a tube row.

### StripToCylinder

**In plain words:** How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `b1` (length, same unit as the other lengths): Start of the strip, measured on the plane from the foot of the pipe axis. Finite number, any sign. `b2` (length, same unit as the other lengths): End of the strip. Finite and greater than `b1`. `c` (length, one unit for all lengths): Distance from the pipe axis to the plane. Finite and greater than `r`.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the difference of two arc tangents, divided by the width of the strip.

### ElementToParallelRectangle

**In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall.

**Inputs:** `a` (length, one unit for all lengths): First side of the rectangle. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of the rectangle. Finite and greater than 0. `c` (length, one unit for all lengths): Distance from the patch to the plane of the rectangle. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for a small element and a parallel rectangle.

### ElementToPerpendicularRectangle

**In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall.

**Inputs:** `a` (length, one unit for all lengths): Length of the rectangle side that lies in the plane of the patch. Finite and greater than 0. `b` (length, one unit for all lengths): Height of the rectangle, away from the plane of the patch. Finite and greater than 0. `c` (length, one unit for all lengths): Distance from the patch to the plane of the rectangle. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses a closed form with two positive terms, so it stays accurate for a low rectangle.

### ElementToCoaxialDisk

**In plain words:** How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window.

**Inputs:** `r` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the patch to the disk. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form: the square of the ratio r over h, divided by one plus that square.

### ElementToSphere

**In plain words:** How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank.

**Inputs:** `r` (length, one unit for all lengths): Radius of the sphere. Finite and greater than 0. `d` (length, one unit for all lengths): Distance from the patch to the centre of the sphere. Finite and greater than `r` (the patch is outside the ball).  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form: the square of the ratio r over d.

### Reciprocity

**In plain words:** You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas.

**Inputs:** `f12` (no unit): View factor from surface 1 to surface 2. Finite number from 0 to 1. `a1` (area, any unit; same unit as `a2`): Area of surface 1. Finite and greater than 0. `a2` (area): Area of surface 2. Finite and greater than 0.  
**Result:** The view factor from surface 2 to surface 1: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside the range above. `ViewFactorException` with `Kind` `NoValue` when the result is greater than 1, because the three inputs do not fit one real shape.  
**Method:** It uses reciprocity: F21 equals F12 times A1 over A2.

### SummationRemainder

**In plain words:** You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left.

**Inputs:** `known` (list of numbers, no unit): View factors from one surface to the other surfaces, one for each surface that you know. Each is finite and from 0 to 1. The list can be empty.  
**Result:** The view factor that is left: one minus the sum of the list, as a number from 0 to 1. A sum that is above 1 only by rounding gives 0.  
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when a value in the list is outside 0 to 1. `ViewFactorException` with `Kind` `NoValue` when the sum is clearly greater than 1.  
**Method:** It uses the summation rule: all view factors from one surface in a closed space add up to 1.

### AnnulusToCoaxialAnnulus

**In plain words:** View factor between coaxial parallel annuli, using disk superposition and reciprocity.

**Inputs:** `r1_inner`: the value of r1_inner, see the page of the library `r1_outer`: the value of r1_outer, see the page of the library `r2_inner`: the value of r2_inner, see the page of the library `r2_outer`: the value of r2_outer, see the page of the library `h`: the value of h, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

### AnnulusToCoaxialDisk

**In plain words:** View factor from a coaxial parallel annulus to a disk.

**Inputs:** `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `r2`: the value of r2, see the page of the library `h`: the value of h, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

### CoaxialCylindersInnerToOuter

**In plain words:** The view factor from the convex inner side to the concave outer side of equal-length coaxial cylinders.

**Inputs:** `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `l`: the value of l, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

### CoaxialCylindersOuterToEnd

**In plain words:** The view factor from the concave outer side to one end annulus of equal-length coaxial cylinders.

**Inputs:** `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `l`: the value of l, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

### CoaxialCylindersOuterToInner

**In plain words:** The view factor from the concave outer side to the convex inner side of equal-length coaxial cylinders.

**Inputs:** `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `l`: the value of l, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

### CoaxialCylindersOuterToSelf

**In plain words:** The view factor from the concave outer side to itself of equal-length coaxial cylinders.

**Inputs:** `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `l`: the value of l, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

### ConeLateralToBase

**In plain words:** View factor from the lateral surface of a closed right circular cone to its base disk.

**Inputs:** `half_angle`: the value of half_angle, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

### ConeLateralToLateral

**In plain words:** View factor from the lateral surface of a closed right circular cone to itself.

**Inputs:** `half_angle`: the value of half_angle, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

### ElementToParallelAnnulusOffset

**In plain words:** View factor to a parallel annulus with radii <code>r_inner &lt; r_outer</code> and offset <code>e</code>.

**Inputs:** `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `h`: the value of h, see the page of the library `e`: the value of e, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

### ElementToParallelDiskOffset

**In plain words:** View factor to a parallel disk of radius <code>r</code>, height <code>h</code>, and axis offset <code>e</code>.

**Inputs:** `r`: the value of r, see the page of the library `h`: the value of h, see the page of the library `e`: the value of e, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

### ElementToParallelRectangleOffset

**In plain words:** View factor from the origin, normal +z, to a rectangle in the plane <code>z = c</code>.

**Inputs:** `x0`: the value of x0, see the page of the library `x1`: the value of x1, see the page of the library `y0`: the value of y0, see the page of the library `y1`: the value of y1, see the page of the library `c`: the value of c, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

### ElementToPerpendicularRectangleOffset

**In plain words:** View factor from the origin, normal +z, to a rectangle facing it in <code>x = d &gt; 0</code>.

**Inputs:** `d`: the value of d, see the page of the library `y0`: the value of y0, see the page of the library `y1`: the value of y1, see the page of the library `z0`: the value of z0, see the page of the library `z1`: the value of z1, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

### FrustumEndToLateral

**In plain words:** View factor from an end disk of a conical frustum to its lateral surface.

**Inputs:** `r_end`: the value of r_end, see the page of the library `r_other`: the value of r_other, see the page of the library `h`: the value of h, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

### FrustumLateralToEnd

**In plain words:** View factor from the lateral surface of a conical frustum to one of its end disks.

**Inputs:** `r_end`: the value of r_end, see the page of the library `r_other`: the value of r_other, see the page of the library `h`: the value of h, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

### FrustumLateralToLateral

**In plain words:** View factor from the lateral surface of a conical frustum to itself.

**Inputs:** `r1`: the value of r1, see the page of the library `r2`: the value of r2, see the page of the library `h`: the value of h, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

### GrayEnclosureHeatFlows

**In plain words:** Net outward heat flows of an n-surface gray diffuse enclosure.

**Inputs:** `n`: Number of surfaces, at least 1. `f`: View factors, row by row, n by n. `area`: Surface areas, one per surface. `emissivity`: Emissivities, one per surface. `eb`: Black-body emissive powers, one per surface.  
**Result:** The heat flows, one per surface.
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

### ParallelCylindersUnequal

**In plain words:** The view factor from cylinder 1 (radius <code>r1</code>) to cylinder 2 (radius <code>r2</code>), two

**Inputs:** `r1`: the value of r1, see the page of the library `r2`: the value of r2, see the page of the library `d`: the value of d, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

### PerpendicularRectanglesOffset

**In plain words:** View factor between perpendicular rectangles with parallel edges.

**Inputs:** `r1`: A rectangle with the sides x0, x1, y0 and y1. `r2`: A rectangle with the sides x0, x1, y0 and y1.  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

### ReradiatingExchange

**In plain words:** Exchange between two gray diffuse surfaces with a third, adiabatic surface.

**Inputs:** `e1`: the value of e1, see the page of the library `e2`: the value of e2, see the page of the library `a1`: the value of a1, see the page of the library `a2`: the value of a2, see the page of the library `f12`: the value of f12, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

### ShieldedPlatesExchange

**In plain words:** Exchange factor for infinite parallel gray plates with <code>shields</code> identical shields.

**Inputs:** `e1`: the value of e1, see the page of the library `e2`: the value of e2, see the page of the library `e_shield`: the value of e_shield, see the page of the library `shields`: Number of shields, from 0.  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

### SphereToCoaxialAnnulus

**In plain words:** Sphere to a coaxial annulus, without subtracting nearly equal disk factors.

**Inputs:** `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `h`: the value of h, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

### SphereToParallelRectangleOffset

**In plain words:** Sphere at the origin to a rectangle in the plane <code>z = h</code>.

**Inputs:** `x0`: the value of x0, see the page of the library `x1`: the value of x1, see the page of the library `y0`: the value of y0, see the page of the library `y1`: the value of y1, see the page of the library `h`: the value of h, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

### SphereToTriangle

**In plain words:** Sphere at the origin to a triangle, using its unsigned solid angle and nested hypot norms.

**Inputs:** `p0`: A corner of the triangle as three coordinates x, y, z. `p1`: A corner of the triangle as three coordinates x, y, z. `p2`: A corner of the triangle as three coordinates x, y, z.  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

### TwoSurfaceExchange

**In plain words:** Gray diffuse two-surface enclosure exchange factor, normalized to area <code>a1</code>.

**Inputs:** `e1`: the value of e1, see the page of the library `e2`: the value of e2, see the page of the library `a1`: the value of a1, see the page of the library `a2`: the value of a2, see the page of the library `f12`: the value of f12, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorException` with `Kind` `InvalidInput` when an input is outside its range. `ViewFactorException` with `Kind` `NoValue` when the numbers are valid but the result is not a finite number.

## Numbers with an uncertainty

You do not need this section for the plain calls above. Read it when your inputs come from measurements and you want to know how much the result can change.

**Plain calls do not change.** A call with `double` or `float` arguments has the same signature and gives the same bits as before. The uncertain call has the same method name. It takes one `Measured(value, stdDev)` for each input, in the order of the plain call, and gives a `MeasuredResult`. The plain call and the uncertain call, side by side:

```csharp
using System.Globalization;
using RiceMath.Viewfactor;

double plain = ViewFactor.ParallelRectangles(1.0, 1.0, 1.0);
MeasuredResult r = ViewFactor.ParallelRectangles(
    new Measured(1.0, 0.01), new Measured(1.0, 0.01), new Measured(1.0, 0.01));
MeasuredResult w = ViewFactor.ParallelRectangles(
    new Measured(1.0, 0.6), Measured.Exact(1.0), Measured.Exact(1.0));
Console.WriteLine("plain: " + plain.ToString("R", CultureInfo.InvariantCulture));
Console.WriteLine("uncertain: " + r);
Console.WriteLine("warning: " + w);
```

```text
plain: 0.19982489569838735
uncertain: 0.19982489569838735 +/- 0.003217765838571188
warning: 0.19982489569838735 +/- 0.07881884416258235 [near_limit: input a is within 2 standard deviations of its limit]
```

- `Measured.Exact(x)` is an input with no uncertainty (`StdDev` 0). Use it for a length that you know exactly.
- `Warnings` is a list of text. It is empty when there is no warning. An input that is within two standard deviations of its limit gives a `near_limit` warning that names the input, as the last line above shows. It is not a failure, and `ToString` shows it.
- `IsAvailable` is `false` when the library gives no result for these inputs. Then `Value`, `StdDev` and `Gradient` throw a `ViewFactorException` of kind `Unavailable` with the reason.
- A `StdDev` that is negative, infinite or NaN throws a `ViewFactorException` that names `std_dev`.
- Each function has a `Propagate` method, for example `ParallelRectanglesPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr)`. The span `corr` is a row-major correlation matrix with one row and one column for each input, or empty when the inputs are independent.
- `StdDev` has the unit of its input. For a temperature it is a difference of temperature, not a temperature.

The [guide for numbers with an uncertainty](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the same example in each language.

## Release notes

- The assembly gives a method for each function of the C library, for `double` and, where the library has it, for `float`.
- The Rust crate `ricemath-viewfactor` is on crates.io (0.1.0 and 0.1.1, both 2026-12-08). The C# assembly follows its functions.

The notes for the Rust crate are in the [CHANGELOG.md of the repository](https://github.com/ricemath/ricemath-viewfactor/blob/main/CHANGELOG.md). The source of this package is at https://github.com/ricemath/ricemath-viewfactor/tree/main/csharp .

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
