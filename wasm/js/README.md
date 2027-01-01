# @ricemath/viewfactor, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-viewfactor/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-viewfactor/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-viewfactor/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-viewfactor/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-viewfactor/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-viewfactor/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-viewfactor/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-viewfactor/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-viewfactor/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-viewfactor/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-viewfactor/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-viewfactor/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-viewfactor/blob/main/vb/README.md)

When two surfaces are at different temperatures, heat travels between them as radiation. A view factor tells you how much of the radiation that leaves one surface lands on the other. It is a number from 0 (the surfaces cannot see each other) to 1 (the first surface sees only the second one). This library gives that number for many common shapes, such as plates, pipes, balls and boxes. Engineers use it to design ovens, furnaces, boilers, heaters, lamps and spacecraft. Scientists and students use it to check their own work. For example, you have two square walls, each 1 metre by 1 metre, that face each other 1 metre apart. You call `parallel_rectangles` with 1, 1 and 1. The answer is about 0.2. This means that one fifth of the radiation that leaves one wall lands on the other wall. You can use any length unit, but you must use the same unit for all lengths in one call.

**Words to know:**

- **Radiation:** Heat that travels as light does, with no air or contact needed. A hot oven wall warms a pot this way.
- **Surface:** One part of the boundary of a space, such as a wall, a plate or a pipe.
- **View factor:** The share of the radiation that leaves one surface and lands straight on another surface. It is a number from 0 to 1. Other names are configuration factor and shape factor.
- **Enclosure:** A closed space whose walls all see each other. The view factors from one wall to all walls add up to 1.
- **Summation rule:** The rule that all view factors from one surface of an enclosure add up to 1.
- **Reciprocity:** The rule that links the two directions between two surfaces: area 1 times F12 equals area 2 times F21.
- **Differential element:** A very small flat patch of a surface, so small that you can treat it as a point.
- **Coaxial:** Having the same centre line (axis).
- **Disk:** A flat round plate.
- **Annulus:** A flat ring: a disk with a round hole in the middle.
- **Cylinder:** A round tube or can. A closed cylinder has a flat end at each side.
- **Concentric:** Having the same centre.
- **Strip:** A flat surface that is very long in one direction, so its ends do not matter.
- **2D (two-dimensional):** A shape that has the same cross-section along its whole length, so you can draw it as a flat picture.
- **Crossed strings:** A method of Hottel. You stretch strings between the ends of two strips and use their lengths to find the view factor.
- **Pitch:** The distance between the centres of two next tubes in a row.
- **Radian:** A unit of angle. A half turn is about 3.14159 radian (pi).
- **Closed form:** A formula that gives the answer in one step, with no repeat loop.

This package holds the ricemath-viewfactor WebAssembly module (`viewfactor.wasm`) and a small wrapper. It has 45 functions for `f64` and `f32` numbers, and TypeScript types.

## Install

```sh
npm install @ricemath/viewfactor
```

- Package: `@ricemath/viewfactor` on npm.
- Node 22 or later, or a browser that supports WebAssembly. The module has no native part, so it works on every platform that runs Node 22 or such a browser.
- The package is an ES module only. Use `import`, not `require`.
- Use one module instance for each thread.

Import line:

```js
import { load, ViewfactorError } from '@ricemath/viewfactor';
```

## Quick start

### Node: get a result

```js
import { load } from '@ricemath/viewfactor';

const m = await load(); // loads the packaged viewfactor.wasm
console.log(m.f64.parallelRectangles(1, 2, 3));
console.log(m.f64.concentricSpheres(1, 2));
```

Printed:

```text
0.06033138536995367
0.25
```

### Node: show an error

A call that fails throws `ViewfactorError`.

```js
import { load, ViewfactorError } from '@ricemath/viewfactor';

const m = await load();
try {
  m.f64.coaxialDisks(-1, 2, 1.5);
} catch (e) {
  if (e instanceof ViewfactorError) console.log(e.code, e.input);
}
```

Printed:

```text
invalid_input r1
```

### Browser

`load()` with no argument fetches `viewfactor.wasm` from the folder of `viewfactor.js`.
A bundler can move the .wasm file. Then give `load()` the bytes or a compiled module.

```js
import { load } from '@ricemath/viewfactor';

const bytes = await (await fetch('/assets/viewfactor.wasm')).arrayBuffer();
const m = await load(bytes);
// Or: const m = await load(await WebAssembly.compileStreaming(fetch('/assets/viewfactor.wasm')));
console.log(m.f64.concentricSpheres(1, 2));
```

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
Each of `f64` and `f32` has one member for each function below. The member name is the function name in camelCase.
`call(name, args)` calls a function by its snake_case name with a list of numbers.
The `f32` object rounds each argument to `f32` before the call.
In the examples, `m` is the object that `await load()` gives. The page test runs each example and compares its output with the block that follows it.


| Function | Question it answers |
| --- | --- |
| [`reciprocity`](#reciprocity) | You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas. |
| [`parallelRectangles`](#parallelrectangles) | How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? |
| [`perpendicularRectangles`](#perpendicularrectangles) | How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? |
| [`coaxialDisks`](#coaxialdisks) | How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? |
| [`diskToCoaxialAnnulus`](#disktocoaxialannulus) | How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? |
| [`cylinderEndToEnd`](#cylinderendtoend) | How much of the radiation that leaves one flat end of a can lands on the other flat end? |
| [`cylinderEndToSide`](#cylinderendtoside) | How much of the radiation that leaves one flat end of a can lands on the curved side wall? |
| [`cylinderSideToEnd`](#cylindersidetoend) | How much of the radiation that leaves the curved side wall lands on one flat end? |
| [`cylinderSideToSelf`](#cylindersidetoself) | How much of the radiation that leaves the curved side wall lands on the side wall itself? |
| [`sphereToCoaxialDisk`](#spheretocoaxialdisk) | How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? |
| [`sphereToRectangleCorner`](#spheretorectanglecorner) | How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? |
| [`concentricSpheres`](#concentricspheres) | How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? |
| [`crossedStrings`](#crossedstrings) | How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? |
| [`parallelStrips`](#parallelstrips) | How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? |
| [`stripsCommonEdge`](#stripscommonedge) | How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? |
| [`parallelStripsOffset`](#parallelstripsoffset) | How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? |
| [`parallelCylinders`](#parallelcylinders) | How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? |
| [`concentricCylinders`](#concentriccylinders) | How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? |
| [`planeToTubeRow`](#planetotuberow) | How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? |
| [`stripToCylinder`](#striptocylinder) | How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? |
| [`elementToParallelRectangle`](#elementtoparallelrectangle) | How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? |
| [`elementToPerpendicularRectangle`](#elementtoperpendicularrectangle) | How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? |
| [`elementToCoaxialDisk`](#elementtocoaxialdisk) | How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? |
| [`elementToSphere`](#elementtosphere) | How much of the radiation that leaves a small patch lands on a ball in front of it? |
| [`parallelRectanglesOffset`](#parallelrectanglesoffset) | How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? |
| [`summationRemainder`](#summationremainder) | You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left. |
| [`coaxialCylindersOuterToInner`](#coaxialcylindersoutertoinner) | How much of the radiation that leaves the inside wall of the outer tube lands on the inner tube? |
| [`coaxialCylindersInnerToOuter`](#coaxialcylindersinnertoouter) | How much of the radiation that leaves the inner tube lands on the inside wall of the outer tube? |
| [`coaxialCylindersOuterToSelf`](#coaxialcylindersoutertoself) | How much of the radiation that leaves the inside wall of the outer tube lands on the same wall? |
| [`coaxialCylindersOuterToEnd`](#coaxialcylindersoutertoend) | How much of the radiation that leaves the inside wall of the outer tube lands on one flat ring at an end? |
| [`annulusToCoaxialDisk`](#annulustocoaxialdisk) | How much of the radiation that leaves a flat ring lands on a round plate on the same axis? |
| [`annulusToCoaxialAnnulus`](#annulustocoaxialannulus) | How much of the radiation that leaves one flat ring lands on a second flat ring on the same axis? |
| [`elementToParallelRectangleOffset`](#elementtoparallelrectangleoffset) | How much of the radiation that leaves a tiny patch lands on a parallel rectangle that is not over the patch? |
| [`elementToPerpendicularRectangleOffset`](#elementtoperpendicularrectangleoffset) | How much of the radiation that leaves a tiny patch lands on a rectangle in a plane at a right angle, when the rectangle is not at the foot of the patch? |
| [`elementToParallelDiskOffset`](#elementtoparalleldiskoffset) | How much of the radiation that leaves a tiny patch lands on a parallel disk whose axis is not through the patch? |
| [`elementToParallelAnnulusOffset`](#elementtoparallelannulusoffset) | How much of the radiation that leaves a tiny patch lands on a parallel flat ring whose axis is not through the patch? |
| [`perpendicularRectanglesOffset`](#perpendicularrectanglesoffset) | How much of the radiation that leaves one rectangle lands on a second rectangle in a plane at a right angle, when the sides are parallel but not aligned? |
| [`twoSurfaceExchange`](#twosurfaceexchange) | What share of the black-body heat flow is exchanged between two gray surfaces that see only each other? |
| [`reradiatingExchange`](#reradiatingexchange) | What share of the black-body heat flow is exchanged between two gray surfaces when a third surface re-emits all the heat it gets? |
| [`shieldedPlatesExchange`](#shieldedplatesexchange) | What share of the black-body heat flow gets through two big parallel plates that have thin gray shields between them? |
| [`grayEnclosureHeatFlows`](#grayenclosureheatflows) | What is the net heat flow out of each surface of a closed space whose walls are gray, when you know the view factors, the areas, the emissivities and the black-body emissive powers? |
| [`sphereToParallelRectangleOffset`](#spheretoparallelrectangleoffset) | How much of the radiation that leaves a ball lands on a parallel rectangle that is not under the ball? |
| [`sphereToCoaxialAnnulus`](#spheretocoaxialannulus) | How much of the radiation that leaves a ball lands on a flat ring on the same axis? |
| [`sphereToTriangle`](#spheretotriangle) | How much of the radiation that leaves a ball lands on a flat triangle? |
| [`parallelCylindersUnequal`](#parallelcylindersunequal) | How much of the radiation that leaves one long round rod lands on a second parallel rod that has another radius? |


### `reciprocity`

- **In plain words:** You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas.
- **Call:** `m.f64.reciprocity(f12, a1, a2)`. TypeScript: `reciprocity(f12: Num, a1: Num, a2: Num): number`. Single precision: `m.f32.reciprocity(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f12` | `number` | no unit | View factor from surface 1 to surface 2. | Finite number from 0 to 1. |
| `a1` | `number` | area, any unit; same unit as `a2` | Area of surface 1. | Finite and greater than 0. |
| `a2` | `number` | area | Area of surface 2. | Finite and greater than 0. |

- **Result:** `number`. The view factor from surface 2 to surface 1: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is greater than 1, because the three inputs do not fit one real shape. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.reciprocity(0.2, 1, 2));
```

Printed:

```text
0.1
```

- **Method:** It uses reciprocity: F21 equals F12 times A1 over A2.


### `parallelRectangles`

- **In plain words:** How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other.
- **Call:** `m.f64.parallelRectangles(a, b, c)`. TypeScript: `parallelRectangles(a: Num, b: Num, c: Num): number`. Single precision: `m.f32.parallelRectangles(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `number` | length (one unit for all) | First side of both rectangles. | Finite and greater than 0. |
| `b` | `number` | length (one unit for all) | Second side of both rectangles. | Finite and greater than 0. |
| `c` | `number` | length (one unit for all) | Distance between the two rectangles. | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.parallelRectangles(1, 2, 3));
```

Printed:

```text
0.06033138536995367
```

- **Method:** It uses the closed form for equal, directly opposed rectangles, written so that it stays accurate for small and large rectangles.


### `perpendicularRectangles`

- **In plain words:** How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box.
- **Call:** `m.f64.perpendicularRectangles(w, h, l)`. TypeScript: `perpendicularRectangles(w: Num, h: Num, l: Num): number`. Single precision: `m.f32.perpendicularRectangles(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `w` | `number` | length (one unit for all) | Width of the first rectangle, across the shared edge. | Finite and greater than 0. |
| `h` | `number` | length (one unit for all) | Height of the second rectangle, away from the shared edge. | Finite and greater than 0. |
| `l` | `number` | length (one unit for all) | Length of the shared edge. | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.perpendicularRectangles(1, 2, 3));
```

Printed:

```text
0.31899670147905007
```

- **Method:** It uses the closed form for two rectangles with a common edge at a right angle.


### `coaxialDisks`

- **In plain words:** How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target.
- **Call:** `m.f64.coaxialDisks(r1, r2, h)`. TypeScript: `coaxialDisks(r1: Num, r2: Num, h: Num): number`. Single precision: `m.f32.coaxialDisks(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r1` | `number` | length (one unit for all) | Radius of the first disk. | Finite and greater than 0. |
| `r2` | `number` | length (one unit for all) | Radius of the second disk. | Finite and greater than 0. |
| `h` | `number` | length (one unit for all) | Distance between the two disks. | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.coaxialDisks(1, 1, 1));
```

Printed:

```text
0.38196601125010515
```

- **Method:** It uses the closed form for two coaxial disks.


### `diskToCoaxialAnnulus`

- **In plain words:** How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle.
- **Call:** `m.f64.diskToCoaxialAnnulus(r1, r_inner, r_outer, h)`. TypeScript: `diskToCoaxialAnnulus(r1: Num, r_inner: Num, r_outer: Num, h: Num): number`. Single precision: `m.f32.diskToCoaxialAnnulus(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r1` | `number` | length (one unit for all) | Radius of the disk. | Finite and greater than 0. |
| `r_inner` | `number` | length, same unit | Inner radius of the ring. | Finite and at least 0. |
| `r_outer` | `number` | length (one unit for all) | Outer radius of the ring. | Finite, greater than 0 and greater than `r_inner`. |
| `h` | `number` | length (one unit for all) | Distance between the disk and the ring. | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.diskToCoaxialAnnulus(1, 0.5, 1.5, 2));
```

Printed:

```text
0.27684632040001644
```

- **Method:** It takes the view factor of the disk to a disk of the outer radius and removes the part for a disk of the inner radius.


### `cylinderEndToEnd`

- **In plain words:** How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity.
- **Call:** `m.f64.cylinderEndToEnd(r, h)`. TypeScript: `cylinderEndToEnd(r: Num, h: Num): number`. Single precision: `m.f32.cylinderEndToEnd(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `number` | length (one unit for all) | Radius of the cylinder. | Finite and greater than 0. |
| `h` | `number` | length (one unit for all) | Height of the cylinder (distance between the two end disks). | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.cylinderEndToEnd(1, 2));
```

Printed:

```text
0.1715728752538099
```

- **Method:** It uses the closed form for two coaxial disks of the same radius.


### `cylinderEndToSide`

- **In plain words:** How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall.
- **Call:** `m.f64.cylinderEndToSide(r, h)`. TypeScript: `cylinderEndToSide(r: Num, h: Num): number`. Single precision: `m.f32.cylinderEndToSide(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `number` | length (one unit for all) | Radius of the cylinder. | Finite and greater than 0. |
| `h` | `number` | length (one unit for all) | Height of the cylinder (distance between the two end disks). | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.cylinderEndToSide(1, 2));
```

Printed:

```text
0.8284271247461901
```

- **Method:** It uses the summation rule: what does not reach the other end reaches the side.


### `cylinderSideToEnd`

- **In plain words:** How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction.
- **Call:** `m.f64.cylinderSideToEnd(r, h)`. TypeScript: `cylinderSideToEnd(r: Num, h: Num): number`. Single precision: `m.f32.cylinderSideToEnd(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `number` | length (one unit for all) | Radius of the cylinder. | Finite and greater than 0. |
| `h` | `number` | length (one unit for all) | Height of the cylinder (distance between the two end disks). | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.cylinderSideToEnd(1, 2));
```

Printed:

```text
0.20710678118654752
```

- **Method:** It uses reciprocity with the area of the side and the area of the end.


### `cylinderSideToSelf`

- **In plain words:** How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can.
- **Call:** `m.f64.cylinderSideToSelf(r, h)`. TypeScript: `cylinderSideToSelf(r: Num, h: Num): number`. Single precision: `m.f32.cylinderSideToSelf(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `number` | length (one unit for all) | Radius of the cylinder. | Finite and greater than 0. |
| `h` | `number` | length (one unit for all) | Height of the cylinder (distance between the two end disks). | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.cylinderSideToSelf(1, 2));
```

Printed:

```text
0.585786437626905
```

- **Method:** It uses the summation rule: the side sees itself and the two ends.


### `sphereToCoaxialDisk`

- **In plain words:** How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target.
- **Call:** `m.f64.sphereToCoaxialDisk(r, h)`. TypeScript: `sphereToCoaxialDisk(r: Num, h: Num): number`. Single precision: `m.f32.sphereToCoaxialDisk(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `number` | length (one unit for all) | Radius of the disk. | Finite and greater than 0. |
| `h` | `number` | length (one unit for all) | Distance from the centre of the sphere to the plane of the disk. | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.sphereToCoaxialDisk(1, 2));
```

Printed:

```text
0.05278640450004206
```

- **Method:** It uses the closed form for a sphere and a coaxial disk.


### `sphereToRectangleCorner`

- **In plain words:** How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre.
- **Call:** `m.f64.sphereToRectangleCorner(a, b, h)`. TypeScript: `sphereToRectangleCorner(a: Num, b: Num, h: Num): number`. Single precision: `m.f32.sphereToRectangleCorner(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `number` | length (one unit for all) | First side of the rectangle. | Finite and greater than 0. |
| `b` | `number` | length (one unit for all) | Second side of the rectangle. | Finite and greater than 0. |
| `h` | `number` | length (one unit for all) | Distance from the centre of the sphere to the plane of the rectangle. | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.sphereToRectangleCorner(1, 1, 1));
```

Printed:

```text
0.04166666666666667
```

- **Method:** It uses the closed form with an arc tangent for a sphere and a rectangle.


### `concentricSpheres`

- **In plain words:** How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell.
- **Call:** `m.f64.concentricSpheres(r_inner, r_outer)`. TypeScript: `concentricSpheres(r_inner: Num, r_outer: Num): number`. Single precision: `m.f32.concentricSpheres(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r_inner` | `number` | length (one unit for all) | Radius of the inner sphere. | Finite and greater than 0. |
| `r_outer` | `number` | length (one unit for all) | Radius of the outer sphere. | Finite, greater than 0 and greater than `r_inner`. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit. It is the share of the outer sphere that the inner sphere takes.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.concentricSpheres(1, 2));
```

Printed:

```text
0.25
```

- **Method:** It is the ratio of the two areas: the square of the inner radius over the square of the outer radius.


### `crossedStrings`

- **In plain words:** How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides.
- **Call:** `m.f64.crossedStrings(crossed, uncrossed, w1)`. TypeScript: `crossedStrings(crossed: Num, uncrossed: Num, w1: Num): number`. Single precision: `m.f32.crossedStrings(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `crossed` | `number` | length (one unit for all) | Sum of the lengths of the two crossed strings. | Finite and greater than 0. |
| `uncrossed` | `number` | length (one unit for all) | Sum of the lengths of the two uncrossed strings. | Finite and greater than 0. |
| `w1` | `number` | length (one unit for all) | Width of the first strip. | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is outside the range 0 to 1 (the lengths do not fit one real shape), or is not finite. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.crossedStrings(5, 3, 2));
```

Printed:

```text
0.5
```

- **Method:** It uses the crossed-strings rule of Hottel: crossed minus uncrossed, divided by two times the width.


### `parallelStrips`

- **In plain words:** How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width.
- **Call:** `m.f64.parallelStrips(w, h)`. TypeScript: `parallelStrips(w: Num, h: Num): number`. Single precision: `m.f32.parallelStrips(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `w` | `number` | length (one unit for all) | Width of both strips. | Finite and greater than 0. |
| `h` | `number` | length (one unit for all) | Distance between the strips. | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.parallelStrips(1, 1));
```

Printed:

```text
0.4142135623730951
```

- **Method:** It uses the closed form for two equal, directly opposed strips.


### `stripsCommonEdge`

- **In plain words:** How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof.
- **Call:** `m.f64.stripsCommonEdge(w1, w2, angle)`. TypeScript: `stripsCommonEdge(w1: Num, w2: Num, angle: Num): number`. Single precision: `m.f32.stripsCommonEdge(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `w1` | `number` | length (one unit for all) | Width of the first strip. | Finite and greater than 0. |
| `w2` | `number` | length (one unit for all) | Width of the second strip. | Finite and greater than 0. |
| `angle` | `number` | radian | Angle between the two strips. | Finite, greater than 0 and less than pi. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.stripsCommonEdge(1, 1, 1.5707963267948966));
```

Printed:

```text
0.29289321881345254
```

- **Method:** It uses the closed form for two strips with a common edge.


### `parallelStripsOffset`

- **In plain words:** How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips.
- **Call:** `m.f64.parallelStripsOffset(w1, w2, s, h)`. TypeScript: `parallelStripsOffset(w1: Num, w2: Num, s: Num, h: Num): number`. Single precision: `m.f32.parallelStripsOffset(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `w1` | `number` | length (one unit for all) | Width of the first strip. | Finite and greater than 0. |
| `w2` | `number` | length (one unit for all) | Width of the second strip. | Finite and greater than 0. |
| `s` | `number` | length, same unit as the other lengths | Sideways shift of the start of the second strip; it can be negative. | Finite number, any sign. |
| `h` | `number` | length (one unit for all) | Distance between the strips. | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.parallelStripsOffset(1, 1, 0.5, 1));
```

Printed:

```text
0.34237082449104994
```

- **Method:** It uses the crossed-strings rule on the four distances between the strip ends.


### `parallelCylinders`

- **In plain words:** How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side.
- **Call:** `m.f64.parallelCylinders(r, d)`. TypeScript: `parallelCylinders(r: Num, d: Num): number`. Single precision: `m.f32.parallelCylinders(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `number` | length (one unit for all) | Radius of both cylinders. | Finite and greater than 0. |
| `d` | `number` | length (one unit for all) | Distance between the two axes. | Finite and at least `2 r` (the pipes may touch, but not overlap). |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.parallelCylinders(1, 3));
```

Printed:

```text
0.11069596963167251
```

- **Method:** It uses the closed form for two equal cylinders.


### `concentricCylinders`

- **In plain words:** How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe.
- **Call:** `m.f64.concentricCylinders(r_inner, r_outer)`. TypeScript: `concentricCylinders(r_inner: Num, r_outer: Num): number`. Single precision: `m.f32.concentricCylinders(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r_inner` | `number` | length (one unit for all) | Radius of the inner cylinder. | Finite and greater than 0. |
| `r_outer` | `number` | length (one unit for all) | Radius of the outer cylinder. | Finite, greater than 0 and greater than `r_inner`. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.concentricCylinders(1, 2));
```

Printed:

```text
0.5
```

- **Method:** It is the ratio of the two radii.


### `planeToTubeRow`

- **In plain words:** How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger.
- **Call:** `m.f64.planeToTubeRow(d, s)`. TypeScript: `planeToTubeRow(d: Num, s: Num): number`. Single precision: `m.f32.planeToTubeRow(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `number` | length (one unit for all) | Outer diameter of one tube. | Finite and greater than 0. |
| `s` | `number` | length (one unit for all) | Distance between the centres of two next tubes (the pitch). | Finite and at least `d`. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.planeToTubeRow(1, 2));
```

Printed:

```text
0.6575733718138601
```

- **Method:** It uses the closed form for one pitch of a tube row.


### `stripToCylinder`

- **In plain words:** How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees.
- **Call:** `m.f64.stripToCylinder(r, b1, b2, c)`. TypeScript: `stripToCylinder(r: Num, b1: Num, b2: Num, c: Num): number`. Single precision: `m.f32.stripToCylinder(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `number` | length (one unit for all) | Radius of the cylinder. | Finite and greater than 0. |
| `b1` | `number` | length, same unit as the other lengths | Start of the strip, measured on the plane from the foot of the pipe axis. | Finite number, any sign. |
| `b2` | `number` | length, same unit as the other lengths | End of the strip. | Finite and greater than `b1`. |
| `c` | `number` | length (one unit for all) | Distance from the pipe axis to the plane. | Finite and greater than `r`. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.stripToCylinder(1, -1, 1, 3));
```

Printed:

```text
0.3217505543966422
```

- **Method:** It uses the difference of two arc tangents, divided by the width of the strip.


### `elementToParallelRectangle`

- **In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall.
- **Call:** `m.f64.elementToParallelRectangle(a, b, c)`. TypeScript: `elementToParallelRectangle(a: Num, b: Num, c: Num): number`. Single precision: `m.f32.elementToParallelRectangle(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `number` | length (one unit for all) | First side of the rectangle. | Finite and greater than 0. |
| `b` | `number` | length (one unit for all) | Second side of the rectangle. | Finite and greater than 0. |
| `c` | `number` | length (one unit for all) | Distance from the patch to the plane of the rectangle. | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.elementToParallelRectangle(1, 2, 1));
```

Printed:

```text
0.16737500991438375
```

- **Method:** It uses the closed form for a small element and a parallel rectangle.


### `elementToPerpendicularRectangle`

- **In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall.
- **Call:** `m.f64.elementToPerpendicularRectangle(a, b, c)`. TypeScript: `elementToPerpendicularRectangle(a: Num, b: Num, c: Num): number`. Single precision: `m.f32.elementToPerpendicularRectangle(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `number` | length (one unit for all) | Length of the rectangle side that lies in the plane of the patch. | Finite and greater than 0. |
| `b` | `number` | length (one unit for all) | Height of the rectangle, away from the plane of the patch. | Finite and greater than 0. |
| `c` | `number` | length (one unit for all) | Distance from the patch to the plane of the rectangle. | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.elementToPerpendicularRectangle(1, 2, 1));
```

Printed:

```text
0.09506794119240329
```

- **Method:** It uses a closed form with two positive terms, so it stays accurate for a low rectangle.


### `elementToCoaxialDisk`

- **In plain words:** How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window.
- **Call:** `m.f64.elementToCoaxialDisk(r, h)`. TypeScript: `elementToCoaxialDisk(r: Num, h: Num): number`. Single precision: `m.f32.elementToCoaxialDisk(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `number` | length (one unit for all) | Radius of the disk. | Finite and greater than 0. |
| `h` | `number` | length (one unit for all) | Distance from the patch to the disk. | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.elementToCoaxialDisk(1, 1));
```

Printed:

```text
0.5
```

- **Method:** It uses the closed form: the square of the ratio r over h, divided by one plus that square.


### `elementToSphere`

- **In plain words:** How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank.
- **Call:** `m.f64.elementToSphere(r, d)`. TypeScript: `elementToSphere(r: Num, d: Num): number`. Single precision: `m.f32.elementToSphere(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `number` | length (one unit for all) | Radius of the sphere. | Finite and greater than 0. |
| `d` | `number` | length (one unit for all) | Distance from the patch to the centre of the sphere. | Finite and greater than |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.elementToSphere(1, 3));
```

Printed:

```text
0.1111111111111111
```

- **Method:** It uses the closed form: the square of the ratio r over d.


### `parallelRectanglesOffset`

- **In plain words:** How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles.
- **Call:** `m.f64.parallelRectanglesOffset(r1, r2, z)`. TypeScript: `parallelRectanglesOffset(r1: Rect, r2: Rect, z: Num): number`. Single precision: `m.f32.parallelRectanglesOffset(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r1` | `Rect` | `Rect`, lengths in one unit | First rectangle, given by the corners `x0`, `x1`, `y0`, `y1`. | All four are finite, with `x0 < x1` and `y0 < y1`. |
| `r2` | `Rect` | `Rect` | Second rectangle, with the same rules as `r1`. | It lies in a plane parallel to the first. |
| `z` | `number` | length (one unit for all) | Distance between the two planes. | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.parallelRectanglesOffset({ x0: 0, x1: 1, y0: 0, y1: 1 }, { x0: 1, x1: 2, y0: 0, y1: 1 }, 1));
```

Printed:

```text
0.08605048915232723
```

- **Method:** It adds and subtracts the closed form for corner pieces of the two rectangles.


### `summationRemainder`

- **In plain words:** You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left.
- **Call:** `m.f64.summationRemainder(known)`. TypeScript: `summationRemainder(known: List): number`. Single precision: `m.f32.summationRemainder(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `known` | `number` | list of numbers, no unit | View factors from one surface to the other surfaces, one for each surface that you know. | Each is finite and from 0 to 1. The list can be empty. |

- **Result:** `number`. The view factor that is left: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the sum is clearly greater than 1. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.summationRemainder([0.2, 0.3]));
```

Printed:

```text
0.5
```

- **Method:** It uses the summation rule: all view factors from one surface in a closed space add up to 1.


### `coaxialCylindersOuterToInner`

- **In plain words:** How much of the radiation that leaves the inside wall of the outer tube lands on the inner tube? Use it for two tubes that share one axis and have the same length.
- **Call:** `m.f64.coaxialCylindersOuterToInner(r_inner, r_outer, l)`. TypeScript: `coaxialCylindersOuterToInner(r_inner: Num, r_outer: Num, l: Num): number`. Single precision: `m.f32.coaxialCylindersOuterToInner(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r_inner` | `number` | length (one unit for all) | Radius of the inner cylinder. | Finite and greater than 0. |
| `r_outer` | `number` | length (one unit for all) | Radius of the outer cylinder. | Finite and greater than r_inner. |
| `l` | `number` | length (one unit for all) | Length of both cylinders. | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Use less extreme values.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.coaxialCylindersOuterToInner(1, 2, 3));
```

Printed:

```text
0.38575949050600056
```

- **Method:** It uses the closed form for equal-length coaxial cylinders, with the reciprocity and summation rules.


### `coaxialCylindersInnerToOuter`

- **In plain words:** How much of the radiation that leaves the inner tube lands on the inside wall of the outer tube? Use it for two tubes that share one axis and have the same length.
- **Call:** `m.f64.coaxialCylindersInnerToOuter(r_inner, r_outer, l)`. TypeScript: `coaxialCylindersInnerToOuter(r_inner: Num, r_outer: Num, l: Num): number`. Single precision: `m.f32.coaxialCylindersInnerToOuter(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r_inner` | `number` | length (one unit for all) | Radius of the inner cylinder. | Finite and greater than 0. |
| `r_outer` | `number` | length (one unit for all) | Radius of the outer cylinder. | Finite and greater than r_inner. |
| `l` | `number` | length (one unit for all) | Length of both cylinders. | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Use less extreme values.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.coaxialCylindersInnerToOuter(1, 2, 3));
```

Printed:

```text
0.7715189810120011
```

- **Method:** It uses the closed form for equal-length coaxial cylinders, with the reciprocity rule.


### `coaxialCylindersOuterToSelf`

- **In plain words:** How much of the radiation that leaves the inside wall of the outer tube lands on the same wall? Use it to find how much the outer wall sees of itself.
- **Call:** `m.f64.coaxialCylindersOuterToSelf(r_inner, r_outer, l)`. TypeScript: `coaxialCylindersOuterToSelf(r_inner: Num, r_outer: Num, l: Num): number`. Single precision: `m.f32.coaxialCylindersOuterToSelf(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r_inner` | `number` | length (one unit for all) | Radius of the inner cylinder. | Finite and greater than 0. |
| `r_outer` | `number` | length (one unit for all) | Radius of the outer cylinder. | Finite and greater than r_inner. |
| `l` | `number` | length (one unit for all) | Length of both cylinders. | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Use less extreme values.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.coaxialCylindersOuterToSelf(1, 2, 3));
```

Printed:

```text
0.28818399293356567
```

- **Method:** It uses the closed form for equal-length coaxial cylinders, with the summation rule.


### `coaxialCylindersOuterToEnd`

- **In plain words:** How much of the radiation that leaves the inside wall of the outer tube lands on one flat ring at an end? Use it to find the loss through one end of a tube pair.
- **Call:** `m.f64.coaxialCylindersOuterToEnd(r_inner, r_outer, l)`. TypeScript: `coaxialCylindersOuterToEnd(r_inner: Num, r_outer: Num, l: Num): number`. Single precision: `m.f32.coaxialCylindersOuterToEnd(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r_inner` | `number` | length (one unit for all) | Radius of the inner cylinder. | Finite and greater than 0. |
| `r_outer` | `number` | length (one unit for all) | Radius of the outer cylinder. | Finite and greater than r_inner. |
| `l` | `number` | length (one unit for all) | Length of both cylinders. | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Use less extreme values.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.coaxialCylindersOuterToEnd(1, 2, 3));
```

Printed:

```text
0.1630282582802169
```

- **Method:** It uses the summation rule: what does not reach the inner tube or the outer wall goes to the two ends, half to each.


### `annulusToCoaxialDisk`

- **In plain words:** How much of the radiation that leaves a flat ring lands on a round plate on the same axis? Use it for a ring heater that faces a disk.
- **Call:** `m.f64.annulusToCoaxialDisk(r_inner, r_outer, r2, h)`. TypeScript: `annulusToCoaxialDisk(r_inner: Num, r_outer: Num, r2: Num, h: Num): number`. Single precision: `m.f32.annulusToCoaxialDisk(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r_inner` | `number` | length (one unit for all) | Inner radius of the ring (the source). | Finite and 0 or more. |
| `r_outer` | `number` | length (one unit for all) | Outer radius of the ring. | Finite and greater than r_inner. |
| `r2` | `number` | length (one unit for all) | Radius of the disk (the target). | Finite and greater than 0. |
| `h` | `number` | length (one unit for all) | Distance between the two planes. | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Use less extreme values.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.annulusToCoaxialDisk(0.5, 1, 1, 1));
```

Printed:

```text
0.3529976397165651
```

- **Method:** It takes the weighted difference of the view factors of two disks to the target disk.


### `annulusToCoaxialAnnulus`

- **In plain words:** How much of the radiation that leaves one flat ring lands on a second flat ring on the same axis? Use it for two ring-shaped surfaces that face each other.
- **Call:** `m.f64.annulusToCoaxialAnnulus(r1_inner, r1_outer, r2_inner, r2_outer, h)`. TypeScript: `annulusToCoaxialAnnulus(r1_inner: Num, r1_outer: Num, r2_inner: Num, r2_outer: Num, h: Num): number`. Single precision: `m.f32.annulusToCoaxialAnnulus(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r1_inner` | `number` | length (one unit for all) | Inner radius of the first ring (the source). | Finite and 0 or more. |
| `r1_outer` | `number` | length (one unit for all) | Outer radius of the first ring. | Finite and greater than r1_inner. |
| `r2_inner` | `number` | length (one unit for all) | Inner radius of the second ring (the target). | Finite and 0 or more. |
| `r2_outer` | `number` | length (one unit for all) | Outer radius of the second ring. | Finite and greater than r2_inner. |
| `h` | `number` | length (one unit for all) | Distance between the two planes. | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Use less extreme values.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.annulusToCoaxialAnnulus(0.5, 1, 0.5, 1, 1));
```

Printed:

```text
0.2538982228509267
```

- **Method:** It takes the weighted difference of the view factors of disks to the target ring.


### `elementToParallelRectangleOffset`

- **In plain words:** How much of the radiation that leaves a tiny patch lands on a parallel rectangle that is not over the patch? Use it for a sensor that looks at a plate placed to one side.
- **Call:** `m.f64.elementToParallelRectangleOffset(x0, x1, y0, y1, c)`. TypeScript: `elementToParallelRectangleOffset(x0: Num, x1: Num, y0: Num, y1: Num, c: Num): number`. Single precision: `m.f32.elementToParallelRectangleOffset(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x0` | `number` | length (one unit for all) | Lower x bound of the rectangle. | Finite; less than x1. |
| `x1` | `number` | length (one unit for all) | Upper x bound of the rectangle. | Finite. |
| `y0` | `number` | length (one unit for all) | Lower y bound of the rectangle. | Finite; less than y1. |
| `y1` | `number` | length (one unit for all) | Upper y bound of the rectangle. | Finite. |
| `c` | `number` | length (one unit for all) | Distance from the patch to the plane of the rectangle. | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Use less extreme values.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.elementToParallelRectangleOffset(0, 1, 0, 1, 1));
```

Printed:

```text
0.13853160599489298
```

- **Method:** It adds and subtracts the corner form of the parallel rectangle at the four corners.


### `elementToPerpendicularRectangleOffset`

- **In plain words:** How much of the radiation that leaves a tiny patch lands on a rectangle in a plane at a right angle, when the rectangle is not at the foot of the patch? Use it for a wall that stands to one side of a small surface.
- **Call:** `m.f64.elementToPerpendicularRectangleOffset(d, y0, y1, z0, z1)`. TypeScript: `elementToPerpendicularRectangleOffset(d: Num, y0: Num, y1: Num, z0: Num, z1: Num): number`. Single precision: `m.f32.elementToPerpendicularRectangleOffset(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `number` | length (one unit for all) | Distance from the patch to the plane of the rectangle. | Finite and greater than 0. |
| `y0` | `number` | length (one unit for all) | Lower y bound of the rectangle. | Finite; less than y1. |
| `y1` | `number` | length (one unit for all) | Upper y bound of the rectangle. | Finite. |
| `z0` | `number` | length (one unit for all) | Lower z bound of the rectangle. | Finite; 0 or more; less than z1. |
| `z1` | `number` | length (one unit for all) | Upper z bound of the rectangle. | Finite. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Use less extreme values.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.elementToPerpendicularRectangleOffset(1, 0, 1, 0, 1));
```

Printed:

```text
0.055734197002553505
```

- **Method:** It adds and subtracts the corner form of the perpendicular rectangle at the four corners.


### `elementToParallelDiskOffset`

- **In plain words:** How much of the radiation that leaves a tiny patch lands on a parallel disk whose axis is not through the patch? Use it for a sensor that is off the axis of a round plate.
- **Call:** `m.f64.elementToParallelDiskOffset(r, h, e)`. TypeScript: `elementToParallelDiskOffset(r: Num, h: Num, e: Num): number`. Single precision: `m.f32.elementToParallelDiskOffset(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `number` | length (one unit for all) | Radius of the disk. | Finite and greater than 0. |
| `h` | `number` | length (one unit for all) | Distance from the patch to the plane of the disk. | Finite and greater than 0. |
| `e` | `number` | length (one unit for all) | Distance from the patch to the axis of the disk. | Finite and 0 or more. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Use less extreme values.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.elementToParallelDiskOffset(1, 1, 0.5));
```

Printed:

```text
0.43798263270539584
```

- **Method:** It uses a closed form for a disk seen from a point off its axis.


### `elementToParallelAnnulusOffset`

- **In plain words:** How much of the radiation that leaves a tiny patch lands on a parallel flat ring whose axis is not through the patch?
- **Call:** `m.f64.elementToParallelAnnulusOffset(r_inner, r_outer, h, e)`. TypeScript: `elementToParallelAnnulusOffset(r_inner: Num, r_outer: Num, h: Num, e: Num): number`. Single precision: `m.f32.elementToParallelAnnulusOffset(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r_inner` | `number` | length (one unit for all) | Inner radius of the ring. | Finite and greater than 0. |
| `r_outer` | `number` | length (one unit for all) | Outer radius of the ring. | Finite and greater than r_inner. |
| `h` | `number` | length (one unit for all) | Distance from the patch to the plane of the ring. | Finite and greater than 0. |
| `e` | `number` | length (one unit for all) | Distance from the patch to the axis of the ring. | Finite and 0 or more. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Use less extreme values.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.elementToParallelAnnulusOffset(0.5, 1, 1, 0.5));
```

Printed:

```text
0.2915360232986695
```

- **Method:** It takes the difference of the offset-disk view factors of the outer and the inner radius.


### `perpendicularRectanglesOffset`

- **In plain words:** How much of the radiation that leaves one rectangle lands on a second rectangle in a plane at a right angle, when the sides are parallel but not aligned?
- **Call:** `m.f64.perpendicularRectanglesOffset(r1, r2)`. TypeScript: `perpendicularRectanglesOffset(r1: Rect, r2: Rect): number`. Single precision: `m.f32.perpendicularRectanglesOffset(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r1` | `Rect` | none | First rectangle: x0, x1, y0, y1 (the bounds of its sides). | Finite; x0 less than x1; y0 less than y1. |
| `r2` | `Rect` | none | Second rectangle: x0, x1, y0, y1. | Finite; x0 less than x1; y0 less than y1. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Use less extreme values.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.perpendicularRectanglesOffset({ x0: 0, x1: 1, y0: 0, y1: 1 }, { x0: 0, x1: 1, y0: 0, y1: 1 }));
```

Printed:

```text
0.20004377607540322
```

- **Method:** It sums a corner function over the corners of the two rectangles with alternating signs.


### `twoSurfaceExchange`

- **In plain words:** What share of the black-body heat flow is exchanged between two gray surfaces that see only each other? Use it for an oven wall and a load, or for two plates.
- **Call:** `m.f64.twoSurfaceExchange(e1, e2, a1, a2, f12)`. TypeScript: `twoSurfaceExchange(e1: Num, e2: Num, a1: Num, a2: Num, f12: Num): number`. Single precision: `m.f32.twoSurfaceExchange(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e1` | `number` | none | Emissivity of surface 1 (how well it radiates). | Finite, greater than 0, at most 1. |
| `e2` | `number` | none | Emissivity of surface 2 (how well it radiates). | Finite, greater than 0, at most 1. |
| `a1` | `number` | area (length squared) | Area of surface 1. | Finite and greater than 0. |
| `a2` | `number` | area (length squared) | Area of surface 2. | Finite and greater than 0. |
| `f12` | `number` | none | View factor from surface 1 to surface 2. | Finite, greater than 0, at most 1. |

- **Result:** `number`. The exchange factor: a number greater than 0 and at most 1, with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): `no_value` also when the view factor from surface 2 to surface 1 is above 1. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.twoSurfaceExchange(0.8, 0.6, 1, 1, 0.5));
```

Printed:

```text
0.3428571428571428
```

- **Method:** It uses the series of resistances of two gray surfaces.


### `reradiatingExchange`

- **In plain words:** What share of the black-body heat flow is exchanged between two gray surfaces when a third surface re-emits all the heat it gets? Use it for two surfaces in a furnace with an insulated wall.
- **Call:** `m.f64.reradiatingExchange(e1, e2, a1, a2, f12)`. TypeScript: `reradiatingExchange(e1: Num, e2: Num, a1: Num, a2: Num, f12: Num): number`. Single precision: `m.f32.reradiatingExchange(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e1` | `number` | none | Emissivity of surface 1 (how well it radiates). | Finite, greater than 0, at most 1. |
| `e2` | `number` | none | Emissivity of surface 2 (how well it radiates). | Finite, greater than 0, at most 1. |
| `a1` | `number` | area (length squared) | Area of surface 1. | Finite and greater than 0. |
| `a2` | `number` | area (length squared) | Area of surface 2. | Finite and greater than 0. |
| `f12` | `number` | none | View factor from surface 1 to surface 2. | Finite, greater than 0, at most 1. |

- **Result:** `number`. The exchange factor: a number greater than 0 and at most 1, with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): `no_value` also when the view factor from surface 2 to surface 1 is above 1. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.reradiatingExchange(0.8, 0.6, 1, 1, 0.5));
```

Printed:

```text
0.4444444444444444
```

- **Method:** It adds the path through the re-radiating surface to the direct path, then uses the series of resistances.


### `shieldedPlatesExchange`

- **In plain words:** What share of the black-body heat flow gets through two big parallel plates that have thin gray shields between them?
- **Call:** `m.f64.shieldedPlatesExchange(e1, e2, e_shield, shields)`. TypeScript: `shieldedPlatesExchange(e1: Num, e2: Num, e_shield: Num, shields: Num): number`. Single precision: `m.f32.shieldedPlatesExchange(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e1` | `number` | none | Emissivity of surface 1 (how well it radiates). | Finite, greater than 0, at most 1. |
| `e2` | `number` | none | Emissivity of surface 2 (how well it radiates). | Finite, greater than 0, at most 1. |
| `e_shield` | `number` | none | Emissivity of each shield. | Finite, greater than 0, at most 1. |
| `shields` | `number` (whole number) | none | Number of shields. | A whole number, 0 or more. |

- **Result:** `number`. The exchange factor: a number greater than 0 and at most 1, with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Use less extreme values.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.shieldedPlatesExchange(0.8, 0.6, 0.1, 2));
```

Printed:

```text
0.025052192066805846
```

- **Method:** It uses the series of resistances of two plates and n equal shields.


### `grayEnclosureHeatFlows`

- **In plain words:** What is the net heat flow out of each surface of a closed space whose walls are gray, when you know the view factors, the areas, the emissivities and the black-body emissive powers?
- **Call:** `m.f64.grayEnclosureHeatFlows(n, f, area, emissivity, eb)`. TypeScript: `grayEnclosureHeatFlows(n: Num, f: List, area: List, emissivity: List, eb: List): Result`. Single precision: `m.f32.grayEnclosureHeatFlows(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `number` (whole number) | none | Number of surfaces. | 1 or more. |
| `f` | `List` | none | The n by n matrix of view factors, row by row (n*n values). | Each value finite, 0 to 1; each row sums to 1 within 2^-10. |
| `area` | `List` | none | The n areas. | Finite and greater than 0. |
| `emissivity` | `List` | none | The n emissivities. | Finite, greater than 0, at most 1. |
| `eb` | `List` | none | The n black-body emissive powers (power for each area). | Finite and 0 or more. |

- **Result:** A frozen array of n numbers (`number[]`): the net heat flow out of each surface, in area unit times the unit of `eb`. A positive value means the surface loses heat.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): `no_value` also when a pivot is zero. Change the arguments so that the result can be found.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.grayEnclosureHeatFlows(2, [0, 1, 1, 0], [1, 1], [0.8, 0.8], [5.67, 0.567]).join(' '));
```

Printed:

```text
3.402000000000001 -3.402000000000001
```

- **Method:** It solves the radiosity equations by Gaussian elimination with partial pivoting.


### `sphereToParallelRectangleOffset`

- **In plain words:** How much of the radiation that leaves a ball lands on a parallel rectangle that is not under the ball? Use it for a ball-shaped source and a plate to one side.
- **Call:** `m.f64.sphereToParallelRectangleOffset(x0, x1, y0, y1, h)`. TypeScript: `sphereToParallelRectangleOffset(x0: Num, x1: Num, y0: Num, y1: Num, h: Num): number`. Single precision: `m.f32.sphereToParallelRectangleOffset(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x0` | `number` | length (one unit for all) | Lower x bound of the rectangle. | Finite; less than x1. |
| `x1` | `number` | length (one unit for all) | Upper x bound of the rectangle. | Finite. |
| `y0` | `number` | length (one unit for all) | Lower y bound of the rectangle. | Finite; less than y1. |
| `y1` | `number` | length (one unit for all) | Upper y bound of the rectangle. | Finite. |
| `h` | `number` | length (one unit for all) | Distance from the centre of the ball to the plane of the rectangle. | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Use less extreme values.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.sphereToParallelRectangleOffset(0, 1, 0, 1, 1));
```

Printed:

```text
0.04166666666666667
```

- **Method:** It uses the solid-angle corner form of the rectangle, summed over the four corners.


### `sphereToCoaxialAnnulus`

- **In plain words:** How much of the radiation that leaves a ball lands on a flat ring on the same axis?
- **Call:** `m.f64.sphereToCoaxialAnnulus(r_inner, r_outer, h)`. TypeScript: `sphereToCoaxialAnnulus(r_inner: Num, r_outer: Num, h: Num): number`. Single precision: `m.f32.sphereToCoaxialAnnulus(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r_inner` | `number` | length (one unit for all) | Inner radius of the ring. | Finite and 0 or more. |
| `r_outer` | `number` | length (one unit for all) | Outer radius of the ring. | Finite and greater than r_inner. |
| `h` | `number` | length (one unit for all) | Distance from the centre of the ball to the plane of the ring. | Finite and greater than 0. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Use less extreme values.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.sphereToCoaxialAnnulus(0.5, 1, 1));
```

Printed:

```text
0.09366020490668417
```

- **Method:** It uses the closed form of the solid angle of a ring.


### `sphereToTriangle`

- **In plain words:** How much of the radiation that leaves a ball lands on a flat triangle? The ball has its centre at the origin, and the triangle must not cut the ball.
- **Call:** `m.f64.sphereToTriangle(p0, p1, p2)`. TypeScript: `sphereToTriangle(p0: List, p1: List, p2: List): number`. Single precision: `m.f32.sphereToTriangle(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p0` | `List` of 3 numbers | none | Corner 0 of the triangle: x, y, z. | Three finite numbers. |
| `p1` | `List` of 3 numbers | none | Corner 1 of the triangle: x, y, z. | Three finite numbers. |
| `p2` | `List` of 3 numbers | none | Corner 2 of the triangle: x, y, z. | Three finite numbers. The three corners must not be on one line. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Use less extreme values.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.sphereToTriangle([2, 0, 0], [2, 1, 0], [2, 0, 1]));
```

Printed:

```text
0.008860236400615005
```

- **Method:** It uses the solid angle of a triangle (the formula of Van Oosterom and Strackee).


### `parallelCylindersUnequal`

- **In plain words:** How much of the radiation that leaves one long round rod lands on a second parallel rod that has another radius?
- **Call:** `m.f64.parallelCylindersUnequal(r1, r2, d)`. TypeScript: `parallelCylindersUnequal(r1: Num, r2: Num, d: Num): number`. Single precision: `m.f32.parallelCylindersUnequal(...)` takes the same arguments. It rounds each argument to `f32` before the call and gives the `f32` result as a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r1` | `number` | length (one unit for all) | Radius of rod 1. | Finite and greater than 0. |
| `r2` | `number` | length (one unit for all) | Radius of rod 2. | Finite and greater than 0. |
| `d` | `number` | length (one unit for all) | Distance between the two axes. | Finite and at least r1 + r2. |

- **Result:** `number`. The view factor: a number from 0 to 1 with no unit.
- **Errors:**

- `invalid_input` (status 1): an argument is not a finite number, or it is outside its limits. `input` names the first bad argument. Correct that argument.
- `no_value` (status 2): the arguments are valid, but the result is not a finite number. Use less extreme values.
- `bad_call` (status 100): you gave the wrong number of arguments. Give the arguments of the table.

- **Example:**

```js
console.log(m.f64.parallelCylindersUnequal(1, 2, 5));
```

Printed:

```text
0.13212500975811795
```

- **Method:** It uses the crossed-strings method with belts around the two rods.


## Errors

A call that fails throws `ViewfactorError`. It extends `Error`.
It has the members `status`, `code`, `input`, `reason` and `detail` (the record of the last failed call, or `undefined`).
`input` is the name of the argument that is wrong. `reason` is a short text.
`STATUS` is an object of the status numbers.

| `code` | `status` | When it is thrown |
| --- | --- | --- |
| `invalid_input` | 1 (the status can carry the argument position in the upper bits) | An argument is not finite or is outside its limits. |
| `no_value` | 2 | The arguments are valid, but the result is not a finite number. |
| `null_pointer` | 3 | A required pointer in the module was null. |
| `panic` | 4 | The module caught an internal panic. |
| `unknown_error` | 5 | The module gave an error that the wrapper does not know. |
| `bad_call` | 100 | Wrong argument count or unknown function name. |

A panic in the module that it does not catch is a `WebAssembly.RuntimeError`, not a `ViewfactorError`.

## Number types

Plain functions use JavaScript `number` values. The `f64` namespace uses double precision;
`f32` uses single precision. The ending `F32` selects single precision from either namespace.
It rounds each real input with `Math.fround` and returns a single precision result. A finite
input above the single precision range raises `ViewfactorError`.

```js
vf.f64.concentricSpheres(1, 2);                  // 0.25
vf.f64.concentricSpheresF32(1, 2);               // 0.25
vf.f64.concentricSpheresRatio(1n, 2n);           // 0.25
vf.f64.concentricSpheresRatio({ num: 1n, den: 2n }, 2n); // 0.0625
```

`Ratio` takes a `bigint` or `{ num, den }` with bigint parts for each real input. You can mix
the two forms. Each integer part must fit a signed 64-bit integer. The denominator must be
nonzero. A bigint that double precision cannot hold exactly, such as `9007199254740993n`,
raises `ViewfactorError`. A ratio is rounded once to double precision before the geometry
call. All ratio results in the current index are rounded `number` values; none is an exact
ratio result. The count `shields` remains a number. Lists and rectangle bounds keep their
present shape and accept the same number type as their scalar form. Conversion uses host
memory and adds no allocation in the core library.

`gray_enclosure_heat_flows` has no named F32 or Ratio form: its output-buffer form is absent
from the number-form index. Its existing `f32` namespace call is still available.
`perpendicular_rectangles_offset`, `sphere_to_triangle`, and `polygon_view_factor` have no
Ratio form: the index excludes their structure and workspace inputs. They have F32 forms.
`batch_kernel`, `force_scalar_kernel`, `concentric_spheres_batch`, `reciprocity_batch`,
`two_surface_exchange_batch`, and `polygon_work_len` have no named forms here: these are
core buffer or workspace helpers without a public JavaScript binding.

## Accuracy

Each result was compared with two checks that do not use this library: a calculation with 70 digits (mpmath) and, for seven functions, a numeric integral (scipy). All 26 base functions were compared, for `f32` and `f64`, in 2126 test rows (answers and error cases). The largest error found was 1.831 times `eps * scale`, where `eps` is the rounding unit of the number type and `scale` allows for lost digits when numbers nearly cancel. The allowed error is 16 times `eps * scale`. The report is [docs/validation-report.json](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/validation-report.json). These checks are for the Rust functions. The JavaScript numbers are the same as the Rust numbers (checked bit for bit by a replay test).

## Numbers with an uncertainty

Plain calls do not change: the same arguments, the same return type, the same result bits and the
same error messages. This section is only for readers who want to carry a standard deviation.

To change a plain call into an uncertain call, replace a number with a record `{ value, stdDev }`.
You can mix records and plain numbers; a plain number counts as exact (`stdDev` 0). The record has
the unit of its number; for a temperature, `stdDev` is a difference.

```js
// Plain call: a number.
const f = f64.parallelRectangles(1, 2, 3);
// Uncertain call: the same call, with a record for each measured number.
const g = f64.parallelRectangles({ value: 1, stdDev: 0.01 }, 2, { value: 3, stdDev: 0.03 });
// g.value is the same number as f. g.stdDev is the standard deviation of the result.
// g.gradient has one partial derivative for each input, in the order of the plain call.
```

The inputs count as independent. If two inputs are not independent, use the gradient `g.gradient`
and calculate the variance yourself: the sum over `i` and `j` of
`gradient[i] * gradient[j] * stdDev[i] * stdDev[j] * r[i][j]`, where `r` is your correlation matrix
(the identity matrix when the inputs are independent).

The result has these fields: `value`, `stdDev`, `gradient`, `warnings` (an array) and `unavailable`
(an object that maps the name of an unavailable output to the reason). When a value plus or minus 2
standard deviations leaves the range of an input, the result is complete and `warnings` holds
`near_limit: <input>`; the function also calls `console.warn`. A `stdDev` that is negative,
infinite or NaN throws an error that names `std_dev`. An output that has no correct standard
deviation throws an error with the reason, because every function has one output. An `Uncertain`
object of another library is refused, because its correlations would be lost.

The [guide for numbers with an uncertainty](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the same example in each language.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-viewfactor/blob/main/CHANGELOG.md).

- **Unreleased:** no change for users after the last release.
- The npm package `@ricemath/viewfactor` gives all 45 functions for `f64` and `f32` numbers. It uses a WebAssembly module.


## Help

To ask a question or report a fault, open an issue: [issues page](https://github.com/ricemath/ricemath-viewfactor/issues).


Not in this language: concentric_spheres_batch, reciprocity_batch, two_surface_exchange_batch, batch_kernel

The batch functions are in the Rust library only.

## Technical notes

- The wrapper (`viewfactor.js`) computes nothing. Every number comes from the packaged .wasm file.
- The module ABI, the wrapper rules and the build are in [docs/wasm.md](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/wasm.md).
- The types are in `viewfactor.d.ts`, next to `viewfactor.js`.
- The package is built by `wasm/build-npm.sh` from the Rust crate. The built .wasm file is not stored in git.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
