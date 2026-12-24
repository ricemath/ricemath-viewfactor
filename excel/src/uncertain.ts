import { call, deviation, engine, uncertainRow } from "./engine.ts";
import type { Cells } from "./engine.ts";
import { uncertainTable } from "./uncertain_table.ts";

type Range = number[][];
type Row = Parameters<typeof uncertainRow>[0];
type Method = (...args: unknown[]) => Row;
type Custom = (...args: never[]) => Cells;

/** Custom functions with the suffix _U: inputs, then one standard deviation for each input. */
export function uncertainFunctions(): Record<string, Custom> {
  const result: Record<string, Custom> = {};
  for (const [id, method, kinds] of uncertainTable) {
    const count = kinds.length;
    result[id] = (...args: unknown[]): Cells => {
      const devs = args.slice(count);
      let next = 0;
      const items = Array.from(kinds, (kind, i) => {
        if (kind === "c") return args[i];
        const sd = devs[next++];
        if (kind === "m") return { value: args[i], stdDev: deviation(sd as number) };
        const flat = (sd as Range | undefined)?.flat() ?? [];
        return (args[i] as Range).flat().map((value, k) => ({ value, stdDev: deviation(flat[k]) }));
      });
      const f64 = engine().f64 as unknown as Record<string, Method>;
      const fn = f64[method];
      if (!fn) throw new Error(`Unknown wrapper method ${method}`);
      return call(() => uncertainRow(fn(...items)));
    };
  }
  return result;
}
