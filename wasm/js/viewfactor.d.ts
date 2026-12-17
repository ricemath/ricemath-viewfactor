// Declarations of wasm/js/viewfactor.js (hand-written).

export type Num = number;
/** A list of numbers (an array or a typed array). */
export type List = ArrayLike<number>;
/** A rectangle: x0, x1, y0, y1. */
export type Rect = { x0: number; x1: number; y0: number; y1: number } | List;
/** A result: one number, or a frozen list of numbers. */
export type Result = number | readonly number[];

export const STATUS: Readonly<{
  OK: 0;
  INVALID_INPUT: 1;
  NO_VALUE: 2;
  NULL_POINTER: 3;
  PANIC: 4;
  UNKNOWN_ERROR: 5;
  BAD_CALL: 100;
}>;

/** The detail record of the last failed call (field names of the Rust struct). */
export interface ErrorDetail {
  readonly code: number;
  readonly set: number;
  readonly expected: number | bigint;
  readonly found: number | bigint;
  readonly index: number | bigint;
  readonly expected_value: number;
  readonly found_value: number;
  readonly field: string;
  readonly reason: string;
  readonly status: number;
}

export class ViewfactorError extends Error {
  constructor(status: number, code: string, input: string, reason: string, detail?: ErrorDetail);
  readonly status: number;
  readonly code: string;
  readonly input: string;
  readonly reason: string;
  readonly detail?: ErrorDetail;
}

export interface Functions {
  call(name: string, args?: List): Result;
  reciprocity(f12: Num, a1: Num, a2: Num): number;
  parallelRectangles(a: Num, b: Num, c: Num): number;
  perpendicularRectangles(w: Num, h: Num, l: Num): number;
  coaxialDisks(r1: Num, r2: Num, h: Num): number;
  diskToCoaxialAnnulus(r1: Num, r_inner: Num, r_outer: Num, h: Num): number;
  cylinderEndToEnd(r: Num, h: Num): number;
  cylinderEndToSide(r: Num, h: Num): number;
  cylinderSideToEnd(r: Num, h: Num): number;
  cylinderSideToSelf(r: Num, h: Num): number;
  sphereToCoaxialDisk(r: Num, h: Num): number;
  sphereToRectangleCorner(a: Num, b: Num, h: Num): number;
  concentricSpheres(r_inner: Num, r_outer: Num): number;
  crossedStrings(crossed: Num, uncrossed: Num, w1: Num): number;
  parallelStrips(w: Num, h: Num): number;
  stripsCommonEdge(w1: Num, w2: Num, angle: Num): number;
  parallelStripsOffset(w1: Num, w2: Num, s: Num, h: Num): number;
  parallelCylinders(r: Num, d: Num): number;
  concentricCylinders(r_inner: Num, r_outer: Num): number;
  planeToTubeRow(d: Num, s: Num): number;
  stripToCylinder(r: Num, b1: Num, b2: Num, c: Num): number;
  elementToParallelRectangle(a: Num, b: Num, c: Num): number;
  elementToPerpendicularRectangle(a: Num, b: Num, c: Num): number;
  elementToCoaxialDisk(r: Num, h: Num): number;
  elementToSphere(r: Num, d: Num): number;
  parallelRectanglesOffset(r1: Rect, r2: Rect, z: Num): number;
  summationRemainder(known: List): number;
  coaxialCylindersOuterToInner(r_inner: Num, r_outer: Num, l: Num): number;
  coaxialCylindersInnerToOuter(r_inner: Num, r_outer: Num, l: Num): number;
  coaxialCylindersOuterToSelf(r_inner: Num, r_outer: Num, l: Num): number;
  coaxialCylindersOuterToEnd(r_inner: Num, r_outer: Num, l: Num): number;
  annulusToCoaxialDisk(r_inner: Num, r_outer: Num, r2: Num, h: Num): number;
  annulusToCoaxialAnnulus(r1_inner: Num, r1_outer: Num, r2_inner: Num, r2_outer: Num, h: Num): number;
  elementToParallelRectangleOffset(x0: Num, x1: Num, y0: Num, y1: Num, c: Num): number;
  elementToPerpendicularRectangleOffset(d: Num, y0: Num, y1: Num, z0: Num, z1: Num): number;
  elementToParallelDiskOffset(r: Num, h: Num, e: Num): number;
  elementToParallelAnnulusOffset(r_inner: Num, r_outer: Num, h: Num, e: Num): number;
  perpendicularRectanglesOffset(r1: Rect, r2: Rect): number;
  twoSurfaceExchange(e1: Num, e2: Num, a1: Num, a2: Num, f12: Num): number;
  reradiatingExchange(e1: Num, e2: Num, a1: Num, a2: Num, f12: Num): number;
  shieldedPlatesExchange(e1: Num, e2: Num, e_shield: Num, shields: Num): number;
  grayEnclosureHeatFlows(n: Num, f: List, area: List, emissivity: List, eb: List): Result;
  sphereToParallelRectangleOffset(x0: Num, x1: Num, y0: Num, y1: Num, h: Num): number;
  sphereToCoaxialAnnulus(r_inner: Num, r_outer: Num, h: Num): number;
  sphereToTriangle(p0: List, p1: List, p2: List): number;
  parallelCylindersUnequal(r1: Num, r2: Num, d: Num): number;
  coneLateralToBase(half_angle: Num): number;
  coneLateralToLateral(half_angle: Num): number;
  frustumEndToLateral(r_end: Num, r_other: Num, h: Num): number;
  frustumLateralToEnd(r_end: Num, r_other: Num, h: Num): number;
  frustumLateralToLateral(r1: Num, r2: Num, h: Num): number;
}

export interface Module {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Functions;
  readonly f32: Functions;
}

/** Loads the module. With no argument, loads viewfactor.wasm packaged next to viewfactor.js. */
export function load(source?:ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Module>;
