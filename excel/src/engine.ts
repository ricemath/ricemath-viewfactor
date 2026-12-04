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
