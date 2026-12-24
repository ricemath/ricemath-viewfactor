import { STATUS, ViewfactorError } from "../../wasm/js/viewfactor.js";
import type { Module } from "../../wasm/js/viewfactor.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;

let currentEngine: Module | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

/** Set the loaded WebAssembly wrapper for custom function calls. */
export function setEngine(value: Module): void {
  currentEngine = value;
}

/** Return the initialized wrapper. */
export function engine(): Module {
  if (!currentEngine) throw new Error("Viewfactor engine has not been initialized");
  return currentEngine;
}

/** Set the adapter that constructs Excel custom function errors. */
export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

/** Map wrapper failures to Excel errors; preserve unrelated exceptions. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (!(error instanceof ViewfactorError)) throw error;
    const code =
      error.code === "invalid_input" ||
      error.code === "no_value" ||
      error.status === STATUS.INVALID_INPUT ||
      error.status === STATUS.NO_VALUE
        ? "#NUM!"
        : "#VALUE!";
    throw errorFactory(code, error.message);
  }
}

/** A result block of custom function cells. */
export type Cells = (number | string | Error)[][];

/** A standard deviation cell: an empty cell counts as 0. */
export function deviation(value: number | string | null | undefined): number {
  return value === null || value === undefined || value === "" ? 0 : Number(value);
}

/** Pair a range of values with a range of standard deviations, row by row. */
export function measuredList(
  values: number[][],
  deviations: number[][],
): { value: number; stdDev: number }[] {
  const flat = deviations.flat();
  return values.flat().map((value, i) => ({ value, stdDev: deviation(flat[i]) }));
}

/** The row value, std_dev, note of an uncertain result; unavailable gives #N/A and the reason. */
export function uncertainRow(r: {
  value: number;
  stdDev: number;
  warnings: readonly string[];
  unavailable: Readonly<Record<string, string>>;
}): Cells {
  const reasons = Object.entries(r.unavailable);
  if (reasons.length > 0) {
    const reason = reasons.map(([name, why]) => `${name}: ${why}`).join("; ");
    return [[errorFactory("#N/A", reason), errorFactory("#N/A", reason), reason]];
  }
  return [[r.value, r.stdDev, r.warnings.join("; ")]];
}
