import { call, deviation, engine, uncertainRow } from "./engine.ts";
import type { Cells } from "./engine.ts";
import { uncertainTable } from "./uncertain_table.ts";

type Range = number[][];
type Method = (...args: unknown[]) => Parameters<typeof uncertainRow>[0];

/** Custom functions with the suffix _U: inputs, then one standard deviation for each input. */
export function uncertainFunctions(): Record<string, (...args: never[]) => Cells> {
  const result: Record<string, (...args: never[]) => Cells> = {};
  for (const [id, method, kinds] of uncertainTable) {
    const count = kinds.length;
    result[id] = (...args: unknown[]): Cells => {
      const devs = args.slice(count);
      let next = 0;
      const items = [...kinds].map((kind, i) => {
        if (kind === "c") return args[i];
        const sd = devs[next++];
        if (kind === "m") return { value: args[i], stdDev: deviation(sd as number) };
        const flat = (sd as Range | undefined)?.flat() ?? [];
        return (args[i] as Range).flat().map((value, k) => ({ value, stdDev: deviation(flat[k]) }));
      });
      const f64 = engine().f64 as unknown as Record<string, Method>;
      return call(() => uncertainRow((f64[method] as Method)(...items)));
    };
  }
  return result as Record<string, (...args: never[]) => Cells>;
}
