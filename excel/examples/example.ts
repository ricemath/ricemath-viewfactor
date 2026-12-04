import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/viewfactor.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

/** Run worksheet formulas through the same double-precision bindings as Excel. */
export async function example(modulePath: string): Promise<string> {
  setEngine(await load(await readFile(modulePath)));
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  const rows: [string, () => number][] = [
    [
      "=VIEWFACTOR.PARALLEL_RECTANGLES(1,2,3)",
      (): number => functions.parallel_rectangles(1, 2, 3),
    ],
    ["=VIEWFACTOR.COAXIAL_DISKS(1,1,1)", (): number => functions.coaxial_disks(1, 1, 1)],
    ["=VIEWFACTOR.CYLINDER_END_TO_SIDE(1,2)", (): number => functions.cylinder_end_to_side(1, 2)],
    ["=VIEWFACTOR.CONCENTRIC_SPHERES(1,2)", (): number => functions.concentric_spheres(1, 2)],
    ["=VIEWFACTOR.PARALLEL_STRIPS(1,1)", (): number => functions.parallel_strips(1, 1)],
    ["=VIEWFACTOR.CYLINDER_END_TO_END(0,1)", (): number => functions.cylinder_end_to_end(0, 1)],
    [
      "=VIEWFACTOR.SHIELDED_PLATES_EXCHANGE(1,1,1,0.5)",
      (): number => functions.shielded_plates_exchange(1, 1, 1, 0.5),
    ],
  ];
  return (
    [
      "Formula | Value / hover message",
      ...rows.map(([formula, calculate]): string => {
        try {
          return `${formula} | ${calculate().toPrecision(12)}`;
        } catch (error) {
          if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
          return `${formula} | ${error.message}`;
        }
      }),
    ].join("\n") + "\n"
  );
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const modulePath = process.argv[2];
  if (!modulePath) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
  process.stdout.write(await example(modulePath));
}
