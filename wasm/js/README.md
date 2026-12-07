# @ricemath/viewfactor

Radiation view factors in JavaScript. The package holds the ricemath-viewfactor WebAssembly module
(`viewfactor.wasm`, plain C ABI, no import) and a small wrapper. The wrapper computes nothing: every
number comes from the module.

## Install

```sh
npm install @ricemath/viewfactor
```

Node 22 or later. In a browser, `load()` fetches `viewfactor.wasm` next to `viewfactor.js`.

## Example (Node)

```js
import { load, ViewfactorError } from '@ricemath/viewfactor';

const m = await load(); // loads the packaged viewfactor.wasm
console.log(`version ${m.version}`);
console.log(m.f64.parallelRectangles(1, 2, 3));
try {
  m.f64.coaxialDisks(-1, 2, 1.5);
} catch (e) {
  if (e instanceof ViewfactorError) console.log(e.code, e.input);
}
```

`load(bytes)` with the bytes or a compiled `WebAssembly.Module` also works.

## Documentation

The functions, the status codes and the module ABI are in
[docs/wasm.md](https://github.com/ricemath/ricemath-viewfactor-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
