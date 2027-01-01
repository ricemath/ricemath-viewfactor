// Declarations of wasm/js/viewfactor.js; number forms are generated separately.
import type { NumberForms } from "./number-forms.js";
export type { Ratio, RatioInput, RatioList, RatioRect } from "./number-forms.js";

export type Num = number;
/** A list of numbers (an array or a typed array). */
export type List = ArrayLike<number>;
/** A rectangle: x0, x1, y0, y1. */
export type Rect = { x0: number; x1: number; y0: number; y1: number } | List;
/** A result: one number, or a frozen list of numbers. */
export type Result = number | readonly number[];

/** A measured number: a value and its standard deviation, in the unit of the value. */
export interface Measured { value: number; stdDev: number }
/** A rectangle whose bounds are numbers or measured numbers. */
export type RectU =
  | { x0: Num | Measured; x1: Num | Measured; y0: Num | Measured; y1: Num | Measured }
  | ReadonlyArray<Num | Measured>;
/** The result of a call with at least one measured input. The inputs count as independent. */
export interface Uncertain {
  readonly value: number;
  readonly stdDev: number;
  /** The partial derivatives of the value, one for each input, in the order of the plain call. */
  readonly gradient: readonly number[];
  /** Warnings such as `near_limit: r`; the result is complete. */
  readonly warnings: readonly string[];
  /** Maps the name of an unavailable output to the reason. */
  readonly unavailable: Readonly<Record<string, string>>;
}

export const STATUS: Readonly<{
  OK: 0;
  INVALID_INPUT: 1;
  NO_VALUE: 2;
  NULL_POINTER: 3;
  PANIC: 4;
  UNKNOWN_ERROR: 5;
  BAD_CALL: 100;
  BAD_STD_DEV: 101;
  UNAVAILABLE: 102;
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

export interface Functions extends NumberForms {
  call(name: string, args?: List): Result;
  reciprocity(f12: Num, a1: Num, a2: Num): number;
  reciprocity(f12: Num | Measured, a1: Num | Measured, a2: Num | Measured): Uncertain;
  parallelRectangles(a: Num, b: Num, c: Num): number;
  parallelRectangles(a: Num | Measured, b: Num | Measured, c: Num | Measured): Uncertain;
  perpendicularRectangles(w: Num, h: Num, l: Num): number;
  perpendicularRectangles(w: Num | Measured, h: Num | Measured, l: Num | Measured): Uncertain;
  coaxialDisks(r1: Num, r2: Num, h: Num): number;
  coaxialDisks(r1: Num | Measured, r2: Num | Measured, h: Num | Measured): Uncertain;
  diskToCoaxialAnnulus(r1: Num, r_inner: Num, r_outer: Num, h: Num): number;
  diskToCoaxialAnnulus(r1: Num | Measured, r_inner: Num | Measured, r_outer: Num | Measured, h: Num | Measured): Uncertain;
  cylinderEndToEnd(r: Num, h: Num): number;
  cylinderEndToEnd(r: Num | Measured, h: Num | Measured): Uncertain;
  cylinderEndToSide(r: Num, h: Num): number;
  cylinderEndToSide(r: Num | Measured, h: Num | Measured): Uncertain;
  cylinderSideToEnd(r: Num, h: Num): number;
  cylinderSideToEnd(r: Num | Measured, h: Num | Measured): Uncertain;
  cylinderSideToSelf(r: Num, h: Num): number;
  cylinderSideToSelf(r: Num | Measured, h: Num | Measured): Uncertain;
  sphereToCoaxialDisk(r: Num, h: Num): number;
  sphereToCoaxialDisk(r: Num | Measured, h: Num | Measured): Uncertain;
  sphereToRectangleCorner(a: Num, b: Num, h: Num): number;
  sphereToRectangleCorner(a: Num | Measured, b: Num | Measured, h: Num | Measured): Uncertain;
  concentricSpheres(r_inner: Num, r_outer: Num): number;
  concentricSpheres(r_inner: Num | Measured, r_outer: Num | Measured): Uncertain;
  crossedStrings(crossed: Num, uncrossed: Num, w1: Num): number;
  crossedStrings(crossed: Num | Measured, uncrossed: Num | Measured, w1: Num | Measured): Uncertain;
  parallelStrips(w: Num, h: Num): number;
  parallelStrips(w: Num | Measured, h: Num | Measured): Uncertain;
  stripsCommonEdge(w1: Num, w2: Num, angle: Num): number;
  stripsCommonEdge(w1: Num | Measured, w2: Num | Measured, angle: Num | Measured): Uncertain;
  parallelStripsOffset(w1: Num, w2: Num, s: Num, h: Num): number;
  parallelStripsOffset(w1: Num | Measured, w2: Num | Measured, s: Num | Measured, h: Num | Measured): Uncertain;
  parallelCylinders(r: Num, d: Num): number;
  parallelCylinders(r: Num | Measured, d: Num | Measured): Uncertain;
  concentricCylinders(r_inner: Num, r_outer: Num): number;
  concentricCylinders(r_inner: Num | Measured, r_outer: Num | Measured): Uncertain;
  planeToTubeRow(d: Num, s: Num): number;
  planeToTubeRow(d: Num | Measured, s: Num | Measured): Uncertain;
  stripToCylinder(r: Num, b1: Num, b2: Num, c: Num): number;
  stripToCylinder(r: Num | Measured, b1: Num | Measured, b2: Num | Measured, c: Num | Measured): Uncertain;
  elementToParallelRectangle(a: Num, b: Num, c: Num): number;
  elementToParallelRectangle(a: Num | Measured, b: Num | Measured, c: Num | Measured): Uncertain;
  elementToPerpendicularRectangle(a: Num, b: Num, c: Num): number;
  elementToPerpendicularRectangle(a: Num | Measured, b: Num | Measured, c: Num | Measured): Uncertain;
  elementToCoaxialDisk(r: Num, h: Num): number;
  elementToCoaxialDisk(r: Num | Measured, h: Num | Measured): Uncertain;
  elementToSphere(r: Num, d: Num): number;
  elementToSphere(r: Num | Measured, d: Num | Measured): Uncertain;
  parallelRectanglesOffset(r1: Rect, r2: Rect, z: Num): number;
  parallelRectanglesOffset(r1: RectU, r2: RectU, z: Num | Measured): Uncertain;
  summationRemainder(known: List): number;
  coaxialCylindersOuterToInner(r_inner: Num, r_outer: Num, l: Num): number;
  coaxialCylindersOuterToInner(r_inner: Num | Measured, r_outer: Num | Measured, l: Num | Measured): Uncertain;
  coaxialCylindersInnerToOuter(r_inner: Num, r_outer: Num, l: Num): number;
  coaxialCylindersInnerToOuter(r_inner: Num | Measured, r_outer: Num | Measured, l: Num | Measured): Uncertain;
  coaxialCylindersOuterToSelf(r_inner: Num, r_outer: Num, l: Num): number;
  coaxialCylindersOuterToSelf(r_inner: Num | Measured, r_outer: Num | Measured, l: Num | Measured): Uncertain;
  coaxialCylindersOuterToEnd(r_inner: Num, r_outer: Num, l: Num): number;
  coaxialCylindersOuterToEnd(r_inner: Num | Measured, r_outer: Num | Measured, l: Num | Measured): Uncertain;
  annulusToCoaxialDisk(r_inner: Num, r_outer: Num, r2: Num, h: Num): number;
  annulusToCoaxialDisk(r_inner: Num | Measured, r_outer: Num | Measured, r2: Num | Measured, h: Num | Measured): Uncertain;
  annulusToCoaxialAnnulus(r1_inner: Num, r1_outer: Num, r2_inner: Num, r2_outer: Num, h: Num): number;
  annulusToCoaxialAnnulus(r1_inner: Num | Measured, r1_outer: Num | Measured, r2_inner: Num | Measured, r2_outer: Num | Measured, h: Num | Measured): Uncertain;
  elementToParallelRectangleOffset(x0: Num, x1: Num, y0: Num, y1: Num, c: Num): number;
  elementToParallelRectangleOffset(x0: Num | Measured, x1: Num | Measured, y0: Num | Measured, y1: Num | Measured, c: Num | Measured): Uncertain;
  elementToPerpendicularRectangleOffset(d: Num, y0: Num, y1: Num, z0: Num, z1: Num): number;
  elementToPerpendicularRectangleOffset(d: Num | Measured, y0: Num | Measured, y1: Num | Measured, z0: Num | Measured, z1: Num | Measured): Uncertain;
  elementToParallelDiskOffset(r: Num, h: Num, e: Num): number;
  elementToParallelDiskOffset(r: Num | Measured, h: Num | Measured, e: Num | Measured): Uncertain;
  elementToParallelAnnulusOffset(r_inner: Num, r_outer: Num, h: Num, e: Num): number;
  elementToParallelAnnulusOffset(r_inner: Num | Measured, r_outer: Num | Measured, h: Num | Measured, e: Num | Measured): Uncertain;
  perpendicularRectanglesOffset(r1: Rect, r2: Rect): number;
  twoSurfaceExchange(e1: Num, e2: Num, a1: Num, a2: Num, f12: Num): number;
  twoSurfaceExchange(e1: Num | Measured, e2: Num | Measured, a1: Num | Measured, a2: Num | Measured, f12: Num | Measured): Uncertain;
  reradiatingExchange(e1: Num, e2: Num, a1: Num, a2: Num, f12: Num): number;
  reradiatingExchange(e1: Num | Measured, e2: Num | Measured, a1: Num | Measured, a2: Num | Measured, f12: Num | Measured): Uncertain;
  shieldedPlatesExchange(e1: Num, e2: Num, e_shield: Num, shields: Num): number;
  shieldedPlatesExchange(e1: Num | Measured, e2: Num | Measured, e_shield: Num | Measured, shields: Num): Uncertain;
  grayEnclosureHeatFlows(n: Num, f: List, area: List, emissivity: List, eb: List): Result;
  sphereToParallelRectangleOffset(x0: Num, x1: Num, y0: Num, y1: Num, h: Num): number;
  sphereToParallelRectangleOffset(x0: Num | Measured, x1: Num | Measured, y0: Num | Measured, y1: Num | Measured, h: Num | Measured): Uncertain;
  sphereToCoaxialAnnulus(r_inner: Num, r_outer: Num, h: Num): number;
  sphereToCoaxialAnnulus(r_inner: Num | Measured, r_outer: Num | Measured, h: Num | Measured): Uncertain;
  sphereToTriangle(p0: List, p1: List, p2: List): number;
  parallelCylindersUnequal(r1: Num, r2: Num, d: Num): number;
  parallelCylindersUnequal(r1: Num | Measured, r2: Num | Measured, d: Num | Measured): Uncertain;
  coneLateralToBase(half_angle: Num): number;
  coneLateralToBase(half_angle: Num | Measured): Uncertain;
  coneLateralToLateral(half_angle: Num): number;
  coneLateralToLateral(half_angle: Num | Measured): Uncertain;
  frustumEndToLateral(r_end: Num, r_other: Num, h: Num): number;
  frustumEndToLateral(r_end: Num | Measured, r_other: Num | Measured, h: Num | Measured): Uncertain;
  frustumLateralToEnd(r_end: Num, r_other: Num, h: Num): number;
  frustumLateralToEnd(r_end: Num | Measured, r_other: Num | Measured, h: Num | Measured): Uncertain;
  frustumLateralToLateral(r1: Num, r2: Num, h: Num): number;
  frustumLateralToLateral(r1: Num | Measured, r2: Num | Measured, h: Num | Measured): Uncertain;
  /** View factor between two flat polygons (corner points [x, y, z] in order, front on the counterclockwise side). */
  polygonViewFactor(a: ReadonlyArray<readonly [number, number, number]>, b: ReadonlyArray<readonly [number, number, number]>, options?: PolygonOptions): PolygonResult;
}

/** Settings of polygonViewFactor; the defaults are 1e-8, 1e-10, 40, 2048 (f32: 1e-4, 1e-5, 40, 2048). */
export interface PolygonOptions {
  flatTol?: number;
  relTol?: number;
  maxDepth?: number;
  maxLeaves?: number;
}

/** Result of polygonViewFactor: both view factors, both areas and the absolute error estimate of fAb. */
export interface PolygonResult {
  readonly fAb: number;
  readonly fBa: number;
  readonly areaA: number;
  readonly areaB: number;
  readonly errorEstimate: number;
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
