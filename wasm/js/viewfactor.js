// JavaScript wrapper of the ricemath-viewfactor WebAssembly module (plain C ABI, no import).
// Geometry calculations run in the module; number forms validate and convert host inputs.
import { installNumberForms } from './number-forms.js';

const PREFIX = 'rm_viewfactor_wasm_';
const DETAIL_SIZE = 208;

/**
 * The module's numeric C ABI exports and its linear memory.
 * @typedef {WebAssembly.Exports & {memory: WebAssembly.Memory} & Record<`rm_viewfactor_wasm_${string}`, (...args: number[]) => number>} WasmExports
 */

/** Status codes: the kinds of the C library and the status of a refused call. */
export const STATUS = Object.freeze({
  OK: 0,
  INVALID_INPUT: 1,
  NO_VALUE: 2,
  NULL_POINTER: 3,
  PANIC: 4,
  UNKNOWN_ERROR: 5,
  BAD_CALL: 100,
  BAD_STD_DEV: 101,
  UNAVAILABLE: 102,
});

/** Error of a call. `status` is the raw status, `code` the name of its kind. */
export class ViewfactorError extends Error {
  /**
   * @param {number} status
   * @param {string} code
   * @param {string} input name of the argument that failed (field of the detail record)
   * @param {string} reason
   * @param {Readonly<Record<string, number | bigint | string>>} [detail]
   */
  constructor(status, code, input, reason, detail) {
    super(`${code}${input ? ` (${input})` : ''}: ${reason}`);
    this.name = 'ViewfactorError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
    this.detail = detail;
  }
}

// One row per function: member name, function name, argument names.
/** @type {Array<[string, string, string[]]>} */
const MEMBERS = [
  ['reciprocity', 'reciprocity', ['f12', 'a1', 'a2']],
  ['parallelRectangles', 'parallel_rectangles', ['a', 'b', 'c']],
  ['perpendicularRectangles', 'perpendicular_rectangles', ['w', 'h', 'l']],
  ['coaxialDisks', 'coaxial_disks', ['r1', 'r2', 'h']],
  ['diskToCoaxialAnnulus', 'disk_to_coaxial_annulus', ['r1', 'r_inner', 'r_outer', 'h']],
  ['cylinderEndToEnd', 'cylinder_end_to_end', ['r', 'h']],
  ['cylinderEndToSide', 'cylinder_end_to_side', ['r', 'h']],
  ['cylinderSideToEnd', 'cylinder_side_to_end', ['r', 'h']],
  ['cylinderSideToSelf', 'cylinder_side_to_self', ['r', 'h']],
  ['sphereToCoaxialDisk', 'sphere_to_coaxial_disk', ['r', 'h']],
  ['sphereToRectangleCorner', 'sphere_to_rectangle_corner', ['a', 'b', 'h']],
  ['concentricSpheres', 'concentric_spheres', ['r_inner', 'r_outer']],
  ['crossedStrings', 'crossed_strings', ['crossed', 'uncrossed', 'w1']],
  ['parallelStrips', 'parallel_strips', ['w', 'h']],
  ['stripsCommonEdge', 'strips_common_edge', ['w1', 'w2', 'angle']],
  ['parallelStripsOffset', 'parallel_strips_offset', ['w1', 'w2', 's', 'h']],
  ['parallelCylinders', 'parallel_cylinders', ['r', 'd']],
  ['concentricCylinders', 'concentric_cylinders', ['r_inner', 'r_outer']],
  ['planeToTubeRow', 'plane_to_tube_row', ['d', 's']],
  ['stripToCylinder', 'strip_to_cylinder', ['r', 'b1', 'b2', 'c']],
  ['elementToParallelRectangle', 'element_to_parallel_rectangle', ['a', 'b', 'c']],
  ['elementToPerpendicularRectangle', 'element_to_perpendicular_rectangle', ['a', 'b', 'c']],
  ['elementToCoaxialDisk', 'element_to_coaxial_disk', ['r', 'h']],
  ['elementToSphere', 'element_to_sphere', ['r', 'd']],
  ['parallelRectanglesOffset', 'parallel_rectangles_offset', ['r1', 'r2', 'z']],
  ['summationRemainder', 'summation_remainder', ['known']],
  ['coaxialCylindersOuterToInner', 'coaxial_cylinders_outer_to_inner', ['r_inner', 'r_outer', 'l']],
  ['coaxialCylindersInnerToOuter', 'coaxial_cylinders_inner_to_outer', ['r_inner', 'r_outer', 'l']],
  ['coaxialCylindersOuterToSelf', 'coaxial_cylinders_outer_to_self', ['r_inner', 'r_outer', 'l']],
  ['coaxialCylindersOuterToEnd', 'coaxial_cylinders_outer_to_end', ['r_inner', 'r_outer', 'l']],
  ['annulusToCoaxialDisk', 'annulus_to_coaxial_disk', ['r_inner', 'r_outer', 'r2', 'h']],
  ['annulusToCoaxialAnnulus', 'annulus_to_coaxial_annulus', ['r1_inner', 'r1_outer', 'r2_inner', 'r2_outer', 'h']],
  ['elementToParallelRectangleOffset', 'element_to_parallel_rectangle_offset', ['x0', 'x1', 'y0', 'y1', 'c']],
  ['elementToPerpendicularRectangleOffset', 'element_to_perpendicular_rectangle_offset', ['d', 'y0', 'y1', 'z0', 'z1']],
  ['elementToParallelDiskOffset', 'element_to_parallel_disk_offset', ['r', 'h', 'e']],
  ['elementToParallelAnnulusOffset', 'element_to_parallel_annulus_offset', ['r_inner', 'r_outer', 'h', 'e']],
  ['perpendicularRectanglesOffset', 'perpendicular_rectangles_offset', ['r1', 'r2']],
  ['twoSurfaceExchange', 'two_surface_exchange', ['e1', 'e2', 'a1', 'a2', 'f12']],
  ['reradiatingExchange', 'reradiating_exchange', ['e1', 'e2', 'a1', 'a2', 'f12']],
  ['shieldedPlatesExchange', 'shielded_plates_exchange', ['e1', 'e2', 'e_shield', 'shields']],
  ['grayEnclosureHeatFlows', 'gray_enclosure_heat_flows', ['n', 'f', 'area', 'emissivity', 'eb']],
  ['sphereToParallelRectangleOffset', 'sphere_to_parallel_rectangle_offset', ['x0', 'x1', 'y0', 'y1', 'h']],
  ['sphereToCoaxialAnnulus', 'sphere_to_coaxial_annulus', ['r_inner', 'r_outer', 'h']],
  ['sphereToTriangle', 'sphere_to_triangle', ['p0', 'p1', 'p2']],
  ['parallelCylindersUnequal', 'parallel_cylinders_unequal', ['r1', 'r2', 'd']],
  ['coneLateralToBase', 'cone_lateral_to_base', ['half_angle']],
  ['coneLateralToLateral', 'cone_lateral_to_lateral', ['half_angle']],
  ['frustumEndToLateral', 'frustum_end_to_lateral', ['r_end', 'r_other', 'h']],
  ['frustumLateralToEnd', 'frustum_lateral_to_end', ['r_end', 'r_other', 'h']],
  ['frustumLateralToLateral', 'frustum_lateral_to_lateral', ['r1', 'r2', 'h']],
];

/** Functions with an array input or without an uncertain form in the core. */
const NO_UNCERTAIN = new Set(['summation_remainder', 'gray_enclosure_heat_flows', 'sphere_to_triangle']);

/**
 * @param {unknown} o
 * @returns {boolean} true for an object of the uncertain library (its correlations would be lost)
 */
function isUncertainObject(o) {
  const x = /** @type {Record<string, unknown>} */ (o);
  const proto = Object.getPrototypeOf(o);
  return (
    (proto !== null && proto !== Object.prototype && !Array.isArray(o) && ArrayBuffer.isView(o) === false &&
      (proto.constructor?.name === 'Uncertain' || 'value' in x || 'nominal' in x || 'mean' in x)) ||
    typeof x.stdDev === 'function' || typeof x.std_dev !== 'undefined' || 'correlation' in x || 'corr' in x
  );
}

/**
 * Flatten the arguments into values and standard deviations. A record is { value, stdDev }; a
 * plain number has standard deviation 0. Returns null when there is no record. The first
 * `limit` numbers have a standard deviation; later numbers are counts.
 * @param {unknown[]} args @param {number} limit
 * @returns {{values: number[], deviations: number[]} | null}
 */
function splitRecords(args, limit) {
  /** @type {number[]} */
  const values = [];
  /** @type {number[]} */
  const deviations = [];
  let found = false;
  /** @param {unknown} a */
  const walk = (a) => {
    if (a !== null && typeof a === 'object' && typeof (/** @type {Record<PropertyKey, unknown>} */ (a))[Symbol.iterator] === 'function') {
      for (const item of /** @type {Iterable<unknown>} */ (a)) walk(item);
    } else if (a !== null && typeof a === 'object') {
      const r = /** @type {Record<string, unknown>} */ (a);
      if (isUncertainObject(a) && !(Object.getPrototypeOf(a) === Object.prototype && typeof r.value === 'number' && 'stdDev' in r)) {
        throw new ViewfactorError(STATUS.BAD_CALL, 'bad_call', '', 'an Uncertain object is not accepted, because its correlations would be lost; pass { value, stdDev } records');
      }
      if (typeof r.value === 'number') {
        found = true;
        values.push(r.value);
        deviations.push(Number(r.stdDev));
      } else {
        for (const key of ['x0', 'x1', 'y0', 'y1']) walk(r[key]);
      }
    } else {
      const n = typeof a === 'number' ? a : typeof a === 'bigint' || typeof a === 'boolean' ? Number(a) : Number.NaN;
      values.push(n);
      if (values.length <= limit) deviations.push(0);
    }
  };
  for (const a of args) walk(a);
  return found ? { values, deviations } : null;
}

/**
 * @param {unknown} value
 * @param {number[]} out
 * @returns {number[]}
 */
function flatten(value, out) {
  if (typeof value === 'number') {
    out.push(value);
  } else if (typeof value === 'bigint' || typeof value === 'boolean') {
    out.push(Number(value));
  } else if (value !== null && typeof value === 'object' && typeof /** @type {Record<PropertyKey, unknown>} */ (value)[Symbol.iterator] === 'function') {
    for (const item of /** @type {Iterable<unknown>} */ (value)) flatten(item, out);
  } else if (value !== null && typeof value === 'object') {
    // A rectangle object: x0, x1, y0, y1 in this order.
    for (const key of ['x0', 'x1', 'y0', 'y1']) flatten(/** @type {Record<string, unknown>} */ (value)[key], out);
  } else {
    out.push(Number.NaN);
  }
  return out;
}

/**
 * Convert an exact input to the nearest binary64, without rounding its integer parts first.
 * @param {unknown} value @param {string} input
 * @returns {number}
 */
function ratioNumber(value, input) {
  /** @param {string} reason @returns {never} */
  const refuse = (reason) => { throw new ViewfactorError(STATUS.INVALID_INPUT, 'invalid_input', input, reason); };
  /** @param {unknown} x @returns {bigint} */
  const integer = (x) => {
    if (typeof x !== 'bigint' || x < -(1n << 63n) || x >= (1n << 63n)) {
      return refuse('expected a signed 64-bit bigint');
    }
    return x;
  };
  if (typeof value === 'bigint') {
    const n = integer(value);
    const rounded = Number(n);
    if (BigInt(rounded) !== n) return refuse('integer cannot be held exactly by f64');
    return rounded;
  }
  if (value === null || typeof value !== 'object') return refuse('expected a bigint or { num, den }');
  const pair = /** @type {{num?: unknown, den?: unknown}} */ (value);
  let num = integer(pair.num);
  let den = integer(pair.den);
  if (den === 0n) return refuse('denominator must not be zero');
  const negative = (num < 0n) !== (den < 0n);
  if (num < 0n) num = -num;
  if (den < 0n) den = -den;
  if (num === 0n) return 0;
  // Scale the quotient to 53 significant bits, then round once, with ties to even.
  let exponent = num.toString(2).length - den.toString(2).length;
  if (exponent >= 0 ? num < (den << BigInt(exponent)) : (num << BigInt(-exponent)) < den) exponent -= 1;
  const shift = 52 - exponent;
  const numerator = shift >= 0 ? num << BigInt(shift) : num;
  const denominator = shift >= 0 ? den : den << BigInt(-shift);
  let quotient = numerator / denominator;
  const rest = numerator % denominator;
  if (2n * rest > denominator || (2n * rest === denominator && quotient % 2n === 1n)) quotient += 1n;
  return (negative ? -1 : 1) * Number(quotient) * 2 ** (exponent - 52);
}

/**
 * Map a conversion over the existing list and rectangle shapes in host memory.
 * @param {unknown} value @param {(value: unknown) => number} convert
 * @returns {unknown}
 */
function mapNumbers(value, convert) {
  if (value !== null && typeof value === 'object') {
    if (Symbol.iterator in value) return Array.from(/** @type {Iterable<unknown>} */ (value), (x) => mapNumbers(x, convert));
    if ('x0' in value) {
      const rect = /** @type {Record<string, unknown>} */ (value);
      return Object.fromEntries(['x0', 'x1', 'y0', 'y1'].map((key) => [key, mapNumbers(rect[key], convert)]));
    }
  }
  return convert(value);
}

/** @param {unknown} value @returns {number} */
function singleNumber(value) {
  if (typeof value !== 'number') throw new ViewfactorError(STATUS.BAD_CALL, 'bad_call', '', 'F32 requires numbers');
  const rounded = Math.fround(value);
  if (Number.isFinite(value) && !Number.isFinite(rounded)) {
    throw new ViewfactorError(STATUS.NO_VALUE, 'no_value', '', 'it is outside the range of f32');
  }
  return rounded;
}

/** @param {bigint} big */
function narrow(big) {
  return big <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(big) : big;
}

/**
 * @param {WasmExports} ex
 * @param {'f64' | 'f32'} name
 * @param {'call' | 'call_f32'} callName
 * @param {'call_u' | 'call_u_f32'} uncertainName
 * @param {readonly string[]} names
 */
function precision(ex, name, callName, uncertainName, names) {
  /** @param {number} address */
  const text = (address) => {
    const bytes = new Uint8Array(ex.memory.buffer);
    let end = address;
    while (bytes[end] !== 0) end += 1;
    return new TextDecoder().decode(bytes.subarray(address, end));
  };

  /** @param {number} status */
  const readDetail = (status) => {
    const view = new DataView(ex.memory.buffer, ex[`${PREFIX}error_ptr`](), DETAIL_SIZE);
    const bytes = new Uint8Array(ex.memory.buffer, view.byteOffset, DETAIL_SIZE);
    /** @param {number} from @param {number} len */
    const str = (from, len) => {
      let end = from;
      while (end < from + len && bytes[end] !== 0) end += 1;
      return new TextDecoder().decode(bytes.subarray(from, end));
    };
    return Object.freeze({
      code: view.getInt32(0, true),
      set: view.getUint32(4, true),
      expected: narrow(view.getBigUint64(8, true)),
      found: narrow(view.getBigUint64(16, true)),
      index: narrow(view.getBigUint64(24, true)),
      expected_value: view.getFloat64(32, true),
      found_value: view.getFloat64(40, true),
      field: str(48, 32),
      reason: str(80, 128),
      status,
    });
  };

  /** @param {number} status @returns {never} */
  const fail = (status) => {
    const detail = readDetail(status);
    const code = text(ex[`${PREFIX}status_name`](status));
    if (status === STATUS.BAD_STD_DEV || status === STATUS.UNAVAILABLE) {
      const message = text(ex[`${PREFIX}text_ptr`]());
      throw new ViewfactorError(status, code, status === STATUS.BAD_STD_DEV ? 'std_dev' : '', message, detail);
    }
    throw new ViewfactorError(status, code, detail.field, detail.reason, detail);
  };

  /**
   * The uncertain call: the values of the plain call, then one standard deviation for each input.
   * @param {string} fname @param {number[]} values @param {number[]} deviations
   */
  const callUncertain = (fname, values, deviations) => {
    const number = names.indexOf(fname);
    const all = values.concat(deviations);
    const address = ex[`${PREFIX}args`](all.length);
    if (address === 0 && all.length > 0) {
      throw new ViewfactorError(STATUS.BAD_CALL, 'bad_call', '', 'too many values');
    }
    new Float64Array(ex.memory.buffer, address, all.length).set(all);
    const status = ex[`${PREFIX}${uncertainName}`](number);
    if (status !== 0) fail(status);
    const length = ex[`${PREFIX}result_len`]();
    const list = Array.from(new Float64Array(ex.memory.buffer, ex[`${PREFIX}result_ptr`](), length));
    const warnings = list[2] === 1 ? [`near_limit: ${text(ex[`${PREFIX}text_ptr`]())}`] : [];
    for (const warning of warnings) console.warn(warning);
    return Object.freeze({
      value: list[0],
      stdDev: list[1],
      gradient: Object.freeze(list.slice(3)),
      warnings: Object.freeze(warnings),
      unavailable: Object.freeze({}),
    });
  };

  /** @param {string} fname @param {unknown} [args] @param {string} [requestedCall] */
  const call = (fname, args = [], requestedCall = callName) => {
    const number = names.indexOf(fname);
    if (number < 0) {
      throw new ViewfactorError(STATUS.BAD_CALL, 'bad_call', '', `unknown function name: ${String(fname)}`);
    }
    const values = flatten(args, []);
    const address = ex[`${PREFIX}args`](values.length);
    if (address === 0 && values.length > 0) {
      throw new ViewfactorError(STATUS.BAD_CALL, 'bad_call', '', 'too many values');
    }
    new Float64Array(ex.memory.buffer, address, values.length).set(values);
    const status = ex[`${PREFIX}${requestedCall}`](number);
    // The memory can grow during the call: make the views again.
    if (status !== 0) fail(status);
    const length = ex[`${PREFIX}result_len`]();
    const list = Array.from(new Float64Array(ex.memory.buffer, ex[`${PREFIX}result_ptr`](), length));
    return length === 1 ? list[0] : Object.freeze(list);
  };

  /**
   * The plain path first. Only when an argument is not a number, look for records.
   * @param {string} fname @param {unknown[]} args
   */
  const dispatch = (fname, args) => {
    if (args.every((a) => typeof a === 'number')) return call(fname, args);
    const split = splitRecords(args, fname === 'shielded_plates_exchange' ? 3 : Infinity);
    if (split === null) return call(fname, args);
    if (NO_UNCERTAIN.has(fname)) {
      throw new ViewfactorError(STATUS.BAD_CALL, 'bad_call', '', `${fname} has no uncertain form`);
    }
    return callUncertain(fname, split.values, split.deviations);
  };

  /** @type {Record<string, (...args: never[]) => unknown>} */
  const object = { call };
  for (const [member, fname] of MEMBERS) {
    object[member] = (/** @type {unknown[]} */ ...args) => dispatch(fname, args);
  }
  // Polygon view factor: the corner lists and the options are sent as one list of numbers.
  const polygonCall = (/** @type {unknown} */ a, /** @type {unknown} */ b, /** @type {Record<string, number>} */ options = {}, single = name === 'f32') => {
    if (!Array.isArray(a) || !Array.isArray(b)) {
      throw new ViewfactorError(STATUS.BAD_CALL, 'bad_call', '', 'a and b must be arrays of [x, y, z] corner points');
    }
    const o = {
      flatTol: single ? 1e-4 : 1e-8,
      relTol: single ? 1e-5 : 1e-10,
      maxDepth: 40,
      maxLeaves: 2048,
      ...options,
    };
    const list = call('polygon_view_factor', [a.length, b.length, o.flatTol, o.relTol, o.maxDepth, o.maxLeaves, a, b], single ? 'call_f32' : 'call');
    const r = /** @type {number[]} */ (list);
    return Object.freeze({ fAb: r[0], fBa: r[1], areaA: r[2], areaB: r[3], errorEstimate: r[4] });
  };
  object.polygonViewFactor = polygonCall;
  installNumberForms(object, (fname, args) => {
    if (fname === 'polygon_view_factor') {
      const options = /** @type {Record<string, number>} */ (args[2] ?? {});
      return polygonCall(mapNumbers(args[0], singleNumber), mapNumbers(args[1], singleNumber),
        Object.fromEntries(Object.entries(options).map(([key, value]) => [key, singleNumber(value)])), true);
    }
    const converted = args.map((arg, i) => fname === 'shielded_plates_exchange' && i === 3 ? arg : mapNumbers(arg, singleNumber));
    const result = call(fname, converted, 'call_f32');
    return typeof result === 'number' ? singleNumber(result) : result;
  }, (fname, args) => {
    const params = MEMBERS.find((row) => row[1] === fname)?.[2] ?? [];
    const converted = args.map((arg, i) => fname === 'shielded_plates_exchange' && i === 3 ? arg : mapNumbers(arg, (value) => ratioNumber(value, params[i] ?? '')));
    return call(fname, converted, 'call');
  });
  Object.defineProperty(object, 'precision', { value: name, enumerable: false });
  return Object.freeze(object);
}

/** File name of the module packaged next to this file. */
const WASM_FILE = 'viewfactor.wasm';

/**
 * Read the packaged module: in Node from the file system, in a browser with fetch.
 * @returns {Promise<Uint8Array>}
 */
async function packaged() {
  const url = new URL(WASM_FILE, import.meta.url);
  if (url.protocol === 'file:') {
    // Module names in variables: the wrapper keeps no type dependency on Node.
    const fsName = 'node:fs/promises';
    const urlName = 'node:url';
    const { readFile } = await import(fsName);
    const { fileURLToPath } = await import(urlName);
    return new Uint8Array(await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot load ${url.href}: HTTP ${response.status}`);
  return new Uint8Array(await response.arrayBuffer());
}

/**
 * Load the module. With no argument, load viewfactor.wasm packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<{version: string, exports: WebAssembly.Exports, functionNames: readonly string[], f64: object, f32: object}>}
 */
export async function load(source) {
  const bytes = source === undefined ? await packaged() : source;
  const made = /** @type {WebAssembly.Instance | WebAssembly.WebAssemblyInstantiatedSource} */ (await WebAssembly.instantiate(bytes, {}));
  const instance = made instanceof WebAssembly.Instance ? made : made.instance;
  const ex = /** @type {WasmExports} */ (instance.exports);
  /** @param {number} address */
  const text = (address) => {
    const bytes = new Uint8Array(ex.memory.buffer);
    let end = address;
    while (bytes[end] !== 0) end += 1;
    return new TextDecoder().decode(bytes.subarray(address, end));
  };
  const count = ex[`${PREFIX}function_count`]();
  const names = [];
  for (let i = 0; i < count; i += 1) names.push(text(ex[`${PREFIX}function_name`](i)));
  const functionNames = Object.freeze(names);
  return {
    version: text(ex[`${PREFIX}version`]()),
    exports: ex,
    functionNames,
    f64: precision(ex, 'f64', 'call', 'call_u', functionNames),
    f32: precision(ex, 'f32', 'call_f32', 'call_u_f32', functionNames),
  };
}
