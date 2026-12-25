import { load } from "../../wasm/js/viewfactor.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
import { uncertainFunctions } from "./uncertain.ts";
declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
export const associations = {
  CYLINDER_END_TO_END: functions.cylinder_end_to_end,
  CYLINDER_END_TO_SIDE: functions.cylinder_end_to_side,
  CYLINDER_SIDE_TO_END: functions.cylinder_side_to_end,
  CYLINDER_SIDE_TO_SELF: functions.cylinder_side_to_self,
  COAXIAL_CYLINDERS_OUTER_TO_INNER: functions.coaxial_cylinders_outer_to_inner,
  COAXIAL_CYLINDERS_INNER_TO_OUTER: functions.coaxial_cylinders_inner_to_outer,
  COAXIAL_CYLINDERS_OUTER_TO_SELF: functions.coaxial_cylinders_outer_to_self,
  COAXIAL_CYLINDERS_OUTER_TO_END: functions.coaxial_cylinders_outer_to_end,
  COAXIAL_DISKS: functions.coaxial_disks,
  DISK_TO_COAXIAL_ANNULUS: functions.disk_to_coaxial_annulus,
  ANNULUS_TO_COAXIAL_DISK: functions.annulus_to_coaxial_disk,
  ANNULUS_TO_COAXIAL_ANNULUS: functions.annulus_to_coaxial_annulus,
  ELEMENT_TO_PARALLEL_RECTANGLE: functions.element_to_parallel_rectangle,
  ELEMENT_TO_PERPENDICULAR_RECTANGLE: functions.element_to_perpendicular_rectangle,
  ELEMENT_TO_COAXIAL_DISK: functions.element_to_coaxial_disk,
  ELEMENT_TO_SPHERE: functions.element_to_sphere,
  ELEMENT_TO_PARALLEL_RECTANGLE_OFFSET: functions.element_to_parallel_rectangle_offset,
  ELEMENT_TO_PERPENDICULAR_RECTANGLE_OFFSET: functions.element_to_perpendicular_rectangle_offset,
  ELEMENT_TO_PARALLEL_DISK_OFFSET: functions.element_to_parallel_disk_offset,
  ELEMENT_TO_PARALLEL_ANNULUS_OFFSET: functions.element_to_parallel_annulus_offset,
  PARALLEL_RECTANGLES_OFFSET: functions.parallel_rectangles_offset,
  PERPENDICULAR_RECTANGLES_OFFSET: functions.perpendicular_rectangles_offset,
  PARALLEL_RECTANGLES: functions.parallel_rectangles,
  PERPENDICULAR_RECTANGLES: functions.perpendicular_rectangles,
  RECIPROCITY: functions.reciprocity,
  SUMMATION_REMAINDER: functions.summation_remainder,
  TWO_SURFACE_EXCHANGE: functions.two_surface_exchange,
  RERADIATING_EXCHANGE: functions.reradiating_exchange,
  SHIELDED_PLATES_EXCHANGE: functions.shielded_plates_exchange,
  GRAY_ENCLOSURE_HEAT_FLOWS: functions.gray_enclosure_heat_flows,
  SPHERE_TO_COAXIAL_DISK: functions.sphere_to_coaxial_disk,
  SPHERE_TO_RECTANGLE_CORNER: functions.sphere_to_rectangle_corner,
  CONCENTRIC_SPHERES: functions.concentric_spheres,
  SPHERE_TO_PARALLEL_RECTANGLE_OFFSET: functions.sphere_to_parallel_rectangle_offset,
  SPHERE_TO_COAXIAL_ANNULUS: functions.sphere_to_coaxial_annulus,
  SPHERE_TO_TRIANGLE: functions.sphere_to_triangle,
  CROSSED_STRINGS: functions.crossed_strings,
  PARALLEL_STRIPS: functions.parallel_strips,
  STRIPS_COMMON_EDGE: functions.strips_common_edge,
  PARALLEL_STRIPS_OFFSET: functions.parallel_strips_offset,
  PARALLEL_CYLINDERS: functions.parallel_cylinders,
  CONCENTRIC_CYLINDERS: functions.concentric_cylinders,
  PLANE_TO_TUBE_ROW: functions.plane_to_tube_row,
  STRIP_TO_CYLINDER: functions.strip_to_cylinder,
  PARALLEL_CYLINDERS_UNEQUAL: functions.parallel_cylinders_unequal,
  CONE_LATERAL_TO_BASE: functions.cone_lateral_to_base,
  CONE_LATERAL_TO_LATERAL: functions.cone_lateral_to_lateral,
  FRUSTUM_END_TO_LATERAL: functions.frustum_end_to_lateral,
  FRUSTUM_LATERAL_TO_END: functions.frustum_lateral_to_end,
  FRUSTUM_LATERAL_TO_LATERAL: functions.frustum_lateral_to_lateral,
  POLYGON_VIEW_FACTOR: functions.polygon_view_factor,
  ...uncertainFunctions(),
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("ricemath_viewfactor_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Wasm fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(associations)) CustomFunctions.associate(id, fn);
});
