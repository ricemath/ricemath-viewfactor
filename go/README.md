# viewfactor, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-viewfactor/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-viewfactor/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-viewfactor/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-viewfactor/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#vb)

When two surfaces are at different temperatures, heat travels between them as radiation. A view factor tells you how much of the radiation that leaves one surface lands on the other. It is a number from 0 (the surfaces cannot see each other) to 1 (the first surface sees only the second one). This library gives that number for many common shapes, such as plates, pipes, balls and boxes. Engineers use it to design ovens, furnaces, boilers, heaters, lamps and spacecraft. Scientists and students use it to check their own work. For example, you have two square walls, each 1 metre by 1 metre, that face each other 1 metre apart. You call `parallel_rectangles` with 1, 1 and 1. The answer is about 0.2. This means that one fifth of the radiation that leaves one wall lands on the other wall. You can use any length unit, but you must use the same unit for all lengths in one call.

The Go package is named `viewfactor`. It has 45 functions, uses only the Go standard library and gives results for `float64` and `float32`.

## Install

Install the package with `go get`. It needs no `replace` line:

```sh
go get ricemath.com/viewfactor@latest
```

Use Go 1.24 or newer. The package works on each platform that Go supports, because it needs no C compiler and no other module. The tag of each release has the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version 0 makes no promise of a stable API. The page on [pkg.go.dev](https://pkg.go.dev/ricemath.com/viewfactor) shows the package comment and this page. See [INSTALL.md](INSTALL.md) for a fixed version, a build without network and a build from a copy of the repository.

Import line:

```go
import viewfactor "ricemath.com/viewfactor"
```

## Quick start

This program gets a result. Two squares of 1 metre by 1 metre face each other, 1 metre apart.

```go
f, err := viewfactor.ParallelRectangles(1.0, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("parallel rectangles: %.6f\n", f)
```

```text
parallel rectangles: 0.199825
```

This program shows an error. The three numbers do not fit one real shape, so the function gives a `NoValue` error:

```go
_, err := viewfactor.Reciprocity(0.1, 1.0, 1e-6)
fmt.Printf("is no value: %t\n", errors.Is(err, viewfactor.ErrNoValue))
var detail *viewfactor.NoValueError
if errors.As(err, &detail) {
	fmt.Printf("reason: %s\n", detail.Reason)
}
```

```text
is no value: true
reason: the reciprocity result is greater than 1
```

This is a complete program. It uses a very thin can. The result is a very small number:

```go
package main

import (
	"fmt"

	viewfactor "ricemath.com/viewfactor"
)

func main() {
	// Radius and height use the same length unit.
	f, err := viewfactor.CylinderEndToEnd(1e-8, 1.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("cylinder end to end: %.10g\n", f)
}
```

```text
cylinder end to end: 1e-16
```

Each program body goes in a `main` function. Import `fmt` and `viewfactor` as shown above. The error program also imports `errors`.

## Functions

Each name in the table links to its section. Rust names in snake_case become PascalCase names in Go. Every function takes `float64` or `float32` numbers. Write the type in square brackets when Go cannot infer it, for example `viewfactor.CoaxialDisks[float32](1, 1, 1)`.

| Function | Question that it answers |
|---|---|
| [`CylinderEndToEnd`](#cylinderendtoend) | How much of the radiation that leaves one flat end of a can lands on the other flat end? |
| [`CylinderEndToSide`](#cylinderendtoside) | How much of the radiation that leaves one flat end of a can lands on the curved side wall? |
| [`CylinderSideToEnd`](#cylindersidetoend) | How much of the radiation that leaves the curved side wall lands on one flat end? |
| [`CylinderSideToSelf`](#cylindersidetoself) | How much of the radiation that leaves the curved side wall lands on the side wall itself? |
| [`CoaxialCylindersOuterToInner`](#coaxialcylindersoutertoinner) | Two round tubes of the same length share one centre line, one inside the other. How much of the radiation that leaves the inner face of the outer tube lands on the outer face of the inner tube? |
| [`CoaxialCylindersInnerToOuter`](#coaxialcylindersinnertoouter) | Two round tubes of the same length share one centre line, one inside the other. How much of the radiation that leaves the outer face of the inner tube lands on the inner face of the outer tube? |
| [`CoaxialCylindersOuterToSelf`](#coaxialcylindersoutertoself) | Two round tubes of the same length share one centre line, one inside the other. How much of the radiation that leaves the inner face of the outer tube lands on another part of the same face? |
| [`CoaxialCylindersOuterToEnd`](#coaxialcylindersoutertoend) | Two round tubes of the same length share one centre line, one inside the other. How much of the radiation that leaves the inner face of the outer tube lands on one ring-shaped end between the tubes? |
| [`CoaxialDisks`](#coaxialdisks) | How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? |
| [`DiskToCoaxialAnnulus`](#disktocoaxialannulus) | How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? |
| [`AnnulusToCoaxialDisk`](#annulustocoaxialdisk) | How much of the radiation that leaves a flat ring lands on a round plate that faces it on the same centre line? |
| [`AnnulusToCoaxialAnnulus`](#annulustocoaxialannulus) | How much of the radiation that leaves one flat ring lands on a second flat ring that faces it on the same centre line? |
| [`ElementToParallelRectangle`](#elementtoparallelrectangle) | How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? |
| [`ElementToPerpendicularRectangle`](#elementtoperpendicularrectangle) | How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? |
| [`ElementToCoaxialDisk`](#elementtocoaxialdisk) | How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? |
| [`ElementToSphere`](#elementtosphere) | How much of the radiation that leaves a small patch lands on a ball in front of it? |
| [`ElementToParallelRectangleOffset`](#elementtoparallelrectangleoffset) | A very small patch faces a rectangle on a parallel plane, and the rectangle is not straight above the patch. How much of the radiation that leaves the patch lands on the rectangle? |
| [`ElementToPerpendicularRectangleOffset`](#elementtoperpendicularrectangleoffset) | A very small patch faces a rectangle on a plane at a right angle to the patch, and the rectangle can be shifted. How much of the radiation that leaves the patch lands on the rectangle? |
| [`ElementToParallelDiskOffset`](#elementtoparalleldiskoffset) | A very small patch faces a round plate on a parallel plane, and the centre of the plate is not straight above the patch. How much of the radiation that leaves the patch lands on the plate? |
| [`ElementToParallelAnnulusOffset`](#elementtoparallelannulusoffset) | A very small patch faces a flat ring on a parallel plane, and the centre of the ring is not straight above the patch. How much of the radiation that leaves the patch lands on the ring? |
| [`ParallelRectanglesOffset`](#parallelrectanglesoffset) | How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? |
| [`PerpendicularRectanglesOffset`](#perpendicularrectanglesoffset) | How much of the radiation that leaves one rectangle lands on a second rectangle that is at a right angle to it and can be shifted or have another size? |
| [`ParallelRectangles`](#parallelrectangles) | How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? |
| [`PerpendicularRectangles`](#perpendicularrectangles) | How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? |
| [`Reciprocity`](#reciprocity) | You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas. |
| [`SummationRemainder`](#summationremainder) | You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left. |
| [`TwoSurfaceExchange`](#twosurfaceexchange) | Two grey surfaces exchange heat by radiation and see only each other. This function gives one number that links their temperatures to the heat flow, with the emissivity of both surfaces taken into account. |
| [`ReradiatingExchange`](#reradiatingexchange) | Two grey surfaces exchange heat by radiation, and a third surface in the same space gives back all it receives (it neither gains nor loses heat). This function gives the exchange factor of the pair. |
| [`ShieldedPlatesExchange`](#shieldedplatesexchange) | Two very large parallel grey plates exchange heat, and thin shields stand between them. This function gives the exchange factor with the shields. |
| [`GrayEnclosureHeatFlows`](#grayenclosureheatflows) | A closed space has n grey walls. You know the view factors, areas, emissivities and the emissive power of each wall. This function gives the heat flow that leaves each wall. |
| [`SphereToCoaxialDisk`](#spheretocoaxialdisk) | How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? |
| [`SphereToRectangleCorner`](#spheretorectanglecorner) | How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? |
| [`ConcentricSpheres`](#concentricspheres) | How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? |
| [`SphereToParallelRectangleOffset`](#spheretoparallelrectangleoffset) | How much of the radiation that leaves a small ball lands on a rectangle in a plane at some distance from the ball, where the rectangle can be shifted sideways? |
| [`SphereToCoaxialAnnulus`](#spheretocoaxialannulus) | How much of the radiation that leaves a ball lands on a flat ring whose centre line goes through the centre of the ball? |
| [`SphereToTriangle`](#spheretotriangle) | How much of the radiation that leaves a ball lands on a flat triangle? |
| [`CrossedStrings`](#crossedstrings) | How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? |
| [`ParallelStrips`](#parallelstrips) | How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? |
| [`StripsCommonEdge`](#stripscommonedge) | How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? |
| [`ParallelStripsOffset`](#parallelstripsoffset) | How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? |
| [`ParallelCylinders`](#parallelcylinders) | How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? |
| [`ConcentricCylinders`](#concentriccylinders) | How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? |
| [`PlaneToTubeRow`](#planetotuberow) | How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? |
| [`StripToCylinder`](#striptocylinder) | How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? |
| [`ParallelCylindersUnequal`](#parallelcylindersunequal) | Two long parallel round rods have different radii. How much of the radiation that leaves the first rod lands on the second rod? |

### `CylinderEndToEnd`

- **In plain words:** How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity.
- **Call:** `viewfactor.CylinderEndToEnd(r, h)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func CylinderEndToEnd[T Float](r, h T) (T, error)`. For single precision, write `viewfactor.CylinderEndToEnd[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `float64` | length, one unit for all lengths | Radius of the cylinder. | Finite and greater than 0. |
| `h` | `float64` | length, one unit for all lengths | Height of the cylinder (distance between the two end disks). | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` (its `Name` field gives the first bad input) when an input is not a finite number or is outside the range above. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.CylinderEndToEnd(1.0, 2.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.CylinderEndToEnd[float32](1.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.171573
float32: 0.171573
```

- **Method:** It uses the closed form for two coaxial disks of the same radius.

### `CylinderEndToSide`

- **In plain words:** How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall.
- **Call:** `viewfactor.CylinderEndToSide(r, h)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func CylinderEndToSide[T Float](r, h T) (T, error)`. For single precision, write `viewfactor.CylinderEndToSide[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `float64` | length, one unit for all lengths | Radius of the cylinder. | Finite and greater than 0. |
| `h` | `float64` | length, one unit for all lengths | Height of the cylinder (distance between the two end disks). | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` (its `Name` field gives the first bad input) when an input is not a finite number or is outside the range above. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.CylinderEndToSide(1.0, 2.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.CylinderEndToSide[float32](1.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.828427
float32: 0.828427
```

- **Method:** It uses the summation rule: what does not reach the other end reaches the side.

### `CylinderSideToEnd`

- **In plain words:** How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction.
- **Call:** `viewfactor.CylinderSideToEnd(r, h)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func CylinderSideToEnd[T Float](r, h T) (T, error)`. For single precision, write `viewfactor.CylinderSideToEnd[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `float64` | length, one unit for all lengths | Radius of the cylinder. | Finite and greater than 0. |
| `h` | `float64` | length, one unit for all lengths | Height of the cylinder (distance between the two end disks). | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` (its `Name` field gives the first bad input) when an input is not a finite number or is outside the range above. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.CylinderSideToEnd(1.0, 2.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.CylinderSideToEnd[float32](1.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.207107
float32: 0.207107
```

- **Method:** It uses reciprocity with the area of the side and the area of the end.

### `CylinderSideToSelf`

- **In plain words:** How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can.
- **Call:** `viewfactor.CylinderSideToSelf(r, h)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func CylinderSideToSelf[T Float](r, h T) (T, error)`. For single precision, write `viewfactor.CylinderSideToSelf[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `float64` | length, one unit for all lengths | Radius of the cylinder. | Finite and greater than 0. |
| `h` | `float64` | length, one unit for all lengths | Height of the cylinder (distance between the two end disks). | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` (its `Name` field gives the first bad input) when an input is not a finite number or is outside the range above. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.CylinderSideToSelf(1.0, 2.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.CylinderSideToSelf[float32](1.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.585786
float32: 0.585786
```

- **Method:** It uses the summation rule: the side sees itself and the two ends.

### `CoaxialCylindersOuterToInner`

- **In plain words:** Two round tubes of the same length share one centre line, one inside the other. How much of the radiation that leaves the inner face of the outer tube lands on the outer face of the inner tube?
- **Call:** `viewfactor.CoaxialCylindersOuterToInner(ri, ro, l)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func CoaxialCylindersOuterToInner[T Float](ri, ro, l T) (T, error)`. For single precision, write `viewfactor.CoaxialCylindersOuterToInner[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ri` | `float64` | length | Radius of the inner tube. | Finite, greater than 0, and less than `r_outer`. |
| `ro` | `float64` | length | Radius of the outer tube. | Finite and greater than `r_inner`. |
| `l` | `float64` | length | Length of both tubes. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` when an input is not a finite number or is outside its range. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.CoaxialCylindersOuterToInner(1.0, 2.0, 3.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.CoaxialCylindersOuterToInner[float32](1.0, 2.0, 3.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.385759
float32: 0.385760
```

- **Method:** It uses a closed form with arctangent terms for coaxial cylinders of equal length.

### `CoaxialCylindersInnerToOuter`

- **In plain words:** Two round tubes of the same length share one centre line, one inside the other. How much of the radiation that leaves the outer face of the inner tube lands on the inner face of the outer tube?
- **Call:** `viewfactor.CoaxialCylindersInnerToOuter(ri, ro, l)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func CoaxialCylindersInnerToOuter[T Float](ri, ro, l T) (T, error)`. For single precision, write `viewfactor.CoaxialCylindersInnerToOuter[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ri` | `float64` | length | Radius of the inner tube. | Finite, greater than 0, and less than `r_outer`. |
| `ro` | `float64` | length | Radius of the outer tube. | Finite and greater than `r_inner`. |
| `l` | `float64` | length | Length of both tubes. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` when an input is not a finite number or is outside its range. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.CoaxialCylindersInnerToOuter(1.0, 2.0, 3.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.CoaxialCylindersInnerToOuter[float32](1.0, 2.0, 3.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.771519
float32: 0.771519
```

- **Method:** It multiplies the outer-to-inner value by the ratio of the radii (reciprocity).

### `CoaxialCylindersOuterToSelf`

- **In plain words:** Two round tubes of the same length share one centre line, one inside the other. How much of the radiation that leaves the inner face of the outer tube lands on another part of the same face?
- **Call:** `viewfactor.CoaxialCylindersOuterToSelf(ri, ro, l)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func CoaxialCylindersOuterToSelf[T Float](ri, ro, l T) (T, error)`. For single precision, write `viewfactor.CoaxialCylindersOuterToSelf[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ri` | `float64` | length | Radius of the inner tube. | Finite, greater than 0, and less than `r_outer`. |
| `ro` | `float64` | length | Radius of the outer tube. | Finite and greater than `r_inner`. |
| `l` | `float64` | length | Length of both tubes. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` when an input is not a finite number or is outside its range. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.CoaxialCylindersOuterToSelf(1.0, 2.0, 3.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.CoaxialCylindersOuterToSelf[float32](1.0, 2.0, 3.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.288184
float32: 0.288184
```

- **Method:** It uses a closed form with arctangent terms for a tube face that sees itself.

### `CoaxialCylindersOuterToEnd`

- **In plain words:** Two round tubes of the same length share one centre line, one inside the other. How much of the radiation that leaves the inner face of the outer tube lands on one ring-shaped end between the tubes?
- **Call:** `viewfactor.CoaxialCylindersOuterToEnd(ri, ro, l)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func CoaxialCylindersOuterToEnd[T Float](ri, ro, l T) (T, error)`. For single precision, write `viewfactor.CoaxialCylindersOuterToEnd[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ri` | `float64` | length | Radius of the inner tube. | Finite, greater than 0, and less than `r_outer`. |
| `ro` | `float64` | length | Radius of the outer tube. | Finite and greater than `r_inner`. |
| `l` | `float64` | length | Length of both tubes. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` when an input is not a finite number or is outside its range. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.CoaxialCylindersOuterToEnd(1.0, 2.0, 3.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.CoaxialCylindersOuterToEnd[float32](1.0, 2.0, 3.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.163028
float32: 0.163028
```

- **Method:** It uses the summation rule: what does not reach the inner tube or the same face is shared by the two ends.

### `CoaxialDisks`

- **In plain words:** How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target.
- **Call:** `viewfactor.CoaxialDisks(r1, r2, h)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func CoaxialDisks[T Float](r1, r2, h T) (T, error)`. For single precision, write `viewfactor.CoaxialDisks[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `float64` | length, one unit for all lengths | Radius of the first disk. | Finite and greater than 0. |
| `r2` | `float64` | length, one unit for all lengths | Radius of the second disk. | Finite and greater than 0. |
| `h` | `float64` | length, one unit for all lengths | Distance between the two disks. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` (its `Name` field gives the first bad input) when an input is not a finite number or is outside the range above. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.CoaxialDisks(1.0, 1.0, 1.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.CoaxialDisks[float32](1.0, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.381966
float32: 0.381966
```

- **Method:** It uses the closed form for two coaxial disks.

### `DiskToCoaxialAnnulus`

- **In plain words:** How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle.
- **Call:** `viewfactor.DiskToCoaxialAnnulus(r1, rInner, rOuter, h)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func DiskToCoaxialAnnulus[T Float](r1, rInner, rOuter, h T) (T, error)`. For single precision, write `viewfactor.DiskToCoaxialAnnulus[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `float64` | length, one unit for all lengths | Radius of the disk. | Finite and greater than 0. |
| `rInner` | `float64` | length, same unit | Inner radius of the ring. | Finite and at least 0. |
| `rOuter` | `float64` | length, one unit for all lengths | Outer radius of the ring. | Finite, greater than 0 and greater than `r_inner`. |
| `h` | `float64` | length, one unit for all lengths | Distance between the disk and the ring. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` (its `Name` field gives the first bad input) when an input is not a finite number or is outside the range above. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.DiskToCoaxialAnnulus(1.0, 0.5, 1.0, 2.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.DiskToCoaxialAnnulus[float32](1.0, 0.5, 1.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.123514
float32: 0.123514
```

- **Method:** It takes the view factor of the disk to a disk of the outer radius and removes the part for a disk of the inner radius.

### `AnnulusToCoaxialDisk`

- **In plain words:** How much of the radiation that leaves a flat ring lands on a round plate that faces it on the same centre line?
- **Call:** `viewfactor.AnnulusToCoaxialDisk(rInner, rOuter, r2, h)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func AnnulusToCoaxialDisk[T Float](rInner, rOuter, r2, h T) (T, error)`. For single precision, write `viewfactor.AnnulusToCoaxialDisk[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rInner` | `float64` | length | Radius of the hole of the ring. | Finite, 0 or more, and less than `r_outer`. |
| `rOuter` | `float64` | length | Radius of the outside of the ring. | Finite and greater than `r_inner`. |
| `r2` | `float64` | length | Radius of the round plate. | Finite and greater than 0. |
| `h` | `float64` | length | Distance between the two planes. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` when an input is not a finite number or is outside its range. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.AnnulusToCoaxialDisk(0.5, 1.0, 1.0, 2.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.AnnulusToCoaxialDisk[float32](0.5, 1.0, 1.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.164685
float32: 0.164685
```

- **Method:** It combines the closed forms for coaxial disks, weighted by area.

### `AnnulusToCoaxialAnnulus`

- **In plain words:** How much of the radiation that leaves one flat ring lands on a second flat ring that faces it on the same centre line?
- **Call:** `viewfactor.AnnulusToCoaxialAnnulus(r1Inner, r1Outer, r2Inner, r2Outer, h)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func AnnulusToCoaxialAnnulus[T Float](r1Inner, r1Outer, r2Inner, r2Outer, h T) (T, error)`. For single precision, write `viewfactor.AnnulusToCoaxialAnnulus[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1Inner` | `float64` | length | Radius of the hole of the first ring. | Finite, 0 or more, and less than `r1_outer`. |
| `r1Outer` | `float64` | length | Radius of the outside of the first ring. | Finite and greater than `r1_inner`. |
| `r2Inner` | `float64` | length | Radius of the hole of the second ring. | Finite, 0 or more, and less than `r2_outer`. |
| `r2Outer` | `float64` | length | Radius of the outside of the second ring. | Finite and greater than `r2_inner`. |
| `h` | `float64` | length | Distance between the two planes. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` when an input is not a finite number or is outside its range. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.AnnulusToCoaxialAnnulus(0.5, 1.0, 0.5, 1.0, 2.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.AnnulusToCoaxialAnnulus[float32](0.5, 1.0, 0.5, 1.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.119183
float32: 0.119183
```

- **Method:** It combines the closed forms for a disk and a coaxial ring, weighted by area.

### `ElementToParallelRectangle`

- **In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall.
- **Call:** `viewfactor.ElementToParallelRectangle(a, b, c)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func ElementToParallelRectangle[T Float](a, b, c T) (T, error)`. For single precision, write `viewfactor.ElementToParallelRectangle[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `float64` | length, one unit for all lengths | First side of the rectangle. | Finite and greater than 0. |
| `b` | `float64` | length, one unit for all lengths | Second side of the rectangle. | Finite and greater than 0. |
| `c` | `float64` | length, one unit for all lengths | Distance from the patch to the plane of the rectangle. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` (its `Name` field gives the first bad input) when an input is not a finite number or is outside the range above. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.ElementToParallelRectangle(1.0, 1.0, 1.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.ElementToParallelRectangle[float32](1.0, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.138532
float32: 0.138532
```

- **Method:** It uses the closed form for a small element and a parallel rectangle.

### `ElementToPerpendicularRectangle`

- **In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall.
- **Call:** `viewfactor.ElementToPerpendicularRectangle(a, b, c)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func ElementToPerpendicularRectangle[T Float](a, b, c T) (T, error)`. For single precision, write `viewfactor.ElementToPerpendicularRectangle[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `float64` | length, one unit for all lengths | Length of the rectangle side that lies in the plane of the patch. | Finite and greater than 0. |
| `b` | `float64` | length, one unit for all lengths | Height of the rectangle, away from the plane of the patch. | Finite and greater than 0. |
| `c` | `float64` | length, one unit for all lengths | Distance from the patch to the plane of the rectangle. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` (its `Name` field gives the first bad input) when an input is not a finite number or is outside the range above. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.ElementToPerpendicularRectangle(1.0, 1.0, 1.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.ElementToPerpendicularRectangle[float32](1.0, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.055734
float32: 0.055734
```

- **Method:** It uses a closed form with two positive terms, so it stays accurate for a low rectangle.

### `ElementToCoaxialDisk`

- **In plain words:** How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window.
- **Call:** `viewfactor.ElementToCoaxialDisk(r, h)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func ElementToCoaxialDisk[T Float](r, h T) (T, error)`. For single precision, write `viewfactor.ElementToCoaxialDisk[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `float64` | length, one unit for all lengths | Radius of the disk. | Finite and greater than 0. |
| `h` | `float64` | length, one unit for all lengths | Distance from the patch to the disk. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` (its `Name` field gives the first bad input) when an input is not a finite number or is outside the range above. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.ElementToCoaxialDisk(1.0, 1.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.ElementToCoaxialDisk[float32](1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.500000
float32: 0.500000
```

- **Method:** It uses the closed form: the square of the ratio r over h, divided by one plus that square.

### `ElementToSphere`

- **In plain words:** How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank.
- **Call:** `viewfactor.ElementToSphere(r, d)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func ElementToSphere[T Float](r, d T) (T, error)`. For single precision, write `viewfactor.ElementToSphere[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `float64` | length, one unit for all lengths | Radius of the sphere. | Finite and greater than 0. |
| `d` | `float64` | length, one unit for all lengths | Distance from the patch to the centre of the sphere. | Finite and greater than `r` (the patch is outside the ball). |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` (its `Name` field gives the first bad input) when an input is not a finite number or is outside the range above. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.ElementToSphere(1.0, 2.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.ElementToSphere[float32](1.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.250000
float32: 0.250000
```

- **Method:** It uses the closed form: the square of the ratio r over d.

### `ElementToParallelRectangleOffset`

- **In plain words:** A very small patch faces a rectangle on a parallel plane, and the rectangle is not straight above the patch. How much of the radiation that leaves the patch lands on the rectangle?
- **Call:** `viewfactor.ElementToParallelRectangleOffset(x0, x1, y0, y1, c)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func ElementToParallelRectangleOffset[T Float](x0, x1, y0, y1, c T) (T, error)`. For single precision, write `viewfactor.ElementToParallelRectangleOffset[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x0` | `float64` | length | Left edge of the rectangle, measured from the point above the patch. | Finite; signed. |
| `x1` | `float64` | length | Right edge of the rectangle. | Finite and greater than `x0`. |
| `y0` | `float64` | length | Near edge of the rectangle. | Finite; signed. |
| `y1` | `float64` | length | Far edge of the rectangle. | Finite and greater than `y0`. |
| `c` | `float64` | length | Distance between the patch and the plane of the rectangle. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` when an input is not a finite number or is outside its range. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.ElementToParallelRectangleOffset(0.0, 1.0, 0.0, 1.0, 1.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.ElementToParallelRectangleOffset[float32](0.0, 1.0, 0.0, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.138532
float32: 0.138532
```

- **Method:** It adds and subtracts four signed corner terms of the closed form.

### `ElementToPerpendicularRectangleOffset`

- **In plain words:** A very small patch faces a rectangle on a plane at a right angle to the patch, and the rectangle can be shifted. How much of the radiation that leaves the patch lands on the rectangle?
- **Call:** `viewfactor.ElementToPerpendicularRectangleOffset(d, y0, y1, z0, z1)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func ElementToPerpendicularRectangleOffset[T Float](d, y0, y1, z0, z1 T) (T, error)`. For single precision, write `viewfactor.ElementToPerpendicularRectangleOffset[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `float64` | length | Distance from the patch to the plane of the rectangle. | Finite and greater than 0. |
| `y0` | `float64` | length | Near edge of the rectangle along the first direction. | Finite; signed. |
| `y1` | `float64` | length | Far edge of the rectangle along the first direction. | Finite and greater than `y0`. |
| `z0` | `float64` | length | Near edge of the rectangle along the second direction. | Finite and 0 or more. |
| `z1` | `float64` | length | Far edge of the rectangle along the second direction. | Finite and greater than `z0`. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` when an input is not a finite number or is outside its range. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.ElementToPerpendicularRectangleOffset(1.0, 0.0, 1.0, 0.5, 1.5)
if err != nil {
	panic(err)
}
g, err := viewfactor.ElementToPerpendicularRectangleOffset[float32](1.0, 0.0, 1.0, 0.5, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.059168
float32: 0.059168
```

- **Method:** It adds and subtracts four signed corner terms of the closed form.

### `ElementToParallelDiskOffset`

- **In plain words:** A very small patch faces a round plate on a parallel plane, and the centre of the plate is not straight above the patch. How much of the radiation that leaves the patch lands on the plate?
- **Call:** `viewfactor.ElementToParallelDiskOffset(r, h, e)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func ElementToParallelDiskOffset[T Float](r, h, e T) (T, error)`. For single precision, write `viewfactor.ElementToParallelDiskOffset[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `float64` | length | Radius of the plate. | Finite and greater than 0. |
| `h` | `float64` | length | Distance between the patch and the plane of the plate. | Finite and greater than 0. |
| `e` | `float64` | length | Sideways distance from the point above the patch to the centre of the plate. | Finite and 0 or more. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` when an input is not a finite number or is outside its range. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.ElementToParallelDiskOffset(1.0, 1.0, 0.5)
if err != nil {
	panic(err)
}
g, err := viewfactor.ElementToParallelDiskOffset[float32](1.0, 1.0, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.437983
float32: 0.437983
```

- **Method:** It uses the closed form for a small element and an offset disk.

### `ElementToParallelAnnulusOffset`

- **In plain words:** A very small patch faces a flat ring on a parallel plane, and the centre of the ring is not straight above the patch. How much of the radiation that leaves the patch lands on the ring?
- **Call:** `viewfactor.ElementToParallelAnnulusOffset(rInner, rOuter, h, e)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func ElementToParallelAnnulusOffset[T Float](rInner, rOuter, h, e T) (T, error)`. For single precision, write `viewfactor.ElementToParallelAnnulusOffset[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rInner` | `float64` | length | Radius of the hole of the ring. | Finite, greater than 0, and less than `r_outer`. |
| `rOuter` | `float64` | length | Radius of the outside of the ring. | Finite and greater than `r_inner`. |
| `h` | `float64` | length | Distance between the patch and the plane of the ring. | Finite and greater than 0. |
| `e` | `float64` | length | Sideways distance from the point above the patch to the centre of the ring. | Finite and 0 or more. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` when an input is not a finite number or is outside its range. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.ElementToParallelAnnulusOffset(0.5, 1.0, 1.0, 0.5)
if err != nil {
	panic(err)
}
g, err := viewfactor.ElementToParallelAnnulusOffset[float32](0.5, 1.0, 1.0, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.291536
float32: 0.291536
```

- **Method:** It takes the offset-disk closed form for the outer edge and subtracts the one for the hole.

### `ParallelRectanglesOffset`

- **In plain words:** How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles.
- **Call:** `viewfactor.ParallelRectanglesOffset(r1, r2, z)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func ParallelRectanglesOffset[T Float](r1, r2 Rect[T], z T) (T, error)`. For single precision, write `viewfactor.ParallelRectanglesOffset[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `Rect[float64]` | `Rect`, lengths in one unit | First rectangle, given by the corners `x0`, `x1`, `y0`, `y1`. | All four are finite, with `x0 < x1` and `y0 < y1`. |
| `r2` | `Rect[float64]` | `Rect` | Second rectangle, with the same rules as `r1`. | It lies in a plane parallel to the first. |
| `z` | `float64` | length, one unit for all lengths | Distance between the two planes. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` (its `Name` field gives the first bad input) when an input is not a finite number or is outside the range above. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.ParallelRectanglesOffset(viewfactor.Rect[float64]{X0: 0, X1: 1, Y0: 0, Y1: 1}, viewfactor.Rect[float64]{X0: 1, X1: 2, Y0: 0, Y1: 1}, 1)
if err != nil {
	panic(err)
}
g, err := viewfactor.ParallelRectanglesOffset[float32](viewfactor.Rect[float32]{X0: 0, X1: 1, Y0: 0, Y1: 1}, viewfactor.Rect[float32]{X0: 1, X1: 2, Y0: 0, Y1: 1}, 1)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.086050
float32: 0.086051
```

- **Method:** It adds and subtracts the closed form for corner pieces of the two rectangles.

### `PerpendicularRectanglesOffset`

- **In plain words:** How much of the radiation that leaves one rectangle lands on a second rectangle that is at a right angle to it and can be shifted or have another size?
- **Call:** `viewfactor.PerpendicularRectanglesOffset(r1, r2)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func PerpendicularRectanglesOffset[T Float](r1, r2 Rect[T]) (T, error)`. For single precision, write `viewfactor.PerpendicularRectanglesOffset[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `Rect[float64]` | `Rect`, lengths in one unit | First rectangle, in the plane z = 0, given by the corners `x0`, `x1`, `y0`, `y1`. | All four finite, with `x0 < x1` and `y0 < y1`. |
| `r2` | `Rect[float64]` | `Rect` | Second rectangle, in the plane x = 0. Its `x0` and `x1` are positions along z. | Same rules as `r1`. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` when an input is not a finite number or is outside its range. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.PerpendicularRectanglesOffset(viewfactor.Rect[float64]{X0: 0, X1: 1, Y0: 0, Y1: 1}, viewfactor.Rect[float64]{X0: 0, X1: 1, Y0: 0, Y1: 1})
if err != nil {
	panic(err)
}
g, err := viewfactor.PerpendicularRectanglesOffset[float32](viewfactor.Rect[float32]{X0: 0, X1: 1, Y0: 0, Y1: 1}, viewfactor.Rect[float32]{X0: 0, X1: 1, Y0: 0, Y1: 1})
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.200044
float32: 0.200044
```

- **Method:** It adds and subtracts the closed form for corner pieces of the two rectangles.

### `ParallelRectangles`

- **In plain words:** How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other.
- **Call:** `viewfactor.ParallelRectangles(a, b, c)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func ParallelRectangles[T Float](a, b, c T) (T, error)`. For single precision, write `viewfactor.ParallelRectangles[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `float64` | length, one unit for all lengths | First side of both rectangles. | Finite and greater than 0. |
| `b` | `float64` | length, one unit for all lengths | Second side of both rectangles. | Finite and greater than 0. |
| `c` | `float64` | length, one unit for all lengths | Distance between the two rectangles. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` (its `Name` field gives the first bad input) when an input is not a finite number or is outside the range above. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.ParallelRectangles(1.0, 1.0, 1.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.ParallelRectangles[float32](1.0, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.199825
float32: 0.199825
```

- **Method:** It uses the closed form for equal, directly opposed rectangles, written so that it stays accurate for small and large rectangles.

### `PerpendicularRectangles`

- **In plain words:** How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box.
- **Call:** `viewfactor.PerpendicularRectangles(w, h, l)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func PerpendicularRectangles[T Float](w, h, l T) (T, error)`. For single precision, write `viewfactor.PerpendicularRectangles[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `w` | `float64` | length, one unit for all lengths | Width of the first rectangle, across the shared edge. | Finite and greater than 0. |
| `h` | `float64` | length, one unit for all lengths | Height of the second rectangle, away from the shared edge. | Finite and greater than 0. |
| `l` | `float64` | length, one unit for all lengths | Length of the shared edge. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` (its `Name` field gives the first bad input) when an input is not a finite number or is outside the range above. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.PerpendicularRectangles(1.0, 1.0, 1.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.PerpendicularRectangles[float32](1.0, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.200044
float32: 0.200044
```

- **Method:** It uses the closed form for two rectangles with a common edge at a right angle.

### `Reciprocity`

- **In plain words:** You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas.
- **Call:** `viewfactor.Reciprocity(f12, a1, a2)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func Reciprocity[T Float](f12, a1, a2 T) (T, error)`. For single precision, write `viewfactor.Reciprocity[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f12` | `float64` | no unit | View factor from surface 1 to surface 2. | Finite number from 0 to 1. |
| `a1` | `float64` | area, any unit; same unit as `a2` | Area of surface 1. | Finite and greater than 0. |
| `a2` | `float64` | area | Area of surface 2. | Finite and greater than 0. |

- **Result:** The view factor from surface 2 to surface 1: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` when an input is outside the range above. `*NoValueError` when the result is greater than 1, because the three inputs do not fit one real shape. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.Reciprocity(0.2, 1.0, 2.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.Reciprocity[float32](0.2, 1.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.100000
float32: 0.100000
```

- **Method:** It uses reciprocity: F21 equals F12 times A1 over A2.

### `SummationRemainder`

- **In plain words:** You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left.
- **Call:** `viewfactor.SummationRemainder(known)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func SummationRemainder[T Float](known []T) (T, error)`. For single precision, write `viewfactor.SummationRemainder[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `known` | `[]float64` | list of numbers, no unit | View factors from one surface to the other surfaces, one for each surface that you know. | Each is finite and from 0 to 1. The list can be empty. |

- **Result:** The view factor that is left: one minus the sum of the list, as a number from 0 to 1. A sum that is above 1 only by rounding gives 0. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` when a value in the list is outside 0 to 1. `*NoValueError` when the sum is clearly greater than 1. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.SummationRemainder([]float64{0.2, 0.3})
if err != nil {
	panic(err)
}
g, err := viewfactor.SummationRemainder[float32]([]float32{0.2, 0.3})
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.500000
float32: 0.500000
```

- **Method:** It uses the summation rule: all view factors from one surface in a closed space add up to 1.

### `TwoSurfaceExchange`

- **In plain words:** Two grey surfaces exchange heat by radiation and see only each other. This function gives one number that links their temperatures to the heat flow, with the emissivity of both surfaces taken into account.
- **Call:** `viewfactor.TwoSurfaceExchange(e1, e2, a1, a2, f12)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func TwoSurfaceExchange[T Float](e1, e2, a1, a2, f12 T) (T, error)`. For single precision, write `viewfactor.TwoSurfaceExchange[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e1` | `float64` | no unit | Emissivity of surface 1. | Finite, greater than 0 and at most 1. |
| `e2` | `float64` | no unit | Emissivity of surface 2. | Finite, greater than 0 and at most 1. |
| `a1` | `float64` | area | Area of surface 1. | Finite and greater than 0. |
| `a2` | `float64` | area, same unit as `a1` | Area of surface 2. | Finite and greater than 0. |
| `f12` | `float64` | no unit | View factor from surface 1 to surface 2. | Finite, greater than 0 and at most 1. |

- **Result:** The exchange factor: a number with no unit. Heat flow is sigma times `a1` times this factor times (T1 to the power 4 minus T2 to the power 4). The call returns the number and then the error.
- **Errors:** `*InvalidInputError` when an input is not a finite number or is outside its range. `*NoValueError` when the numbers are valid but the result is not a finite number. `*NoValueError` also when the reverse view factor would be greater than 1. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.TwoSurfaceExchange(0.8, 0.5, 1.0, 1.0, 0.2)
if err != nil {
	panic(err)
}
g, err := viewfactor.TwoSurfaceExchange[float32](0.8, 0.5, 1.0, 1.0, 0.2)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.160000
float32: 0.160000
```

- **Method:** It uses the grey-surface resistance formula: 1 over the sum of the surface resistances and the space resistance.

### `ReradiatingExchange`

- **In plain words:** Two grey surfaces exchange heat by radiation, and a third surface in the same space gives back all it receives (it neither gains nor loses heat). This function gives the exchange factor of the pair.
- **Call:** `viewfactor.ReradiatingExchange(e1, e2, a1, a2, f12)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func ReradiatingExchange[T Float](e1, e2, a1, a2, f12 T) (T, error)`. For single precision, write `viewfactor.ReradiatingExchange[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e1` | `float64` | no unit | Emissivity of surface 1. | Finite, greater than 0 and at most 1. |
| `e2` | `float64` | no unit | Emissivity of surface 2. | Finite, greater than 0 and at most 1. |
| `a1` | `float64` | area | Area of surface 1. | Finite and greater than 0. |
| `a2` | `float64` | area, same unit as `a1` | Area of surface 2. | Finite and greater than 0. |
| `f12` | `float64` | no unit | View factor from surface 1 to surface 2. | Finite, greater than 0 and at most 1. |

- **Result:** The exchange factor: a number with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` when an input is not a finite number or is outside its range. `*NoValueError` when the numbers are valid but the result is not a finite number. `*NoValueError` also when the reverse view factor would be greater than 1. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.ReradiatingExchange(0.8, 0.5, 1.0, 1.0, 0.2)
if err != nil {
	panic(err)
}
g, err := viewfactor.ReradiatingExchange[float32](0.8, 0.5, 1.0, 1.0, 0.2)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.342857
float32: 0.342857
```

- **Method:** It adds the path through the re-radiating surface to the direct path, then uses the grey-surface resistance formula.

### `ShieldedPlatesExchange`

- **In plain words:** Two very large parallel grey plates exchange heat, and thin shields stand between them. This function gives the exchange factor with the shields.
- **Call:** `viewfactor.ShieldedPlatesExchange(e1, e2, eShield, shields)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func ShieldedPlatesExchange[T Float](e1, e2, eShield T, shields uint32) (T, error)`. For single precision, write `viewfactor.ShieldedPlatesExchange[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e1` | `float64` | no unit | Emissivity of plate 1. | Finite, greater than 0 and at most 1. |
| `e2` | `float64` | no unit | Emissivity of plate 2. | Finite, greater than 0 and at most 1. |
| `eShield` | `float64` | no unit | Emissivity of each shield (the same for all). | Finite, greater than 0 and at most 1. |
| `shields` | `uint32` | count | Number of shields. | Whole number from 0 to 4,294,967,295. |

- **Result:** The exchange factor: a number with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` when an input is not a finite number or is outside its range. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.ShieldedPlatesExchange(0.8, 0.5, 0.1, 2.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.ShieldedPlatesExchange[float32](0.8, 0.5, 0.1, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.024845
float32: 0.024845
```

- **Method:** It adds one resistance for each plate and each shield surface.

### `GrayEnclosureHeatFlows`

- **In plain words:** A closed space has n grey walls. You know the view factors, areas, emissivities and the emissive power of each wall. This function gives the heat flow that leaves each wall.
- **Call:** `viewfactor.GrayEnclosureHeatFlows(n, f, area, emissivity, eb, work, q)` returns an `error`, with `T` set to `float64` or `float32`. The declaration is `func GrayEnclosureHeatFlows[T Float](n int, f, area, emissivity, eb, work, q []T) error`. For single precision, write `viewfactor.GrayEnclosureHeatFlows[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | count | Number of walls. | Whole number greater than 0. |
| `f` | `[]float64` | no unit | View factors, row by row: `n` times `n` numbers. | Each row sums to 1 within 2^-10. You must give values that obey reciprocity. |
| `area` | `[]float64` | area | Area of each wall: `n` numbers. | Finite and greater than 0. |
| `emissivity` | `[]float64` | no unit | Emissivity of each wall: `n` numbers. | Finite, greater than 0 and at most 1. |
| `eb` | `[]float64` | power per area | Emissive power (blackbody) of each wall: `n` numbers. | Finite and 0 or more. |
| `work` | `[]float64` | scratch space | Work area. The function writes it. | At least `n*(n+1)` numbers. It must not overlap another argument. |
| `q` | `[]float64` | power | Output: the heat flow that leaves each wall. The function writes it. | Exactly `n` numbers. |

- **Result:** Nothing. The heat flows are written into `q`. The call returns only an `error`.
- **Errors:** `*InvalidInputError` when a count, an array length or a value is outside its range (the first bad argument in the order of the call is named). `*NoValueError` when a pivot is zero or a result is not a finite number. The function may have changed `work` and `q` before it failed. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f := []float64{0, 1, 1, 0}
area := []float64{1, 1}
emissivity := []float64{0.8, 0.8}
eb := []float64{100, 50}
work := make([]float64, 6)
q := make([]float64, 2)
if err := viewfactor.GrayEnclosureHeatFlows(2, f, area, emissivity, eb, work, q); err != nil {
	panic(err)
}
fmt.Printf("%.4f %.4f\n", q[0], q[1])
```

```text
33.3333 -33.3333
```

- **Method:** It solves the radiosity equations of a grey enclosure by Gauss elimination.

### `SphereToCoaxialDisk`

- **In plain words:** How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target.
- **Call:** `viewfactor.SphereToCoaxialDisk(r, h)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func SphereToCoaxialDisk[T Float](r, h T) (T, error)`. For single precision, write `viewfactor.SphereToCoaxialDisk[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `float64` | length, one unit for all lengths | Radius of the disk. | Finite and greater than 0. |
| `h` | `float64` | length, one unit for all lengths | Distance from the centre of the sphere to the plane of the disk. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` (its `Name` field gives the first bad input) when an input is not a finite number or is outside the range above. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.SphereToCoaxialDisk(1.0, 2.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.SphereToCoaxialDisk[float32](1.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.052786
float32: 0.052786
```

- **Method:** It uses the closed form for a sphere and a coaxial disk.

### `SphereToRectangleCorner`

- **In plain words:** How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre.
- **Call:** `viewfactor.SphereToRectangleCorner(a, b, h)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func SphereToRectangleCorner[T Float](a, b, h T) (T, error)`. For single precision, write `viewfactor.SphereToRectangleCorner[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `float64` | length, one unit for all lengths | First side of the rectangle. | Finite and greater than 0. |
| `b` | `float64` | length, one unit for all lengths | Second side of the rectangle. | Finite and greater than 0. |
| `h` | `float64` | length, one unit for all lengths | Distance from the centre of the sphere to the plane of the rectangle. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` (its `Name` field gives the first bad input) when an input is not a finite number or is outside the range above. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.SphereToRectangleCorner(1.0, 1.0, 1.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.SphereToRectangleCorner[float32](1.0, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.041667
float32: 0.041667
```

- **Method:** It uses the closed form with an arc tangent for a sphere and a rectangle.

### `ConcentricSpheres`

- **In plain words:** How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell.
- **Call:** `viewfactor.ConcentricSpheres(rInner, rOuter)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func ConcentricSpheres[T Float](rInner, rOuter T) (T, error)`. For single precision, write `viewfactor.ConcentricSpheres[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rInner` | `float64` | length, one unit for all lengths | Radius of the inner sphere. | Finite and greater than 0. |
| `rOuter` | `float64` | length, one unit for all lengths | Radius of the outer sphere. | Finite, greater than 0 and greater than `r_inner`. |

- **Result:** The view factor: a number from 0 to 1 with no unit. It is the share of the outer sphere that the inner sphere takes. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` (its `Name` field gives the first bad input) when an input is not a finite number or is outside the range above. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.ConcentricSpheres(1.0, 2.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.ConcentricSpheres[float32](1.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.250000
float32: 0.250000
```

- **Method:** It is the ratio of the two areas: the square of the inner radius over the square of the outer radius.

### `SphereToParallelRectangleOffset`

- **In plain words:** How much of the radiation that leaves a small ball lands on a rectangle in a plane at some distance from the ball, where the rectangle can be shifted sideways?
- **Call:** `viewfactor.SphereToParallelRectangleOffset(x0, x1, y0, y1, h)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func SphereToParallelRectangleOffset[T Float](x0, x1, y0, y1, h T) (T, error)`. For single precision, write `viewfactor.SphereToParallelRectangleOffset[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x0` | `float64` | length | Left edge of the rectangle, measured from the point nearest to the ball centre. | Finite; signed. |
| `x1` | `float64` | length | Right edge of the rectangle. | Finite and greater than `x0`. |
| `y0` | `float64` | length | Near edge of the rectangle. | Finite; signed. |
| `y1` | `float64` | length | Far edge of the rectangle. | Finite and greater than `y0`. |
| `h` | `float64` | length | Distance from the ball centre to the plane of the rectangle. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` when an input is not a finite number or is outside its range. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.SphereToParallelRectangleOffset(0.0, 1.0, 0.0, 1.0, 1.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.SphereToParallelRectangleOffset[float32](0.0, 1.0, 0.0, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.041667
float32: 0.041667
```

- **Method:** It adds and subtracts four signed corner terms of the closed form.

### `SphereToCoaxialAnnulus`

- **In plain words:** How much of the radiation that leaves a ball lands on a flat ring whose centre line goes through the centre of the ball?
- **Call:** `viewfactor.SphereToCoaxialAnnulus(rInner, rOuter, h)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func SphereToCoaxialAnnulus[T Float](rInner, rOuter, h T) (T, error)`. For single precision, write `viewfactor.SphereToCoaxialAnnulus[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rInner` | `float64` | length | Radius of the hole of the ring. | Finite, 0 or more, and less than `r_outer`. |
| `rOuter` | `float64` | length | Radius of the outside of the ring. | Finite and greater than `r_inner`. |
| `h` | `float64` | length | Distance from the ball centre to the plane of the ring. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` when an input is not a finite number or is outside its range. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.SphereToCoaxialAnnulus(0.5, 1.0, 2.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.SphereToCoaxialAnnulus[float32](0.5, 1.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.037858
float32: 0.037858
```

- **Method:** It uses the closed form for the difference of two coaxial disks.

### `SphereToTriangle`

- **In plain words:** How much of the radiation that leaves a ball lands on a flat triangle? You give the three corners of the triangle, measured from the centre of the ball.
- **Call:** `viewfactor.SphereToTriangle(p0, p1, p2)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func SphereToTriangle[T Float](p0, p1, p2 [3]T) (T, error)`. For single precision, write `viewfactor.SphereToTriangle[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p0` | `[3]float64` | array of 3 lengths | First corner of the triangle (x, y, z). | Finite numbers. The centre of the ball must not be in the plane of the triangle. |
| `p1` | `[3]float64` | array of 3 lengths | Second corner. | Finite numbers. |
| `p2` | `[3]float64` | array of 3 lengths | Third corner. | Finite numbers. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` when an input is not a finite number or is outside its range. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.SphereToTriangle([3]float64{0, 0, 1}, [3]float64{1, 0, 1}, [3]float64{0, 1, 1})
if err != nil {
	panic(err)
}
g, err := viewfactor.SphereToTriangle[float32]([3]float32{0, 0, 1}, [3]float32{1, 0, 1}, [3]float32{0, 1, 1})
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.027043
float32: 0.027043
```

- **Method:** It uses the closed form for a spherical triangle, from the triple product and the dot products of the corner vectors.

### `CrossedStrings`

- **In plain words:** How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides.
- **Call:** `viewfactor.CrossedStrings(crossed, uncrossed, w1)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func CrossedStrings[T Float](crossed, uncrossed, w1 T) (T, error)`. For single precision, write `viewfactor.CrossedStrings[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `crossed` | `float64` | length, one unit for all lengths | Sum of the lengths of the two crossed strings. | Finite and greater than 0. |
| `uncrossed` | `float64` | length, one unit for all lengths | Sum of the lengths of the two uncrossed strings. | Finite and greater than 0. |
| `w1` | `float64` | length, one unit for all lengths | Width of the first strip. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` when an input is not a finite number greater than 0. `*NoValueError` when the result is outside the range 0 to 1 (the lengths do not fit one real shape), or is not finite. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.CrossedStrings(2.8284, 2.0, 1.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.CrossedStrings[float32](2.8284, 2.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.414200
float32: 0.414200
```

- **Method:** It uses the crossed-strings rule of Hottel: crossed minus uncrossed, divided by two times the width.

### `ParallelStrips`

- **In plain words:** How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width.
- **Call:** `viewfactor.ParallelStrips(w, h)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func ParallelStrips[T Float](w, h T) (T, error)`. For single precision, write `viewfactor.ParallelStrips[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `w` | `float64` | length, one unit for all lengths | Width of both strips. | Finite and greater than 0. |
| `h` | `float64` | length, one unit for all lengths | Distance between the strips. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` (its `Name` field gives the first bad input) when an input is not a finite number or is outside the range above. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.ParallelStrips(1.0, 1.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.ParallelStrips[float32](1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.414214
float32: 0.414214
```

- **Method:** It uses the closed form for two equal, directly opposed strips.

### `StripsCommonEdge`

- **In plain words:** How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof.
- **Call:** `viewfactor.StripsCommonEdge(w1, w2, angle)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func StripsCommonEdge[T Float](w1, w2, angle T) (T, error)`. For single precision, write `viewfactor.StripsCommonEdge[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `w1` | `float64` | length, one unit for all lengths | Width of the first strip. | Finite and greater than 0. |
| `w2` | `float64` | length, one unit for all lengths | Width of the second strip. | Finite and greater than 0. |
| `angle` | `float64` | radian | Angle between the two strips. | Finite, greater than 0 and less than pi. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` (its `Name` field gives the first bad input) when an input is not a finite number or is outside the range above. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.StripsCommonEdge(1.0, 1.0, 1.5708)
if err != nil {
	panic(err)
}
g, err := viewfactor.StripsCommonEdge[float32](1.0, 1.0, 1.5708)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.292892
float32: 0.292892
```

- **Method:** It uses the closed form for two strips with a common edge.

### `ParallelStripsOffset`

- **In plain words:** How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips.
- **Call:** `viewfactor.ParallelStripsOffset(w1, w2, s, h)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func ParallelStripsOffset[T Float](w1, w2, s, h T) (T, error)`. For single precision, write `viewfactor.ParallelStripsOffset[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `w1` | `float64` | length, one unit for all lengths | Width of the first strip. | Finite and greater than 0. |
| `w2` | `float64` | length, one unit for all lengths | Width of the second strip. | Finite and greater than 0. |
| `s` | `float64` | length, same unit as the other lengths | Sideways shift of the start of the second strip; it can be negative. | Finite number, any sign. |
| `h` | `float64` | length, one unit for all lengths | Distance between the strips. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` (its `Name` field gives the first bad input) when an input is not a finite number or is outside the range above. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.ParallelStripsOffset(1.0, 1.0, 0.5, 1.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.ParallelStripsOffset[float32](1.0, 1.0, 0.5, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.342371
float32: 0.342371
```

- **Method:** It uses the crossed-strings rule on the four distances between the strip ends.

### `ParallelCylinders`

- **In plain words:** How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side.
- **Call:** `viewfactor.ParallelCylinders(r, d)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func ParallelCylinders[T Float](r, d T) (T, error)`. For single precision, write `viewfactor.ParallelCylinders[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `float64` | length, one unit for all lengths | Radius of both cylinders. | Finite and greater than 0. |
| `d` | `float64` | length, one unit for all lengths | Distance between the two axes. | Finite and at least `2 r` (the pipes may touch, but not overlap). |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` (its `Name` field gives the first bad input) when an input is not a finite number or is outside the range above. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.ParallelCylinders(1.0, 3.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.ParallelCylinders[float32](1.0, 3.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.110696
float32: 0.110696
```

- **Method:** It uses the closed form for two equal cylinders.

### `ConcentricCylinders`

- **In plain words:** How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe.
- **Call:** `viewfactor.ConcentricCylinders(rInner, rOuter)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func ConcentricCylinders[T Float](rInner, rOuter T) (T, error)`. For single precision, write `viewfactor.ConcentricCylinders[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rInner` | `float64` | length, one unit for all lengths | Radius of the inner cylinder. | Finite and greater than 0. |
| `rOuter` | `float64` | length, one unit for all lengths | Radius of the outer cylinder. | Finite, greater than 0 and greater than `r_inner`. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` (its `Name` field gives the first bad input) when an input is not a finite number or is outside the range above. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.ConcentricCylinders(1.0, 2.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.ConcentricCylinders[float32](1.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.500000
float32: 0.500000
```

- **Method:** It is the ratio of the two radii.

### `PlaneToTubeRow`

- **In plain words:** How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger.
- **Call:** `viewfactor.PlaneToTubeRow(d, s)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func PlaneToTubeRow[T Float](d, s T) (T, error)`. For single precision, write `viewfactor.PlaneToTubeRow[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `float64` | length, one unit for all lengths | Outer diameter of one tube. | Finite and greater than 0. |
| `s` | `float64` | length, one unit for all lengths | Distance between the centres of two next tubes (the pitch). | Finite and at least `d`. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` (its `Name` field gives the first bad input) when an input is not a finite number or is outside the range above. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.PlaneToTubeRow(1.0, 2.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.PlaneToTubeRow[float32](1.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.657573
float32: 0.657573
```

- **Method:** It uses the closed form for one pitch of a tube row.

### `StripToCylinder`

- **In plain words:** How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees.
- **Call:** `viewfactor.StripToCylinder(r, b1, b2, c)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func StripToCylinder[T Float](r, b1, b2, c T) (T, error)`. For single precision, write `viewfactor.StripToCylinder[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `float64` | length, one unit for all lengths | Radius of the cylinder. | Finite and greater than 0. |
| `b1` | `float64` | length, same unit as the other lengths | Start of the strip, measured on the plane from the foot of the pipe axis. | Finite number, any sign. |
| `b2` | `float64` | length, same unit as the other lengths | End of the strip. | Finite and greater than `b1`. |
| `c` | `float64` | length, one unit for all lengths | Distance from the pipe axis to the plane. | Finite and greater than `r`. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` (its `Name` field gives the first bad input) when an input is not a finite number or is outside the range above. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.StripToCylinder(1.0, 0.0, 1.0, 2.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.StripToCylinder[float32](1.0, 0.0, 1.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.463648
float32: 0.463648
```

- **Method:** It uses the difference of two arc tangents, divided by the width of the strip.

### `ParallelCylindersUnequal`

- **In plain words:** Two long parallel round rods have different radii. How much of the radiation that leaves the first rod lands on the second rod?
- **Call:** `viewfactor.ParallelCylindersUnequal(r1, r2, d)` returns `(T, error)`, with `T` set to `float64` or `float32`. The declaration is `func ParallelCylindersUnequal[T Float](r1, r2, d T) (T, error)`. For single precision, write `viewfactor.ParallelCylindersUnequal[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `float64` | length | Radius of rod 1. | Finite and greater than 0. |
| `r2` | `float64` | length | Radius of rod 2. | Finite and greater than 0. |
| `d` | `float64` | length | Distance between the two centre lines. | Finite, greater than 0 and at least `r1 + r2`. The rods may touch. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns the number and then the error.
- **Errors:** `*InvalidInputError` when an input is not a finite number or is outside its range. `*NoValueError` when the numbers are valid but the result is not a finite number. Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names.
- **Example:**

```go
f, err := viewfactor.ParallelCylindersUnequal(1.0, 2.0, 4.0)
if err != nil {
	panic(err)
}
g, err := viewfactor.ParallelCylindersUnequal[float32](1.0, 2.0, 4.0)
if err != nil {
	panic(err)
}
fmt.Printf("float64: %.6f\n", f)
fmt.Printf("float32: %.6f\n", g)
```

```text
float64: 0.169384
float32: 0.169384
```

- **Method:** It uses a closed form for two cylinders of different radius.

## Errors

Every function, except `GrayEnclosureHeatFlows` (it gives only an error), returns a number and an `error`. Check the `error` before you use the number. A good call returns a `nil` error.

- `ErrInvalidInput` and `ErrNoValue` are two error values. Use `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)` to find the kind of error. This also works when your code wraps the error.
- `*InvalidInputError` means that an input is outside its range. It has the fields `Name` (the name of the first bad input) and `Reason`.
- `*NoValueError` means that each input is valid, but the inputs together give no number. It has the field `Reason`.
- Use `errors.As` to read the fields, as the second quick start program shows.
- The text of an error has this form: `invalid input {name}: {reason}` or `no value: {reason}`.

## Number types

- Each function accepts `float32` and `float64`, and defined types with these base types. The type `Float` names this set.
- Go takes the type from the arguments, or you write it in square brackets: `[float32]`.
- A `float32` call rounds to single precision. Go computes some `float32` steps in `float64` and rounds back.
- `Rect[T]` is a rectangle `[X0, X1]` by `[Y0, Y1]` with `X0 < X1` and `Y0 < Y1`.
- All lengths in one call use one unit. Areas use its square. Angles are in radian. View factors have no unit.
- The library does not convert units.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/validation-report.json) covers 26 functions of the Rust core, not all functions. It compares each function with 1,063 reference rows for each precision: 765 values and 298 error cases. The reference values are closed forms that the Python library mpmath calculates with 70 digits. A result passes when `|y - o| <= 16 * eps * scale`, where `y` is the result, `o` is the reference value and `eps` is the size of one step of the number type. The `scale` term accounts for cancellation, so the bound is not a relative error for all inputs. The Go package uses the same bound as the Rust core. Go calculates its own sine, cosine and similar steps, so its last bits can differ from the Rust result.

## Release notes

- Each release is the git tag `go/v<version>`. Install with `go get ricemath.com/viewfactor@latest`.
- The package gives all 45 functions for `float64` and `float32`. It uses only the Go standard library.
- The Rust crate `ricemath-viewfactor` is on crates.io (0.1.0 and 0.1.1, both 2026-12-08). The Go package follows its functions.

The full list is in [CHANGELOG.md](CHANGELOG.md). The notes for the Rust crate are in the [CHANGELOG.md of the repository](https://github.com/ricemath/ricemath-viewfactor/blob/main/CHANGELOG.md).

The licence files are [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE). The rules for a change are in [CONTRIBUTING.md](CONTRIBUTING.md).

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-viewfactor/issues).

Not in this language: concentric_spheres_batch, reciprocity_batch, two_surface_exchange_batch, batch_kernel

The batch functions are in the Rust library only.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

These notes are for people who work on the package. The older guide is [docs/go.md](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/go.md).

### Status

| Go part | Scope | Status |
|---|---|---|
| 1 | Module, floating types, errors, fixture reader | Done |
| 2 | Relations and enclosure exchange | Done |
| 3 | Rectangle pairs and offset rectangles | Done |
| 4 | Disks, annuli and differential elements | Done |
| 5 | Cylinder enclosures and coaxial cylinders | Done |
| 6 | Sphere views | Done |
| 7 | Strips and tubes in 2D | Done |
| 8 | Guide, checked examples and README link | Done |
| 9 | cgo package | Done |

### Results and bits

The Go functions follow the Rust operation order, but Go's `math` transcendental algorithms differ from
Rust's `libm`. Go computes `float32` transcendental calls in `float64` before rounding back. Results can
therefore differ in the last bits and are not bit-identical between Go and Rust.

Go fixture replays use the same bounds as Rust: `abs(result - oracle) <= k * eps * scale`, with
`eps = 2^-52` for `float64` and `2^-23` for `float32`. Each row supplies `k` and `scale`, including
cancellation scales. These fixture tolerances do not promise relative accuracy for every geometry:
small or distant targets and thin annuli can lose precision through cancellation.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds the product and
prevents an architecture from fusing the operations into a fused multiply-add (FMA).

### Tests

Run `tools/gate.sh` from the repository root. Go tests replay `tests/fixtures/values.tsv` and
`values_f32.tsv`, plus these generated `tests/data/` tables and their `_f32.tsv` partners:

| Fixture tables |
|---|
| `annulus_pairs.tsv`, `coaxial_cylinders.tsv`, `element_disk_offset.tsv`, `element_offset.tsv` |
| `gray_exchange.tsv`, `gray_network.tsv`, `perp_offset.tsv` |
| `sphere_offset.tsv`, `unequal_tubes.tsv` |

The gate also checks geometric properties and both floating types. Its Go steps use the following commands
from `go/` (formatting commands run from the repository root):

```sh
go build ./...
go vet ./...
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
```

The lint configuration is `go/.golangci.yml`. From the repository root, `gofumpt -l go` and `goimports -l go`
must print nothing. The gate runs installed formatters and linters and reports missing tools as skipped. The
race detector requires a C compiler; without one the gate runs tests with `CGO_ENABLED=0`.

The gate cross builds with cgo disabled:

```sh
CGO_ENABLED=0 GOOS=linux GOARCH=arm64 go build ./...
CGO_ENABLED=0 GOOS=darwin GOARCH=arm64 go build ./...
CGO_ENABLED=0 GOOS=windows GOARCH=amd64 go build ./...
CGO_ENABLED=0 GOOS=js GOARCH=wasm go build ./...
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go build ./...
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The `linux/s390x` build checks a big-endian target. Cross builds check compilation, without executing target
binaries. The gate uses `GOTOOLCHAIN=local`, `GOPROXY=off` and `GOWORK=off` and ends with `GATE GREEN` on
success.

Run the five examples and two document tests with `cd go && go test -race -run 'Example|Docs' -v ./...`.

`TestDocsGoHoldsTheExample` checks the marked code and output below against `go/example_test.go` and reports
the document line of an output mismatch. `TestDocsGoNamesEveryFunction` checks all 45 names against the
existing port map.

### cgo package

Import path: `ricemath.com/viewfactor/cgo` (package `viewfactorcgo`). It is
optional: the pure Go package `viewfactor` is the default and needs no cgo. Build the static library first:

```sh
cargo build --release -p ricemath-viewfactor-capi
```

The package gives the Rust results themselves, through the C library, for the 26 functions that
`capi/include/ricemath_viewfactor.h` declares. The `float64` functions have the names and signatures of
package `viewfactor`; the `float32` functions add the suffix `F32`. Errors are the error types of package
`viewfactor`. Each call has its own error record, so calls run concurrently. With `CGO_ENABLED=0` only the
package comment is built. The tests of `go/cgo` check, on every row of the fixtures, that cgo and pure Go
agree within the fixture bounds.

One run of `go test -run '^$' -bench . -benchtime 200000x ./cgo/` (Intel Xeon E5-2650 v4):

| Benchmark | ns/op |
|---|---|
| CylinderEndToEndGo | 54.9 |
| CylinderEndToEndCgo | 647 |
| CrossedStringsGo | 86.0 |
| CrossedStringsCgo | 647 |

Choose the pure Go package unless you need the bit-exact Rust results: a cgo call costs about 600 ns more
than these Go calls and the build needs a C compiler and the Rust library.

