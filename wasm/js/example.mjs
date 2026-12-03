// Example of docs/wasm.md. Usage: node wasm/js/example.mjs <module.wasm>
// Every number printed here comes from the module.
import { readFile } from 'node:fs/promises';
import { load, ViewfactorError } from './viewfactor.js';

const m = await load(await readFile(process.argv[2]));
const { f64 } = m;
console.log(`version ${m.version}`);
console.log(`parallelRectangles(1, 2, 3) = ${f64.parallelRectangles(1, 2, 3)}`);
console.log(`coaxialDisks(1, 1, 1) = ${f64.coaxialDisks(1, 1, 1)}`);
console.log(`cylinderEndToSide(1, 2) = ${f64.cylinderEndToSide(1, 2)}`);
console.log(`concentricSpheres(1, 2) = ${f64.concentricSpheres(1, 2)}`);
console.log(`parallelStrips(1, 1) = ${f64.parallelStrips(1, 1)}`);
try {
  f64.coaxialDisks(-1, 2, 1.5);
} catch (e) {
  if (!(e instanceof ViewfactorError)) throw e;
  console.log(`error status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
