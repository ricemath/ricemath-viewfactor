# viewfactor, for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-viewfactor/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-viewfactor/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-viewfactor/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-viewfactor/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-viewfactor/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-viewfactor/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-viewfactor/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-viewfactor/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-viewfactor/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-viewfactor/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-viewfactor/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-viewfactor/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-viewfactor/blob/main/vb/README.md)

When two surfaces are at different temperatures, heat travels between them as radiation. A view factor tells you how much of the radiation that leaves one surface lands on the other. It is a number from 0 (the surfaces cannot see each other) to 1 (the first surface sees only the second one). This library gives that number for many common shapes, such as plates, pipes, balls and boxes. Engineers use it to design ovens, furnaces, boilers, heaters, lamps and spacecraft. For example, you have two square walls, each 1 metre by 1 metre, that face each other 1 metre apart. You call `parallelRectangles` with 1, 1 and 1. The answer is about 0.2. This means that one fifth of the radiation that leaves one wall lands on the other wall. You can use any length unit, but you must use the same unit for all lengths in one call.

The PHP package is `ricemath/viewfactor`, namespace `RiceMath\Viewfactor`. It needs PHP 8.2 or later and the extension `ffi`. It uses no other package. It calls the C library `ricemath_viewfactor_capi`. The class `ViewFactor` has static methods for `double` numbers and, with the suffix `F32`, for `float` numbers. The class `ViewFactorUncertain` has the methods for inputs with a standard deviation.

## Install

Install with `composer require ricemath/viewfactor`. If the registry does not have this version, build it from a copy of this repository:

1. Copy the folder `php/` to your project.
2. Build the C library: `cargo build --release -p ricemath-viewfactor-capi`. This gives the file `libricemath_viewfactor_capi.so` (`.dylib` on macOS, `ricemath_viewfactor_capi.dll` on Windows) in `target/release/`. Copy it to `php/lib/`, or set the environment variable `RICEMATH_VIEWFACTOR_LIB` to its full path.
3. Tell Composer about the folder with a path repository in the `composer.json` of your project, and ask for the package `ricemath/viewfactor` there:

```json
{
    "repositories": [{ "type": "path", "url": "php" }],
    "require": { "ricemath/viewfactor": "*" }
}
```

Without Composer, use `require 'php/autoload.php';`.

The loader looks for the C library in this order:

1. The file named by the environment variable `RICEMATH_VIEWFACTOR_LIB`.
2. The folder `php/lib/`.
3. The system library search path.

When none works, the exception `ViewFactorException` with the kind `LoadFailed` names each place that was tried.

### The ffi setting and a web server

The command line has `ffi.enable` set to `true` by default. For a web server (PHP-FPM or Apache) the default is `preload`: FFI works only in a file that the server preloads. You have two choices. Set `ffi.enable=1` in `php.ini` (simple, but any script can then use FFI). Or set `ffi.enable=preload`, and give a preload script with `opcache.preload` that loads the classes of this package; then the package works and the other scripts cannot use FFI. A preload script for this package is the two lines `require '/path/to/php/autoload.php';` and a call of `RiceMath\Viewfactor\Library::ffi();`.

## Quick start

Two squares of 1 metre by 1 metre face each other, 1 metre apart. The second call gives a side of -1, which is not allowed. The last call gives a value with a standard deviation. Run it from the folder that holds `php/`.

```php
<?php

declare(strict_types=1);

require 'php/autoload.php';

use RiceMath\Viewfactor\Measured;
use RiceMath\Viewfactor\ViewFactor;
use RiceMath\Viewfactor\ViewFactorException;
use RiceMath\Viewfactor\ViewFactorUncertain;

printf("parallel rectangles: %.6f\n", ViewFactor::parallelRectangles(1.0, 1.0, 1.0));
try {
    ViewFactor::parallelRectangles(-1.0, 1.0, 1.0);
} catch (ViewFactorException $e) {
    echo 'kind: ', $e->kind->name, "\n";
    echo 'field: ', $e->field, "\n";
    echo 'reason: ', $e->reason, "\n";
}
$r = ViewFactorUncertain::parallelRectangles(
    new Measured(1.0, 0.01),
    new Measured(1.0, 0.01),
    new Measured(1.0, 0.01),
);
printf("uncertain: %.6f +- %.6f\n", $r->value, $r->stdDev);
```

```text
parallel rectangles: 0.199825
kind: InvalidInput
field: a
reason: must be at least 0
uncertain: 0.199825 +- 0.003218
```

## How to read an error

A method that gets bad input throws `ViewFactorException`. The process does not stop. The property `kind` is an `ErrorKind`: `InvalidInput` when an input is not a finite number or is out of range, `NoValue` when the numbers are valid but the result is not a finite number, and `LoadFailed` when the C library cannot be loaded. The other properties give the details of the error: `field` (the name of the bad input), `position`, `reason`, `expected`, `found`, `index`, `expectedValue` and `foundValue`. A detail that the error does not have is `null` (or an empty string for `field` and `reason`). The package never gives a status code of the C library as a number.

## Numbers with an uncertainty

A method of `ViewFactorUncertain` has the same name as the plain method. It takes one `Measured(value, stdDev)` for each input, in the order of the plain method. `Measured::exact(x)` gives an input with no uncertainty. The result is a `MeasuredResult` with `value`, `stdDev`, `note` and `noteText`.

Read the note on each call. A note of 0 (`noteText` is `null`) means that there is nothing to report. The note `near_limit` means that an input, plus or minus 2 standard deviations, leaves its range. The note `unavailable` means that the value and the standard deviation are `NaN`.

The methods with the suffix `Propagate` take the values and the standard deviations as two lists, an optional correlation matrix (row by row) and a flag for the gradient. They give a `PropagateResult`. The suffix `F32` after the name uses `float` numbers.

## Threads and memory

The package keeps no state except the loaded library. Each call makes its own memory and frees it at the end of the call.

## Functions

All lengths use one unit of your choice. Angles are in radian. A result of a view factor has no unit. Each line of the table gives the plain methods (`double`, and `F32` for `float`) and the uncertain form with the same name in `ViewFactorUncertain` (also with the suffix `F32`, and with the suffix `Propagate`).

Not in this language: concentric_spheres_batch, reciprocity_batch, two_surface_exchange_batch, batch_kernel. The C library has no entry for them: they are batch functions of the Rust crate that work on whole lists, and a PHP program can call the single-value method in a loop.

Functions of the C library without a PHP method:

- `rm_viewfactor_error_kind_name`: it names a status code, and the package gives the kind as the `ErrorKind` enum instead.

<!-- functions:begin -->
| Function | Forms | Inputs, with unit | Result, with unit |
|---|---|---|---|
| `version` | `version` | none | version text of the C library |
| `reciprocity` | `reciprocity`, `reciprocityF32`, `ViewFactorUncertain::reciprocity` | f12 (no unit), a1 (area), a2 (area) | The view factor from surface 2 to surface 1 |
| `parallelRectangles` | `parallelRectangles`, `parallelRectanglesF32`, `ViewFactorUncertain::parallelRectangles` | a (length), b (length), c (length) | The view factor |
| `perpendicularRectangles` | `perpendicularRectangles`, `perpendicularRectanglesF32`, `ViewFactorUncertain::perpendicularRectangles` | w (length), h (length), l (length) | The view factor |
| `coaxialDisks` | `coaxialDisks`, `coaxialDisksF32`, `ViewFactorUncertain::coaxialDisks` | r1 (length), r2 (length), h (length) | The view factor |
| `diskToCoaxialAnnulus` | `diskToCoaxialAnnulus`, `diskToCoaxialAnnulusF32`, `ViewFactorUncertain::diskToCoaxialAnnulus` | r1 (length), rInner (length), rOuter (length), h (length) | The view factor |
| `cylinderEndToEnd` | `cylinderEndToEnd`, `cylinderEndToEndF32`, `ViewFactorUncertain::cylinderEndToEnd` | r (length), h (length) | The view factor |
| `cylinderEndToSide` | `cylinderEndToSide`, `cylinderEndToSideF32`, `ViewFactorUncertain::cylinderEndToSide` | r (length), h (length) | The view factor |
| `cylinderSideToEnd` | `cylinderSideToEnd`, `cylinderSideToEndF32`, `ViewFactorUncertain::cylinderSideToEnd` | r (length), h (length) | The view factor |
| `cylinderSideToSelf` | `cylinderSideToSelf`, `cylinderSideToSelfF32`, `ViewFactorUncertain::cylinderSideToSelf` | r (length), h (length) | The view factor |
| `sphereToCoaxialDisk` | `sphereToCoaxialDisk`, `sphereToCoaxialDiskF32`, `ViewFactorUncertain::sphereToCoaxialDisk` | r (length), h (length) | The view factor |
| `sphereToRectangleCorner` | `sphereToRectangleCorner`, `sphereToRectangleCornerF32`, `ViewFactorUncertain::sphereToRectangleCorner` | a (length), b (length), h (length) | The view factor |
| `concentricSpheres` | `concentricSpheres`, `concentricSpheresF32`, `ViewFactorUncertain::concentricSpheres` | rInner (length), rOuter (length) | The view factor |
| `crossedStrings` | `crossedStrings`, `crossedStringsF32`, `ViewFactorUncertain::crossedStrings` | crossed (length), uncrossed (length), w1 (length) | The view factor |
| `parallelStrips` | `parallelStrips`, `parallelStripsF32`, `ViewFactorUncertain::parallelStrips` | w (length), h (length) | The view factor |
| `stripsCommonEdge` | `stripsCommonEdge`, `stripsCommonEdgeF32`, `ViewFactorUncertain::stripsCommonEdge` | w1 (length), w2 (length), angle (radian) | The view factor |
| `parallelStripsOffset` | `parallelStripsOffset`, `parallelStripsOffsetF32`, `ViewFactorUncertain::parallelStripsOffset` | w1 (length), w2 (length), s (length), h (length) | The view factor |
| `parallelCylinders` | `parallelCylinders`, `parallelCylindersF32`, `ViewFactorUncertain::parallelCylinders` | r (length), d (length) | The view factor |
| `concentricCylinders` | `concentricCylinders`, `concentricCylindersF32`, `ViewFactorUncertain::concentricCylinders` | rInner (length), rOuter (length) | The view factor |
| `planeToTubeRow` | `planeToTubeRow`, `planeToTubeRowF32`, `ViewFactorUncertain::planeToTubeRow` | d (length), s (length) | The view factor |
| `stripToCylinder` | `stripToCylinder`, `stripToCylinderF32`, `ViewFactorUncertain::stripToCylinder` | r (length), b1 (length), b2 (length), c (length) | The view factor |
| `elementToParallelRectangle` | `elementToParallelRectangle`, `elementToParallelRectangleF32`, `ViewFactorUncertain::elementToParallelRectangle` | a (length), b (length), c (length) | The view factor |
| `elementToPerpendicularRectangle` | `elementToPerpendicularRectangle`, `elementToPerpendicularRectangleF32`, `ViewFactorUncertain::elementToPerpendicularRectangle` | a (length), b (length), c (length) | The view factor |
| `elementToCoaxialDisk` | `elementToCoaxialDisk`, `elementToCoaxialDiskF32`, `ViewFactorUncertain::elementToCoaxialDisk` | r (length), h (length) | The view factor |
| `elementToSphere` | `elementToSphere`, `elementToSphereF32`, `ViewFactorUncertain::elementToSphere` | r (length), d (length) | The view factor |
| `parallelRectanglesOffset` | `parallelRectanglesOffset`, `parallelRectanglesOffsetF32`, `ViewFactorUncertain::parallelRectanglesOffset` | r1 (list), r2 (list), z (length) | The view factor |
| `summationRemainder` | `summationRemainder`, `summationRemainderF32`, `ViewFactorUncertain::summationRemainder` | known (list of numbers) | The view factor that is left |
| `coaxialCylindersOuterToInner` | `coaxialCylindersOuterToInner`, `coaxialCylindersOuterToInnerF32`, `ViewFactorUncertain::coaxialCylindersOuterToInner` | rInner (number), rOuter (number), l (number) | number |
| `coaxialCylindersInnerToOuter` | `coaxialCylindersInnerToOuter`, `coaxialCylindersInnerToOuterF32`, `ViewFactorUncertain::coaxialCylindersInnerToOuter` | rInner (number), rOuter (number), l (number) | number |
| `coaxialCylindersOuterToSelf` | `coaxialCylindersOuterToSelf`, `coaxialCylindersOuterToSelfF32`, `ViewFactorUncertain::coaxialCylindersOuterToSelf` | rInner (number), rOuter (number), l (number) | number |
| `coaxialCylindersOuterToEnd` | `coaxialCylindersOuterToEnd`, `coaxialCylindersOuterToEndF32`, `ViewFactorUncertain::coaxialCylindersOuterToEnd` | rInner (number), rOuter (number), l (number) | number |
| `annulusToCoaxialDisk` | `annulusToCoaxialDisk`, `annulusToCoaxialDiskF32`, `ViewFactorUncertain::annulusToCoaxialDisk` | rInner (number), rOuter (number), r2 (number), h (number) | number |
| `annulusToCoaxialAnnulus` | `annulusToCoaxialAnnulus`, `annulusToCoaxialAnnulusF32`, `ViewFactorUncertain::annulusToCoaxialAnnulus` | r1Inner (number), r1Outer (number), r2Inner (number), r2Outer (number), h (number) | number |
| `elementToParallelRectangleOffset` | `elementToParallelRectangleOffset`, `elementToParallelRectangleOffsetF32`, `ViewFactorUncertain::elementToParallelRectangleOffset` | x0 (number), x1 (number), y0 (number), y1 (number), c (number) | number |
| `elementToPerpendicularRectangleOffset` | `elementToPerpendicularRectangleOffset`, `elementToPerpendicularRectangleOffsetF32`, `ViewFactorUncertain::elementToPerpendicularRectangleOffset` | d (number), y0 (number), y1 (number), z0 (number), z1 (number) | number |
| `elementToParallelDiskOffset` | `elementToParallelDiskOffset`, `elementToParallelDiskOffsetF32`, `ViewFactorUncertain::elementToParallelDiskOffset` | r (number), h (number), e (number) | number |
| `elementToParallelAnnulusOffset` | `elementToParallelAnnulusOffset`, `elementToParallelAnnulusOffsetF32`, `ViewFactorUncertain::elementToParallelAnnulusOffset` | rInner (number), rOuter (number), h (number), e (number) | number |
| `perpendicularRectanglesOffset` | `perpendicularRectanglesOffset`, `perpendicularRectanglesOffsetF32`, `ViewFactorUncertain::perpendicularRectanglesOffset` | r1 (list), r2 (list) | The view factor |
| `twoSurfaceExchange` | `twoSurfaceExchange`, `twoSurfaceExchangeF32`, `ViewFactorUncertain::twoSurfaceExchange` | e1 (number), e2 (number), a1 (number), a2 (number), f12 (number) | number |
| `reradiatingExchange` | `reradiatingExchange`, `reradiatingExchangeF32`, `ViewFactorUncertain::reradiatingExchange` | e1 (number), e2 (number), a1 (number), a2 (number), f12 (number) | number |
| `sphereToParallelRectangleOffset` | `sphereToParallelRectangleOffset`, `sphereToParallelRectangleOffsetF32`, `ViewFactorUncertain::sphereToParallelRectangleOffset` | x0 (number), x1 (number), y0 (number), y1 (number), h (number) | number |
| `sphereToCoaxialAnnulus` | `sphereToCoaxialAnnulus`, `sphereToCoaxialAnnulusF32`, `ViewFactorUncertain::sphereToCoaxialAnnulus` | rInner (number), rOuter (number), h (number) | number |
| `parallelCylindersUnequal` | `parallelCylindersUnequal`, `parallelCylindersUnequalF32`, `ViewFactorUncertain::parallelCylindersUnequal` | r1 (number), r2 (number), d (number) | number |
| `coneLateralToBase` | `coneLateralToBase`, `coneLateralToBaseF32`, `ViewFactorUncertain::coneLateralToBase` | halfAngle (number) | number |
| `coneLateralToLateral` | `coneLateralToLateral`, `coneLateralToLateralF32`, `ViewFactorUncertain::coneLateralToLateral` | halfAngle (number) | number |
| `frustumEndToLateral` | `frustumEndToLateral`, `frustumEndToLateralF32`, `ViewFactorUncertain::frustumEndToLateral` | rEnd (number), rOther (number), h (number) | number |
| `frustumLateralToEnd` | `frustumLateralToEnd`, `frustumLateralToEndF32`, `ViewFactorUncertain::frustumLateralToEnd` | rEnd (number), rOther (number), h (number) | number |
| `frustumLateralToLateral` | `frustumLateralToLateral`, `frustumLateralToLateralF32`, `ViewFactorUncertain::frustumLateralToLateral` | r1 (number), r2 (number), h (number) | number |
| `shieldedPlatesExchange` | `shieldedPlatesExchange`, `shieldedPlatesExchangeF32` | e1 (number), e2 (number), eShield (number), shields (list) | number |
| `sphereToTriangle` | `sphereToTriangle`, `sphereToTriangleF32`, `ViewFactorUncertain::sphereToTriangle` | p0 (number), p1 (number), p2 (length) | The view factor |
| `grayEnclosureHeatFlows` | `grayEnclosureHeatFlows`, `grayEnclosureHeatFlowsF32` | n (list), f (no unit), area (area), emissivity (no unit), eb (power for each area) | The net heat flow out of each surface, written into `q`, in area unit times the unit of `eb`. A positive value means that the surface loses heat. For two surfaces with `f = [0, 1, 1, 0]`, areas 1 and 1, emissivities 0.8 and 0.8 and `eb` 5.67 and 0.567 the result is 3.402 and -3.402 |
| `polygonViewFactor` | `polygonViewFactor`, `polygonViewFactorF32` | a (number), b (length), flatTol (number), relTol (number), maxDepth (list), maxLeaves (list) | `F_ab`, `F_ba`, the area of `a`, the area of `b` and an error estimate. The view factors are numbers from 0 to 1 with no unit |
<!-- functions:end -->

<!-- sections:begin -->
### reciprocity

**In plain words:** You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas.

### parallelRectangles

**In plain words:** How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other.

### perpendicularRectangles

**In plain words:** How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box.

### coaxialDisks

**In plain words:** How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target.

### diskToCoaxialAnnulus

**In plain words:** How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle.

### cylinderEndToEnd

**In plain words:** How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity.

### cylinderEndToSide

**In plain words:** How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall.

### cylinderSideToEnd

**In plain words:** How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction.

### cylinderSideToSelf

**In plain words:** How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can.

### sphereToCoaxialDisk

**In plain words:** How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target.

### sphereToRectangleCorner

**In plain words:** How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre.

### concentricSpheres

**In plain words:** How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell.

### crossedStrings

**In plain words:** How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides.

### parallelStrips

**In plain words:** How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width.

### stripsCommonEdge

**In plain words:** How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof.

### parallelStripsOffset

**In plain words:** How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips.

### parallelCylinders

**In plain words:** How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side.

### concentricCylinders

**In plain words:** How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe.

### planeToTubeRow

**In plain words:** How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger.

### stripToCylinder

**In plain words:** How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees.

### elementToParallelRectangle

**In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall.

### elementToPerpendicularRectangle

**In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall.

### elementToCoaxialDisk

**In plain words:** How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window.

### elementToSphere

**In plain words:** How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank.

### parallelRectanglesOffset

**In plain words:** How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles.

### summationRemainder

**In plain words:** You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left.

### perpendicularRectanglesOffset

**In plain words:** How much of the radiation that leaves one rectangle lands on another rectangle in a plane at a right angle? The rectangles can have different sizes and positions.

### sphereToTriangle

**In plain words:** How much of the radiation that leaves a ball lands on a flat triangle? Give the three corners relative to the ball centre.

### grayEnclosureHeatFlows

**In plain words:** How much net heat leaves each wall of a closed space? Give the view factors, areas, surface properties and radiation powers of all walls.

### polygonViewFactor

**In plain words:** How much of the radiation that leaves one flat polygon lands on another flat polygon, in any position? Give the corners of each polygon in order; the front side is the side from which the corners run counterclockwise.

<!-- sections:end -->

## Release notes

Install with `composer require ricemath/viewfactor`. If the registry does not have this version, build it from a copy of this repository using the steps above.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
