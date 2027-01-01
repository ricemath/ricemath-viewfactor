# viewfactor, for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-viewfactor/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-viewfactor/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-viewfactor/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-viewfactor/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-viewfactor/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-viewfactor/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-viewfactor/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-viewfactor/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-viewfactor/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-viewfactor/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-viewfactor/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-viewfactor/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-viewfactor/blob/main/vb/README.md)

When two surfaces are at different temperatures, heat travels between them as radiation. A view factor tells you how much of the radiation that leaves one surface lands on the other. It is a number from 0 (the surfaces cannot see each other) to 1 (the first surface sees only the second one). This library gives that number for many common shapes, such as plates, pipes, balls and boxes.

The Swift package is `RiceMathViewfactor`. It is a thin layer over the C library `ricemath_viewfactor_capi`. It does no calculation of its own. Each function throws an error when the input is not valid, and gives a `Double` or a `Float` result (`Float` uses single precision). It is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Install

You need Swift 6 or later on Linux and the Rust tool `cargo`. The package is not on a package index. Use the source folder of this repository:

1. Build the C library: `cargo build --release -p ricemath-viewfactor-capi`. This gives the file `libricemath_viewfactor_capi.so` in `target/release/`.
2. In the `Package.swift` of your program, add a path dependency on the folder `swift/` of this repository: `.package(path: "../ricemath-viewfactor/swift")`. Add the product to your target: `.product(name: "RiceMathViewfactor", package: "swift")`.
3. Build your program with the folder of the C library given to the linker, and run it with the same folder in the library path:

```text
swift build -Xlinker -L/path/to/target/release -Xlinker -rpath -Xlinker /path/to/target/release
```

## Quick start

Two squares of 1 metre by 1 metre face each other, 1 metre apart. The second call gives a side of -1, which is not allowed. The last call has an input with a standard deviation:

```swift
import Foundation
import RiceMathViewfactor

let f = try parallelRectangles(1.0, 1.0, 1.0)
print(String(format: "parallel rectangles: %.6f", f))

do {
    _ = try parallelRectangles(-1.0, 1.0, 1.0)
} catch let error as ViewFactorError {
    print("kind: \(error.kind)")
    print("field: \(error.field)")
    print("reason: \(error.reason)")
}

let r = try parallelRectangles(
    Measured(1.0, stdDev: 0.01), Measured(1.0, stdDev: 0.01), Measured(1.0))
print(String(format: "uncertain: %.6f +- %.6f", r.value, r.stdDev))
print("note: \(r.note ?? "none")")
```

```text
parallel rectangles: 0.199825
kind: invalidInput
field: a
reason: must be at least 0
uncertain: 0.199825 +- 0.001858
note: none
```

## How to read an error

A function that gets bad input throws `ViewFactorError`. Its `kind` is an `ErrorKind`: `.invalidInput` when an input is not a finite number or is out of range, and `.noValue` when the numbers are valid but the result is not a finite number. `field` is the name of the bad input, `reason` says why, and `position` is the zero-based place of the bad input in the call (`nil` when no input is named). An array with the wrong length for the call also gives `.invalidInput`.

```swift
do {
    _ = try parallelRectangles(-1.0, 1.0, 1.0)
} catch let error as ViewFactorError {
    print(error.kind, error.field)
}
```

## Numbers with an uncertainty

Read this section when your inputs come from measurements and you want to know how much the result can change. A call with `Measured` arguments has the same name as the plain call. Make an input with `Measured(value, stdDev: sd)`; `Measured(value)` is an exact input (standard deviation 0). The result is a `MeasuredResult`:

- `value` is the nominal result.
- `stdDev` is the standard deviation of the result. It has the unit of the result.
- `note` is a text, or `nil` when there is no note. The note `near_limit` names an input that is within two standard deviations of its limit. The note `unavailable` means that the library gives no result for these inputs; then `value` and `stdDev` are not numbers. `noteCode` is the number of the note.

The `Propagate` form of a function, for example `parallelRectanglesPropagate(value, stdDev, corr: nil)`, takes arrays of values and standard deviations, and a row-major matrix of correlations (`nil` for independent inputs). It gives a `PropagatedResult` with the same fields and a `gradient`: the partial derivatives of the result for each input.

## Functions

All lengths use one unit of your choice. Angles are in radian. A view factor has no unit. Each function takes `Double` arguments. A second function of the same name takes `Float` arguments (single precision), and a third takes `Measured` arguments (`MeasuredF32` for `Float`). `Rect` is a rectangle with the sides `x0`, `x1`, `y0` and `y1`.

Not in this language: concentric_spheres_batch, reciprocity_batch, two_surface_exchange_batch, batch_kernel. The C library has no entry for them: they are batch functions of the Rust crate that work on whole lists, and a Swift program can call the single-value function in a loop.

<!-- swift-functions:begin -->

### Table of functions

| Function | Inputs (unit) | Result (unit) | Forms |
|---|---|---|---|
| `annulusToCoaxialAnnulus` | `r1_inner`: the value of r1_inner, see the page of the library `r1_outer`: the value of r1_outer, see the page of the library `r2_inner`: the value of r2_inner, see the page of the library `r2_outer`: the value of r2_outer, see the page of the library `h`: the value of h, see the page of the library | The result of the function (no unit for a view factor). | Double, Float, MeasuredF32, Measured |
| `annulusToCoaxialAnnulusPropagate` | `value` and `stdDev` (arrays; the order and the units of `annulusToCoaxialAnnulus`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `annulusToCoaxialDisk` | `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `r2`: the value of r2, see the page of the library `h`: the value of h, see the page of the library | The result of the function (no unit for a view factor). | Double, Float, MeasuredF32, Measured |
| `annulusToCoaxialDiskPropagate` | `value` and `stdDev` (arrays; the order and the units of `annulusToCoaxialDisk`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `coaxialCylindersInnerToOuter` | `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `l`: the value of l, see the page of the library | The result of the function (no unit for a view factor). | Double, Float, MeasuredF32, Measured |
| `coaxialCylindersInnerToOuterPropagate` | `value` and `stdDev` (arrays; the order and the units of `coaxialCylindersInnerToOuter`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `coaxialCylindersOuterToEnd` | `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `l`: the value of l, see the page of the library | The result of the function (no unit for a view factor). | Double, Float, MeasuredF32, Measured |
| `coaxialCylindersOuterToEndPropagate` | `value` and `stdDev` (arrays; the order and the units of `coaxialCylindersOuterToEnd`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `coaxialCylindersOuterToInner` | `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `l`: the value of l, see the page of the library | The result of the function (no unit for a view factor). | Double, Float, MeasuredF32, Measured |
| `coaxialCylindersOuterToInnerPropagate` | `value` and `stdDev` (arrays; the order and the units of `coaxialCylindersOuterToInner`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `coaxialCylindersOuterToSelf` | `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `l`: the value of l, see the page of the library | The result of the function (no unit for a view factor). | Double, Float, MeasuredF32, Measured |
| `coaxialCylindersOuterToSelfPropagate` | `value` and `stdDev` (arrays; the order and the units of `coaxialCylindersOuterToSelf`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `coaxialDisks` | `r1` (length, one unit for all lengths); `r2` (length, one unit for all lengths); `h` (length, one unit for all lengths) | The view factor: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `coaxialDisksPropagate` | `value` and `stdDev` (arrays; the order and the units of `coaxialDisks`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `concentricCylinders` | `r_inner` (length, one unit for all lengths); `r_outer` (length, one unit for all lengths) | The view factor: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `concentricCylindersPropagate` | `value` and `stdDev` (arrays; the order and the units of `concentricCylinders`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `concentricSpheres` | `r_inner` (length, one unit for all lengths); `r_outer` (length, one unit for all lengths) | The view factor: a number from 0 to 1 with no unit. It is the share of the outer sphere that the inner sphere takes. | Double, Float, MeasuredF32, Measured |
| `concentricSpheresPropagate` | `value` and `stdDev` (arrays; the order and the units of `concentricSpheres`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `coneLateralToBase` | `half_angle`: the value of half_angle, see the page of the library | The result of the function (no unit for a view factor). | Double, Float, MeasuredF32, Measured |
| `coneLateralToBasePropagate` | `value` and `stdDev` (arrays; the order and the units of `coneLateralToBase`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `coneLateralToLateral` | `half_angle`: the value of half_angle, see the page of the library | The result of the function (no unit for a view factor). | Double, Float, MeasuredF32, Measured |
| `coneLateralToLateralPropagate` | `value` and `stdDev` (arrays; the order and the units of `coneLateralToLateral`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `crossedStrings` | `crossed` (length, one unit for all lengths); `uncrossed` (length, one unit for all lengths); `w1` (length, one unit for all lengths) | The view factor: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `crossedStringsPropagate` | `value` and `stdDev` (arrays; the order and the units of `crossedStrings`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `cylinderEndToEnd` | `r` (length, one unit for all lengths); `h` (length, one unit for all lengths) | The view factor: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `cylinderEndToEndPropagate` | `value` and `stdDev` (arrays; the order and the units of `cylinderEndToEnd`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `cylinderEndToSide` | `r` (length, one unit for all lengths); `h` (length, one unit for all lengths) | The view factor: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `cylinderEndToSidePropagate` | `value` and `stdDev` (arrays; the order and the units of `cylinderEndToSide`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `cylinderSideToEnd` | `r` (length, one unit for all lengths); `h` (length, one unit for all lengths) | The view factor: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `cylinderSideToEndPropagate` | `value` and `stdDev` (arrays; the order and the units of `cylinderSideToEnd`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `cylinderSideToSelf` | `r` (length, one unit for all lengths); `h` (length, one unit for all lengths) | The view factor: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `cylinderSideToSelfPropagate` | `value` and `stdDev` (arrays; the order and the units of `cylinderSideToSelf`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `diskToCoaxialAnnulus` | `r1` (length, one unit for all lengths); `r_inner` (length, same unit); `r_outer` (length, one unit for all lengths); `h` (length, one unit for all lengths) | The view factor: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `diskToCoaxialAnnulusPropagate` | `value` and `stdDev` (arrays; the order and the units of `diskToCoaxialAnnulus`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `elementToCoaxialDisk` | `r` (length, one unit for all lengths); `h` (length, one unit for all lengths) | The view factor: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `elementToCoaxialDiskPropagate` | `value` and `stdDev` (arrays; the order and the units of `elementToCoaxialDisk`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `elementToParallelAnnulusOffset` | `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `h`: the value of h, see the page of the library `e`: the value of e, see the page of the library | The result of the function (no unit for a view factor). | Double, Float, MeasuredF32, Measured |
| `elementToParallelAnnulusOffsetPropagate` | `value` and `stdDev` (arrays; the order and the units of `elementToParallelAnnulusOffset`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `elementToParallelDiskOffset` | `r`: the value of r, see the page of the library `h`: the value of h, see the page of the library `e`: the value of e, see the page of the library | The result of the function (no unit for a view factor). | Double, Float, MeasuredF32, Measured |
| `elementToParallelDiskOffsetPropagate` | `value` and `stdDev` (arrays; the order and the units of `elementToParallelDiskOffset`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `elementToParallelRectangle` | `a` (length, one unit for all lengths); `b` (length, one unit for all lengths); `c` (length, one unit for all lengths) | The view factor: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `elementToParallelRectangleOffset` | `x0`: the value of x0, see the page of the library `x1`: the value of x1, see the page of the library `y0`: the value of y0, see the page of the library `y1`: the value of y1, see the page of the library `c`: the value of c, see the page of the library | The result of the function (no unit for a view factor). | Double, Float, MeasuredF32, Measured |
| `elementToParallelRectangleOffsetPropagate` | `value` and `stdDev` (arrays; the order and the units of `elementToParallelRectangleOffset`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `elementToParallelRectanglePropagate` | `value` and `stdDev` (arrays; the order and the units of `elementToParallelRectangle`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `elementToPerpendicularRectangle` | `a` (length, one unit for all lengths); `b` (length, one unit for all lengths); `c` (length, one unit for all lengths) | The view factor: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `elementToPerpendicularRectangleOffset` | `d`: the value of d, see the page of the library `y0`: the value of y0, see the page of the library `y1`: the value of y1, see the page of the library `z0`: the value of z0, see the page of the library `z1`: the value of z1, see the page of the library | The result of the function (no unit for a view factor). | Double, Float, MeasuredF32, Measured |
| `elementToPerpendicularRectangleOffsetPropagate` | `value` and `stdDev` (arrays; the order and the units of `elementToPerpendicularRectangleOffset`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `elementToPerpendicularRectanglePropagate` | `value` and `stdDev` (arrays; the order and the units of `elementToPerpendicularRectangle`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `elementToSphere` | `r` (length, one unit for all lengths); `d` (length, one unit for all lengths); `r` (the patch is outside the ball) | The view factor: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `elementToSpherePropagate` | `value` and `stdDev` (arrays; the order and the units of `elementToSphere`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `frustumEndToLateral` | `r_end`: the value of r_end, see the page of the library `r_other`: the value of r_other, see the page of the library `h`: the value of h, see the page of the library | The result of the function (no unit for a view factor). | Double, Float, MeasuredF32, Measured |
| `frustumEndToLateralPropagate` | `value` and `stdDev` (arrays; the order and the units of `frustumEndToLateral`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `frustumLateralToEnd` | `r_end`: the value of r_end, see the page of the library `r_other`: the value of r_other, see the page of the library `h`: the value of h, see the page of the library | The result of the function (no unit for a view factor). | Double, Float, MeasuredF32, Measured |
| `frustumLateralToEndPropagate` | `value` and `stdDev` (arrays; the order and the units of `frustumLateralToEnd`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `frustumLateralToLateral` | `r1`: the value of r1, see the page of the library `r2`: the value of r2, see the page of the library `h`: the value of h, see the page of the library | The result of the function (no unit for a view factor). | Double, Float, MeasuredF32, Measured |
| `frustumLateralToLateralPropagate` | `value` and `stdDev` (arrays; the order and the units of `frustumLateralToLateral`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `grayEnclosureHeatFlows` | `n`: Number of surfaces, at least 1. `f`: View factors, row by row, n by n. `area`: Surface areas, one per surface. `emissivity`: Emissivities, one per surface. `eb`: Black-body emissive powers, one per surface. | The heat flows, one per surface. | Double, Float |
| `parallelCylinders` | `r` (length, one unit for all lengths); `d` (length, one unit for all lengths) | The view factor: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `parallelCylindersPropagate` | `value` and `stdDev` (arrays; the order and the units of `parallelCylinders`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `parallelCylindersUnequal` | `r1`: the value of r1, see the page of the library `r2`: the value of r2, see the page of the library `d`: the value of d, see the page of the library | The result of the function (no unit for a view factor). | Double, Float, MeasuredF32, Measured |
| `parallelCylindersUnequalPropagate` | `value` and `stdDev` (arrays; the order and the units of `parallelCylindersUnequal`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `parallelRectangles` | `a` (length, one unit for all lengths); `b` (length, one unit for all lengths); `c` (length, one unit for all lengths) | The view factor: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `parallelRectanglesOffset` | `r1` (`Rect`, lengths in one unit); `r2` (`Rect`); `z` (length, one unit for all lengths) | The view factor: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `parallelRectanglesOffsetPropagate` | `value` and `stdDev` (arrays; the order and the units of `parallelRectanglesOffset`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `parallelRectanglesPropagate` | `value` and `stdDev` (arrays; the order and the units of `parallelRectangles`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `parallelStrips` | `w` (length, one unit for all lengths); `h` (length, one unit for all lengths) | The view factor: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `parallelStripsOffset` | `w1` (length, one unit for all lengths); `w2` (length, one unit for all lengths); `s` (length, same unit as the other lengths); `h` (length, one unit for all lengths) | The view factor: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `parallelStripsOffsetPropagate` | `value` and `stdDev` (arrays; the order and the units of `parallelStripsOffset`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `parallelStripsPropagate` | `value` and `stdDev` (arrays; the order and the units of `parallelStrips`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `perpendicularRectangles` | `w` (length, one unit for all lengths); `h` (length, one unit for all lengths); `l` (length, one unit for all lengths) | The view factor: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `perpendicularRectanglesOffset` | `r1`: A rectangle with the sides x0, x1, y0 and y1. `r2`: A rectangle with the sides x0, x1, y0 and y1. | The result of the function (no unit for a view factor). | Double, Float, MeasuredF32, Measured |
| `perpendicularRectanglesOffsetPropagate` | `value` and `stdDev` (arrays; the order and the units of `perpendicularRectanglesOffset`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `perpendicularRectanglesPropagate` | `value` and `stdDev` (arrays; the order and the units of `perpendicularRectangles`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `planeToTubeRow` | `d` (length, one unit for all lengths); `s` (length, one unit for all lengths) | The view factor: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `planeToTubeRowPropagate` | `value` and `stdDev` (arrays; the order and the units of `planeToTubeRow`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `reciprocity` | `f12` (no unit); `a1` (area, any unit; same unit as `a2`); `a2` (area) | The view factor from surface 2 to surface 1: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `reciprocityPropagate` | `value` and `stdDev` (arrays; the order and the units of `reciprocity`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `reradiatingExchange` | `e1`: the value of e1, see the page of the library `e2`: the value of e2, see the page of the library `a1`: the value of a1, see the page of the library `a2`: the value of a2, see the page of the library `f12`: the value of f12, see the page of the library | The result of the function (no unit for a view factor). | Double, Float, MeasuredF32, Measured |
| `reradiatingExchangePropagate` | `value` and `stdDev` (arrays; the order and the units of `reradiatingExchange`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `shieldedPlatesExchange` | `e1`: the value of e1, see the page of the library `e2`: the value of e2, see the page of the library `e_shield`: the value of e_shield, see the page of the library `shields`: Number of shields, from 0. | The result of the function (no unit for a view factor). | Double, Float, MeasuredF32, Measured |
| `shieldedPlatesExchangePropagate` | `value` and `stdDev` (arrays; the order and the units of `shieldedPlatesExchange`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `sphereToCoaxialAnnulus` | `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `h`: the value of h, see the page of the library | The result of the function (no unit for a view factor). | Double, Float, MeasuredF32, Measured |
| `sphereToCoaxialAnnulusPropagate` | `value` and `stdDev` (arrays; the order and the units of `sphereToCoaxialAnnulus`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `sphereToCoaxialDisk` | `r` (length, one unit for all lengths); `h` (length, one unit for all lengths) | The view factor: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `sphereToCoaxialDiskPropagate` | `value` and `stdDev` (arrays; the order and the units of `sphereToCoaxialDisk`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `sphereToParallelRectangleOffset` | `x0`: the value of x0, see the page of the library `x1`: the value of x1, see the page of the library `y0`: the value of y0, see the page of the library `y1`: the value of y1, see the page of the library `h`: the value of h, see the page of the library | The result of the function (no unit for a view factor). | Double, Float, MeasuredF32, Measured |
| `sphereToParallelRectangleOffsetPropagate` | `value` and `stdDev` (arrays; the order and the units of `sphereToParallelRectangleOffset`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `sphereToRectangleCorner` | `a` (length, one unit for all lengths); `b` (length, one unit for all lengths); `h` (length, one unit for all lengths) | The view factor: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `sphereToRectangleCornerPropagate` | `value` and `stdDev` (arrays; the order and the units of `sphereToRectangleCorner`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `sphereToTriangle` | `p0`: A corner of the triangle as three coordinates x, y, z. `p1`: A corner of the triangle as three coordinates x, y, z. `p2`: A corner of the triangle as three coordinates x, y, z. | The result of the function (no unit for a view factor). | Double, Float |
| `stripToCylinder` | `r` (length, one unit for all lengths); `b1` (length, same unit as the other lengths); `b2` (length, same unit as the other lengths); `c` (length, one unit for all lengths) | The view factor: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `stripToCylinderPropagate` | `value` and `stdDev` (arrays; the order and the units of `stripToCylinder`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `stripsCommonEdge` | `w1` (length, one unit for all lengths); `w2` (length, one unit for all lengths); `angle` (radian) | The view factor: a number from 0 to 1 with no unit. | Double, Float, MeasuredF32, Measured |
| `stripsCommonEdgePropagate` | `value` and `stdDev` (arrays; the order and the units of `stripsCommonEdge`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `summationRemainder` | `known` (list of numbers, no unit) | The view factor that is left: one minus the sum of the list, as a number from 0 to 1. A sum that is above 1 only by rounding gives 0. | Double, Float |
| `twoSurfaceExchange` | `e1`: the value of e1, see the page of the library `e2`: the value of e2, see the page of the library `a1`: the value of a1, see the page of the library `a2`: the value of a2, see the page of the library `f12`: the value of f12, see the page of the library | The result of the function (no unit for a view factor). | Double, Float, MeasuredF32, Measured |
| `twoSurfaceExchangePropagate` | `value` and `stdDev` (arrays; the order and the units of `twoSurfaceExchange`); `corr` (optional matrix of correlations, no unit) | value (unit of the result), standard deviation (unit of the result), note and gradient | Double, Float |
| `version` | none | the version text of the C library | text |
| `noteText` | `note` (note code, no unit) | the text of the note | text |

Each function above also has a `Propagate` form (47 of them), which takes arrays of values and standard deviations and an optional correlation matrix.

Functions of the C library without a Swift call:

- `rm_viewfactor_annulus_to_coaxial_annulus_i64`: the forms of this language come with its own task.
- `rm_viewfactor_annulus_to_coaxial_annulus_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_annulus_to_coaxial_disk_i64`: the forms of this language come with its own task.
- `rm_viewfactor_annulus_to_coaxial_disk_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_coaxial_cylinders_inner_to_outer_i64`: the forms of this language come with its own task.
- `rm_viewfactor_coaxial_cylinders_inner_to_outer_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_coaxial_cylinders_outer_to_end_i64`: the forms of this language come with its own task.
- `rm_viewfactor_coaxial_cylinders_outer_to_end_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_coaxial_cylinders_outer_to_inner_i64`: the forms of this language come with its own task.
- `rm_viewfactor_coaxial_cylinders_outer_to_inner_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_coaxial_cylinders_outer_to_self_i64`: the forms of this language come with its own task.
- `rm_viewfactor_coaxial_cylinders_outer_to_self_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_coaxial_disks_i64`: the forms of this language come with its own task.
- `rm_viewfactor_coaxial_disks_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_concentric_cylinders_i64`: the forms of this language come with its own task.
- `rm_viewfactor_concentric_cylinders_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_concentric_spheres_i64`: the forms of this language come with its own task.
- `rm_viewfactor_concentric_spheres_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_cone_lateral_to_base_i64`: the forms of this language come with its own task.
- `rm_viewfactor_cone_lateral_to_base_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_cone_lateral_to_lateral_i64`: the forms of this language come with its own task.
- `rm_viewfactor_cone_lateral_to_lateral_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_crossed_strings_i64`: the forms of this language come with its own task.
- `rm_viewfactor_crossed_strings_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_cylinder_end_to_end_i64`: the forms of this language come with its own task.
- `rm_viewfactor_cylinder_end_to_end_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_cylinder_end_to_side_i64`: the forms of this language come with its own task.
- `rm_viewfactor_cylinder_end_to_side_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_cylinder_side_to_end_i64`: the forms of this language come with its own task.
- `rm_viewfactor_cylinder_side_to_end_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_cylinder_side_to_self_i64`: the forms of this language come with its own task.
- `rm_viewfactor_cylinder_side_to_self_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_disk_to_coaxial_annulus_i64`: the forms of this language come with its own task.
- `rm_viewfactor_disk_to_coaxial_annulus_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_coaxial_disk_i64`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_coaxial_disk_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_parallel_annulus_offset_i64`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_parallel_annulus_offset_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_parallel_disk_offset_i64`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_parallel_disk_offset_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_parallel_rectangle_i64`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_parallel_rectangle_offset_i64`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_parallel_rectangle_offset_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_parallel_rectangle_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_perpendicular_rectangle_i64`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_perpendicular_rectangle_offset_i64`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_perpendicular_rectangle_offset_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_perpendicular_rectangle_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_sphere_i64`: the forms of this language come with its own task.
- `rm_viewfactor_element_to_sphere_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_error_kind`: it works on a status code; read ViewFactorError.kind instead.
- `rm_viewfactor_error_kind_name`: it names a status code; the package gives the kind as the ErrorKind enum.
- `rm_viewfactor_frustum_end_to_lateral_i64`: the forms of this language come with its own task.
- `rm_viewfactor_frustum_end_to_lateral_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_frustum_lateral_to_end_i64`: the forms of this language come with its own task.
- `rm_viewfactor_frustum_lateral_to_end_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_frustum_lateral_to_lateral_i64`: the forms of this language come with its own task.
- `rm_viewfactor_frustum_lateral_to_lateral_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_parallel_cylinders_i64`: the forms of this language come with its own task.
- `rm_viewfactor_parallel_cylinders_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_parallel_cylinders_unequal_i64`: the forms of this language come with its own task.
- `rm_viewfactor_parallel_cylinders_unequal_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_parallel_rectangles_i64`: the forms of this language come with its own task.
- `rm_viewfactor_parallel_rectangles_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_parallel_strips_i64`: the forms of this language come with its own task.
- `rm_viewfactor_parallel_strips_offset_i64`: the forms of this language come with its own task.
- `rm_viewfactor_parallel_strips_offset_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_parallel_strips_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_perpendicular_rectangles_i64`: the forms of this language come with its own task.
- `rm_viewfactor_perpendicular_rectangles_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_plane_to_tube_row_i64`: the forms of this language come with its own task.
- `rm_viewfactor_plane_to_tube_row_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_polygon_view_factor`: it takes two vertex lists of any length and a work buffer; this package does not offer it.
- `rm_viewfactor_polygon_view_factor_f32`: it takes two vertex lists of any length and a work buffer; this package does not offer it.
- `rm_viewfactor_reciprocity_i64`: the forms of this language come with its own task.
- `rm_viewfactor_reciprocity_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_reradiating_exchange_i64`: the forms of this language come with its own task.
- `rm_viewfactor_reradiating_exchange_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_shielded_plates_exchange_i64`: the forms of this language come with its own task.
- `rm_viewfactor_shielded_plates_exchange_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_sphere_to_coaxial_annulus_i64`: the forms of this language come with its own task.
- `rm_viewfactor_sphere_to_coaxial_annulus_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_sphere_to_coaxial_disk_i64`: the forms of this language come with its own task.
- `rm_viewfactor_sphere_to_coaxial_disk_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_sphere_to_parallel_rectangle_offset_i64`: the forms of this language come with its own task.
- `rm_viewfactor_sphere_to_parallel_rectangle_offset_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_sphere_to_rectangle_corner_i64`: the forms of this language come with its own task.
- `rm_viewfactor_sphere_to_rectangle_corner_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_strip_to_cylinder_i64`: the forms of this language come with its own task.
- `rm_viewfactor_strip_to_cylinder_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_strips_common_edge_i64`: the forms of this language come with its own task.
- `rm_viewfactor_strips_common_edge_ratio`: the forms of this language come with its own task.
- `rm_viewfactor_two_surface_exchange_i64`: the forms of this language come with its own task.
- `rm_viewfactor_two_surface_exchange_ratio`: the forms of this language come with its own task.

### Each function

### version

**In plain words:** Gives the version text of the C library.

**Inputs:** none.  
**Result:** The version text.  
**It fails when:** it does not fail.

### cylinderEndToEnd

**In plain words:** How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two coaxial disks of the same radius.

### cylinderEndToSide

**In plain words:** How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the summation rule: what does not reach the other end reaches the side.

### cylinderSideToEnd

**In plain words:** How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses reciprocity with the area of the side and the area of the end.

### cylinderSideToSelf

**In plain words:** How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the summation rule: the side sees itself and the two ends.

### coaxialDisks

**In plain words:** How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target.

**Inputs:** `r1` (length, one unit for all lengths): Radius of the first disk. Finite and greater than 0. `r2` (length, one unit for all lengths): Radius of the second disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance between the two disks. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two coaxial disks.

### diskToCoaxialAnnulus

**In plain words:** How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle.

**Inputs:** `r1` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `r_inner` (length, same unit): Inner radius of the ring. Finite and at least 0. `r_outer` (length, one unit for all lengths): Outer radius of the ring. Finite, greater than 0 and greater than `r_inner`. `h` (length, one unit for all lengths): Distance between the disk and the ring. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.  
**Method:** It takes the view factor of the disk to a disk of the outer radius and removes the part for a disk of the inner radius.

### parallelRectangles

**In plain words:** How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other.

**Inputs:** `a` (length, one unit for all lengths): First side of both rectangles. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of both rectangles. Finite and greater than 0. `c` (length, one unit for all lengths): Distance between the two rectangles. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for equal, directly opposed rectangles, written so that it stays accurate for small and large rectangles.

### parallelRectanglesOffset

**In plain words:** How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles.

**Inputs:** `r1` (`Rect`, lengths in one unit): First rectangle, given by the corners `x0`, `x1`, `y0`, `y1`. All four are finite, with `x0 < x1` and `y0 < y1`. `r2` (`Rect`): Second rectangle, with the same rules as `r1`. It lies in a plane parallel to the first. `z` (length, one unit for all lengths): Distance between the two planes. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.  
**Method:** It adds and subtracts the closed form for corner pieces of the two rectangles.

### perpendicularRectangles

**In plain words:** How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box.

**Inputs:** `w` (length, one unit for all lengths): Width of the first rectangle, across the shared edge. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the second rectangle, away from the shared edge. Finite and greater than 0. `l` (length, one unit for all lengths): Length of the shared edge. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two rectangles with a common edge at a right angle.

### sphereToCoaxialDisk

**In plain words:** How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target.

**Inputs:** `r` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the centre of the sphere to the plane of the disk. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for a sphere and a coaxial disk.

### sphereToRectangleCorner

**In plain words:** How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre.

**Inputs:** `a` (length, one unit for all lengths): First side of the rectangle. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of the rectangle. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the centre of the sphere to the plane of the rectangle. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form with an arc tangent for a sphere and a rectangle.

### concentricSpheres

**In plain words:** How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell.

**Inputs:** `r_inner` (length, one unit for all lengths): Radius of the inner sphere. Finite and greater than 0. `r_outer` (length, one unit for all lengths): Radius of the outer sphere. Finite, greater than 0 and greater than `r_inner`.  
**Result:** The view factor: a number from 0 to 1 with no unit. It is the share of the outer sphere that the inner sphere takes.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.  
**Method:** It is the ratio of the two areas: the square of the inner radius over the square of the outer radius.

### crossedStrings

**In plain words:** How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides.

**Inputs:** `crossed` (length, one unit for all lengths): Sum of the lengths of the two crossed strings. Finite and greater than 0. `uncrossed` (length, one unit for all lengths): Sum of the lengths of the two uncrossed strings. Finite and greater than 0. `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is not a finite number greater than 0. `ViewFactorError` of kind `.noValue` when the result is outside the range 0 to 1 (the lengths do not fit one real shape), or is not finite.  
**Method:** It uses the crossed-strings rule of Hottel: crossed minus uncrossed, divided by two times the width.

### parallelStrips

**In plain words:** How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width.

**Inputs:** `w` (length, one unit for all lengths): Width of both strips. Finite and greater than 0. `h` (length, one unit for all lengths): Distance between the strips. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two equal, directly opposed strips.

### stripsCommonEdge

**In plain words:** How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof.

**Inputs:** `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0. `w2` (length, one unit for all lengths): Width of the second strip. Finite and greater than 0. `angle` (radian): Angle between the two strips. Finite, greater than 0 and less than pi.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two strips with a common edge.

### parallelStripsOffset

**In plain words:** How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips.

**Inputs:** `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0. `w2` (length, one unit for all lengths): Width of the second strip. Finite and greater than 0. `s` (length, same unit as the other lengths): Sideways shift of the start of the second strip; it can be negative. Finite number, any sign. `h` (length, one unit for all lengths): Distance between the strips. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the crossed-strings rule on the four distances between the strip ends.

### parallelCylinders

**In plain words:** How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side.

**Inputs:** `r` (length, one unit for all lengths): Radius of both cylinders. Finite and greater than 0. `d` (length, one unit for all lengths): Distance between the two axes. Finite and at least `2 r` (the pipes may touch, but not overlap).  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for two equal cylinders.

### concentricCylinders

**In plain words:** How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe.

**Inputs:** `r_inner` (length, one unit for all lengths): Radius of the inner cylinder. Finite and greater than 0. `r_outer` (length, one unit for all lengths): Radius of the outer cylinder. Finite, greater than 0 and greater than `r_inner`.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.  
**Method:** It is the ratio of the two radii.

### planeToTubeRow

**In plain words:** How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger.

**Inputs:** `d` (length, one unit for all lengths): Outer diameter of one tube. Finite and greater than 0. `s` (length, one unit for all lengths): Distance between the centres of two next tubes (the pitch). Finite and at least `d`.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for one pitch of a tube row.

### stripToCylinder

**In plain words:** How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees.

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `b1` (length, same unit as the other lengths): Start of the strip, measured on the plane from the foot of the pipe axis. Finite number, any sign. `b2` (length, same unit as the other lengths): End of the strip. Finite and greater than `b1`. `c` (length, one unit for all lengths): Distance from the pipe axis to the plane. Finite and greater than `r`.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the difference of two arc tangents, divided by the width of the strip.

### elementToParallelRectangle

**In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall.

**Inputs:** `a` (length, one unit for all lengths): First side of the rectangle. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of the rectangle. Finite and greater than 0. `c` (length, one unit for all lengths): Distance from the patch to the plane of the rectangle. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form for a small element and a parallel rectangle.

### elementToPerpendicularRectangle

**In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall.

**Inputs:** `a` (length, one unit for all lengths): Length of the rectangle side that lies in the plane of the patch. Finite and greater than 0. `b` (length, one unit for all lengths): Height of the rectangle, away from the plane of the patch. Finite and greater than 0. `c` (length, one unit for all lengths): Distance from the patch to the plane of the rectangle. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses a closed form with two positive terms, so it stays accurate for a low rectangle.

### elementToCoaxialDisk

**In plain words:** How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window.

**Inputs:** `r` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the patch to the disk. Finite and greater than 0.  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form: the square of the ratio r over h, divided by one plus that square.

### elementToSphere

**In plain words:** How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank.

**Inputs:** `r` (length, one unit for all lengths): Radius of the sphere. Finite and greater than 0. `d` (length, one unit for all lengths): Distance from the patch to the centre of the sphere. Finite and greater than `r` (the patch is outside the ball).  
**Result:** The view factor: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.  
**Method:** It uses the closed form: the square of the ratio r over d.

### reciprocity

**In plain words:** You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas.

**Inputs:** `f12` (no unit): View factor from surface 1 to surface 2. Finite number from 0 to 1. `a1` (area, any unit; same unit as `a2`): Area of surface 1. Finite and greater than 0. `a2` (area): Area of surface 2. Finite and greater than 0.  
**Result:** The view factor from surface 2 to surface 1: a number from 0 to 1 with no unit.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside the range above. `ViewFactorError` of kind `.noValue` when the result is greater than 1, because the three inputs do not fit one real shape.  
**Method:** It uses reciprocity: F21 equals F12 times A1 over A2.

### summationRemainder

**In plain words:** You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left.

**Inputs:** `known` (list of numbers, no unit): View factors from one surface to the other surfaces, one for each surface that you know. Each is finite and from 0 to 1. The list can be empty.  
**Result:** The view factor that is left: one minus the sum of the list, as a number from 0 to 1. A sum that is above 1 only by rounding gives 0.  
**It fails when:** `ViewFactorError` of kind `.invalidInput` when a value in the list is outside 0 to 1. `ViewFactorError` of kind `.noValue` when the sum is clearly greater than 1.  
**Method:** It uses the summation rule: all view factors from one surface in a closed space add up to 1.

### annulusToCoaxialAnnulus

**In plain words:** View factor between coaxial parallel annuli, using disk superposition and reciprocity.

**Inputs:** `r1_inner`: the value of r1_inner, see the page of the library `r1_outer`: the value of r1_outer, see the page of the library `r2_inner`: the value of r2_inner, see the page of the library `r2_outer`: the value of r2_outer, see the page of the library `h`: the value of h, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

### annulusToCoaxialDisk

**In plain words:** View factor from a coaxial parallel annulus to a disk.

**Inputs:** `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `r2`: the value of r2, see the page of the library `h`: the value of h, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

### coaxialCylindersInnerToOuter

**In plain words:** The view factor from the convex inner side to the concave outer side of equal-length coaxial cylinders.

**Inputs:** `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `l`: the value of l, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

### coaxialCylindersOuterToEnd

**In plain words:** The view factor from the concave outer side to one end annulus of equal-length coaxial cylinders.

**Inputs:** `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `l`: the value of l, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

### coaxialCylindersOuterToInner

**In plain words:** The view factor from the concave outer side to the convex inner side of equal-length coaxial cylinders.

**Inputs:** `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `l`: the value of l, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

### coaxialCylindersOuterToSelf

**In plain words:** The view factor from the concave outer side to itself of equal-length coaxial cylinders.

**Inputs:** `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `l`: the value of l, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

### coneLateralToBase

**In plain words:** View factor from the lateral surface of a closed right circular cone to its base disk.

**Inputs:** `half_angle`: the value of half_angle, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

### coneLateralToLateral

**In plain words:** View factor from the lateral surface of a closed right circular cone to itself.

**Inputs:** `half_angle`: the value of half_angle, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

### elementToParallelAnnulusOffset

**In plain words:** View factor to a parallel annulus with radii <code>r_inner &lt; r_outer</code> and offset <code>e</code>.

**Inputs:** `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `h`: the value of h, see the page of the library `e`: the value of e, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

### elementToParallelDiskOffset

**In plain words:** View factor to a parallel disk of radius <code>r</code>, height <code>h</code>, and axis offset <code>e</code>.

**Inputs:** `r`: the value of r, see the page of the library `h`: the value of h, see the page of the library `e`: the value of e, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

### elementToParallelRectangleOffset

**In plain words:** View factor from the origin, normal +z, to a rectangle in the plane <code>z = c</code>.

**Inputs:** `x0`: the value of x0, see the page of the library `x1`: the value of x1, see the page of the library `y0`: the value of y0, see the page of the library `y1`: the value of y1, see the page of the library `c`: the value of c, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

### elementToPerpendicularRectangleOffset

**In plain words:** View factor from the origin, normal +z, to a rectangle facing it in <code>x = d &gt; 0</code>.

**Inputs:** `d`: the value of d, see the page of the library `y0`: the value of y0, see the page of the library `y1`: the value of y1, see the page of the library `z0`: the value of z0, see the page of the library `z1`: the value of z1, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

### frustumEndToLateral

**In plain words:** View factor from an end disk of a conical frustum to its lateral surface.

**Inputs:** `r_end`: the value of r_end, see the page of the library `r_other`: the value of r_other, see the page of the library `h`: the value of h, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

### frustumLateralToEnd

**In plain words:** View factor from the lateral surface of a conical frustum to one of its end disks.

**Inputs:** `r_end`: the value of r_end, see the page of the library `r_other`: the value of r_other, see the page of the library `h`: the value of h, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

### frustumLateralToLateral

**In plain words:** View factor from the lateral surface of a conical frustum to itself.

**Inputs:** `r1`: the value of r1, see the page of the library `r2`: the value of r2, see the page of the library `h`: the value of h, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

### grayEnclosureHeatFlows

**In plain words:** Net outward heat flows of an n-surface gray diffuse enclosure.

**Inputs:** `n`: Number of surfaces, at least 1. `f`: View factors, row by row, n by n. `area`: Surface areas, one per surface. `emissivity`: Emissivities, one per surface. `eb`: Black-body emissive powers, one per surface.  
**Result:** The heat flows, one per surface.
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

### parallelCylindersUnequal

**In plain words:** The view factor from cylinder 1 (radius <code>r1</code>) to cylinder 2 (radius <code>r2</code>), two

**Inputs:** `r1`: the value of r1, see the page of the library `r2`: the value of r2, see the page of the library `d`: the value of d, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

### perpendicularRectanglesOffset

**In plain words:** View factor between perpendicular rectangles with parallel edges.

**Inputs:** `r1`: A rectangle with the sides x0, x1, y0 and y1. `r2`: A rectangle with the sides x0, x1, y0 and y1.  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

### reradiatingExchange

**In plain words:** Exchange between two gray diffuse surfaces with a third, adiabatic surface.

**Inputs:** `e1`: the value of e1, see the page of the library `e2`: the value of e2, see the page of the library `a1`: the value of a1, see the page of the library `a2`: the value of a2, see the page of the library `f12`: the value of f12, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

### shieldedPlatesExchange

**In plain words:** Exchange factor for infinite parallel gray plates with <code>shields</code> identical shields.

**Inputs:** `e1`: the value of e1, see the page of the library `e2`: the value of e2, see the page of the library `e_shield`: the value of e_shield, see the page of the library `shields`: Number of shields, from 0.  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

### sphereToCoaxialAnnulus

**In plain words:** Sphere to a coaxial annulus, without subtracting nearly equal disk factors.

**Inputs:** `r_inner`: the value of r_inner, see the page of the library `r_outer`: the value of r_outer, see the page of the library `h`: the value of h, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

### sphereToParallelRectangleOffset

**In plain words:** Sphere at the origin to a rectangle in the plane <code>z = h</code>.

**Inputs:** `x0`: the value of x0, see the page of the library `x1`: the value of x1, see the page of the library `y0`: the value of y0, see the page of the library `y1`: the value of y1, see the page of the library `h`: the value of h, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

### sphereToTriangle

**In plain words:** Sphere at the origin to a triangle, using its unsigned solid angle and nested hypot norms.

**Inputs:** `p0`: A corner of the triangle as three coordinates x, y, z. `p1`: A corner of the triangle as three coordinates x, y, z. `p2`: A corner of the triangle as three coordinates x, y, z.  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

### twoSurfaceExchange

**In plain words:** Gray diffuse two-surface enclosure exchange factor, normalized to area <code>a1</code>.

**Inputs:** `e1`: the value of e1, see the page of the library `e2`: the value of e2, see the page of the library `a1`: the value of a1, see the page of the library `a2`: the value of a2, see the page of the library `f12`: the value of f12, see the page of the library  
**Result:** The result of the function (no unit for a view factor).
**It fails when:** `ViewFactorError` of kind `.invalidInput` when an input is outside its range. `ViewFactorError` of kind `.noValue` when the numbers are valid but the result is not a finite number.

<!-- swift-functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
