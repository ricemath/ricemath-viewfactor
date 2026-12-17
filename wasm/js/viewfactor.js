// JavaScript wrapper of the ricemath-viewfactor WebAssembly module (plain C ABI, no import).
// The wrapper computes nothing: every number comes from the module.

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

/** @param {bigint} big */
function narrow(big) {
  return big <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(big) : big;
}

/**
 * @param {WasmExports} ex
 * @param {'f64' | 'f32'} name
 * @param {'call' | 'call_f32'} callName
 * @param {readonly string[]} names
 */
function precision(ex, name, callName, names) {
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

  /** @param {string} fname @param {unknown} [args] */
  const call = (fname, args = []) => {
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
    const status = ex[`${PREFIX}${callName}`](number);
    // The memory can grow during the call: make the views again.
    if (status !== 0) {
      const detail = readDetail(status);
      const code = text(ex[`${PREFIX}status_name`](status));
      throw new ViewfactorError(status, code, detail.field, detail.reason, detail);
    }
    const length = ex[`${PREFIX}result_len`]();
    const list = Array.from(new Float64Array(ex.memory.buffer, ex[`${PREFIX}result_ptr`](), length));
    return length === 1 ? list[0] : Object.freeze(list);
  };

  /** @type {Record<string, (...args: never[]) => number | readonly number[]>} */
  const object = { call };
  for (const [member, fname] of MEMBERS) {
    object[member] = (/** @type {unknown[]} */ ...args) => call(fname, args);
  }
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
    f64: precision(ex, 'f64', 'call', functionNames),
    f32: precision(ex, 'f32', 'call_f32', functionNames),
  };
}
