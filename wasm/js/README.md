# @ricemath/viewfactor

This package calculates radiation view factors and related heat exchange values in JavaScript.
It holds the ricemath-viewfactor WebAssembly module (`viewfactor.wasm`) and a small wrapper.
The wrapper computes nothing. Every number comes from the packaged .wasm file.

## Install

```sh
npm install @ricemath/viewfactor
```

Use Node 22 or later. The package is an ES module only. Use `import`, not `require`.

## Example (Node)

```js
import { load, ViewfactorError } from '@ricemath/viewfactor';

const m = await load(); // loads the packaged viewfactor.wasm
console.log(m.f64.parallelRectangles(1, 2, 3)); // 0.06033138536995367
console.log(m.f64.coaxialDisks(1, 1, 1)); // 0.38196601125010515
console.log(m.f64.concentricSpheres(1, 2)); // 0.25
try {
  m.f64.coaxialDisks(-1, 2, 1.5);
} catch (e) {
  if (e instanceof ViewfactorError) console.log(e.code, e.input); // invalid_input r1
}
```

## Example (browser)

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
Each of `f64` and `f32` has the members below. The member name is the function name in camelCase.
The `f32` object rounds each argument to f32 before the call.

| Member | Meaning |
| --- | --- |
| `call(name, args)` | Call a function by its snake_case name with a list of numbers. |
| `reciprocity` | Reciprocity relation between two view factors and two areas. |
| `parallelRectangles`, `perpendicularRectangles`, `parallelRectanglesOffset`, `perpendicularRectanglesOffset` | Rectangle to rectangle. |
| `coaxialDisks`, `diskToCoaxialAnnulus`, `annulusToCoaxialDisk`, `annulusToCoaxialAnnulus` | Disks and annuli on one axis. |
| `cylinderEndToEnd`, `cylinderEndToSide`, `cylinderSideToEnd`, `cylinderSideToSelf` | Cylinder surfaces. |
| `coaxialCylindersOuterToInner`, `coaxialCylindersInnerToOuter`, `coaxialCylindersOuterToSelf`, `coaxialCylindersOuterToEnd`, `concentricCylinders` | Coaxial cylinders. |
| `sphereToCoaxialDisk`, `sphereToCoaxialAnnulus`, `sphereToRectangleCorner`, `sphereToParallelRectangleOffset`, `sphereToTriangle`, `concentricSpheres` | Spheres. |
| `crossedStrings`, `parallelStrips`, `stripsCommonEdge`, `parallelStripsOffset` | Two-dimensional strips. |
| `parallelCylinders`, `parallelCylindersUnequal`, `planeToTubeRow`, `stripToCylinder` | Cylinders, tubes and strips. |
| `elementToParallelRectangle`, `elementToPerpendicularRectangle`, `elementToParallelRectangleOffset`, `elementToPerpendicularRectangleOffset` | Small element to rectangle. |
| `elementToCoaxialDisk`, `elementToParallelDiskOffset`, `elementToParallelAnnulusOffset`, `elementToSphere` | Small element to disk, annulus or sphere. |
| `summationRemainder` | The view factor that is left when the other factors of a surface are known. |
| `twoSurfaceExchange`, `reradiatingExchange`, `shieldedPlatesExchange` | Gray surface exchange factors. |
| `grayEnclosureHeatFlows` | Heat flow of each surface of a gray enclosure. It returns a frozen array. |

The full list with the arguments of each function is in `viewfactor.d.ts` and in docs/wasm.md.

## Errors

A call that fails throws `ViewfactorError`. It extends `Error`.
It has the members `status`, `code`, `input`, `reason` and `detail`.
`STATUS` is an object of the status numbers.

| `code` | `status` |
| --- | --- |
| `invalid_input` | 1 (the status can carry the argument position in the upper bits) |
| `no_value` | 2 |
| `null_pointer` | 3 |
| `panic` | 4 |
| `unknown_error` | 5 |
| `bad_call` | 100 (wrong argument count or unknown function name) |

`input` is the name of the argument that is wrong. `reason` is a short text.
A panic in the module is a `WebAssembly.RuntimeError`, not a `ViewfactorError`.

## Numbers and accuracy

All arguments and results are JavaScript numbers (f64). The `f32` object rounds each argument to f32.
Its result is the f32 value as a number.
An array argument is flattened in order. A list is at most 16777216 values.
Use one instance for each thread.
The values of the functions are the values of the Rust library, checked against recorded results.

## Documentation

The functions, the status codes and the module ABI are in
[docs/wasm.md](https://github.com/ricemath/ricemath-viewfactor/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
