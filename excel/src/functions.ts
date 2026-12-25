import { ViewfactorError, STATUS } from "../../wasm/js/viewfactor.js";
import { call, engine } from "./engine.ts";

function integer(value: number, name: string, min: number, max: number): number {
  if (!Number.isInteger(value) || value < min || value > max)
    throw new ViewfactorError(STATUS.BAD_CALL, "bad_call", name, "invalid integer");
  return value;
}
/**
 * View factor from one end disk of a closed right circular cylinder to the other.
 * @customfunction CYLINDER_END_TO_END
 * @param r Radius in the shared length unit; finite and greater than zero.
 * @param h Axial height in the shared length unit; finite and greater than zero.
 * @returns Dimensionless view factor.
 */
export function cylinder_end_to_end(r: number, h: number): number {
  return call(() => engine().f64.cylinderEndToEnd(r, h));
}

/**
 * View factor from one end disk of a closed right circular cylinder to its side.
 * @customfunction CYLINDER_END_TO_SIDE
 * @param r Radius in the shared length unit; finite and greater than zero.
 * @param h Axial height in the shared length unit; finite and greater than zero.
 * @returns Dimensionless view factor.
 */
export function cylinder_end_to_side(r: number, h: number): number {
  return call(() => engine().f64.cylinderEndToSide(r, h));
}

/**
 * View factor from the side of a closed right circular cylinder to one end disk.
 * @customfunction CYLINDER_SIDE_TO_END
 * @param r Radius in the shared length unit; finite and greater than zero.
 * @param h Axial height in the shared length unit; finite and greater than zero.
 * @returns Dimensionless view factor.
 */
export function cylinder_side_to_end(r: number, h: number): number {
  return call(() => engine().f64.cylinderSideToEnd(r, h));
}

/**
 * View factor from the side of a closed right circular cylinder to itself.
 * @customfunction CYLINDER_SIDE_TO_SELF
 * @param r Radius in the shared length unit; finite and greater than zero.
 * @param h Axial height in the shared length unit; finite and greater than zero.
 * @returns Dimensionless view factor.
 */
export function cylinder_side_to_self(r: number, h: number): number {
  return call(() => engine().f64.cylinderSideToSelf(r, h));
}
/** View factor from the concave outer side to the convex inner side of equal-length coaxial cylinders.
 * @customfunction COAXIAL_CYLINDERS_OUTER_TO_INNER
 * @param r_inner Inner radius in the shared length unit; finite and positive.
 * @param r_outer Outer radius in the shared length unit; finite and greater than r_inner.
 * @param l Common axial length in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function coaxial_cylinders_outer_to_inner(
  r_inner: number,
  r_outer: number,
  l: number,
): number {
  return call(() => engine().f64.coaxialCylindersOuterToInner(r_inner, r_outer, l));
}
/** View factor from the convex inner side to the concave outer side of equal-length coaxial cylinders.
 * @customfunction COAXIAL_CYLINDERS_INNER_TO_OUTER
 * @param r_inner Inner radius in the shared length unit; finite and positive.
 * @param r_outer Outer radius in the shared length unit; finite and greater than r_inner.
 * @param l Common axial length in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function coaxial_cylinders_inner_to_outer(
  r_inner: number,
  r_outer: number,
  l: number,
): number {
  return call(() => engine().f64.coaxialCylindersInnerToOuter(r_inner, r_outer, l));
}
/** View factor from the concave outer side to itself of equal-length coaxial cylinders.
 * @customfunction COAXIAL_CYLINDERS_OUTER_TO_SELF
 * @param r_inner Inner radius in the shared length unit; finite and positive.
 * @param r_outer Outer radius in the shared length unit; finite and greater than r_inner.
 * @param l Common axial length in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function coaxial_cylinders_outer_to_self(
  r_inner: number,
  r_outer: number,
  l: number,
): number {
  return call(() => engine().f64.coaxialCylindersOuterToSelf(r_inner, r_outer, l));
}
/** View factor from the concave outer side to one end annulus of equal-length coaxial cylinders.
 * @customfunction COAXIAL_CYLINDERS_OUTER_TO_END
 * @param r_inner Inner radius in the shared length unit; finite and positive.
 * @param r_outer Outer radius in the shared length unit; finite and greater than r_inner.
 * @param l Common axial length in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function coaxial_cylinders_outer_to_end(
  r_inner: number,
  r_outer: number,
  l: number,
): number {
  return call(() => engine().f64.coaxialCylindersOuterToEnd(r_inner, r_outer, l));
}
/** View factor between coaxial parallel disks.
 * @customfunction COAXIAL_DISKS
 * @param r1 Source radius in the shared length unit; finite and positive.
 * @param r2 Target radius in the shared length unit; finite and positive.
 * @param h Plane separation in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function coaxial_disks(r1: number, r2: number, h: number): number {
  return call(() => engine().f64.coaxialDisks(r1, r2, h));
}
/** View factor from a disk to a coaxial parallel annulus.
 * @customfunction DISK_TO_COAXIAL_ANNULUS
 * @param r1 Source radius in the shared length unit; finite and positive.
 * @param r_inner Inner radius in the shared length unit; finite and nonnegative.
 * @param r_outer Outer radius in the shared length unit; finite and greater than r_inner.
 * @param h Plane separation in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function disk_to_coaxial_annulus(
  r1: number,
  r_inner: number,
  r_outer: number,
  h: number,
): number {
  return call(() => engine().f64.diskToCoaxialAnnulus(r1, r_inner, r_outer, h));
}
/** View factor from a coaxial parallel annulus to a disk.
 * @customfunction ANNULUS_TO_COAXIAL_DISK
 * @param r_inner Inner radius in the shared length unit; finite and nonnegative.
 * @param r_outer Outer radius in the shared length unit; finite and greater than r_inner.
 * @param r2 Target radius in the shared length unit; finite and positive.
 * @param h Plane separation in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function annulus_to_coaxial_disk(
  r_inner: number,
  r_outer: number,
  r2: number,
  h: number,
): number {
  return call(() => engine().f64.annulusToCoaxialDisk(r_inner, r_outer, r2, h));
}
/** View factor between coaxial parallel annuli.
 * @customfunction ANNULUS_TO_COAXIAL_ANNULUS
 * @param r1_inner Source inner radius in the shared length unit; finite and nonnegative.
 * @param r1_outer Source outer radius in the shared length unit; finite and greater than r1_inner.
 * @param r2_inner Target inner radius in the shared length unit; finite and nonnegative.
 * @param r2_outer Target outer radius in the shared length unit; finite and greater than r2_inner.
 * @param h Plane separation in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function annulus_to_coaxial_annulus(
  r1_inner: number,
  r1_outer: number,
  r2_inner: number,
  r2_outer: number,
  h: number,
): number {
  return call(() =>
    engine().f64.annulusToCoaxialAnnulus(r1_inner, r1_outer, r2_inner, r2_outer, h),
  );
}
/** View factor from a differential element to a parallel corner rectangle.
 * @customfunction ELEMENT_TO_PARALLEL_RECTANGLE
 * @param a Target width in the shared length unit; finite and positive.
 * @param b Target height in the shared length unit; finite and positive.
 * @param c Plane distance in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function element_to_parallel_rectangle(a: number, b: number, c: number): number {
  return call(() => engine().f64.elementToParallelRectangle(a, b, c));
}
/** View factor from a differential element to a perpendicular corner rectangle.
 * @customfunction ELEMENT_TO_PERPENDICULAR_RECTANGLE
 * @param a Target width in the shared length unit; finite and positive.
 * @param b Target height in the shared length unit; finite and positive.
 * @param c Plane distance in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function element_to_perpendicular_rectangle(a: number, b: number, c: number): number {
  return call(() => engine().f64.elementToPerpendicularRectangle(a, b, c));
}
/** View factor from a differential element to a coaxial parallel disk.
 * @customfunction ELEMENT_TO_COAXIAL_DISK
 * @param r Disk radius in the shared length unit; finite and positive.
 * @param h Normal distance in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function element_to_coaxial_disk(r: number, h: number): number {
  return call(() => engine().f64.elementToCoaxialDisk(r, h));
}
/** View factor from a differential element to a sphere along its normal.
 * @customfunction ELEMENT_TO_SPHERE
 * @param r Sphere radius in the shared length unit; finite and positive.
 * @param d Center distance in the shared length unit; finite and greater than r.
 * @returns Dimensionless view factor.
 */
export function element_to_sphere(r: number, d: number): number {
  return call(() => engine().f64.elementToSphere(r, d));
}
/** View factor from the origin with normal +z to a rectangle in z = c.
 * @customfunction ELEMENT_TO_PARALLEL_RECTANGLE_OFFSET
 * @param x0 Lower x bound in the shared length unit; finite.
 * @param x1 Upper x bound, greater than x0 in the shared length unit; finite.
 * @param y0 Lower y bound in the shared length unit; finite.
 * @param y1 Upper y bound, greater than y0 in the shared length unit; finite.
 * @param c Plane height in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function element_to_parallel_rectangle_offset(
  x0: number,
  x1: number,
  y0: number,
  y1: number,
  c: number,
): number {
  return call(() => engine().f64.elementToParallelRectangleOffset(x0, x1, y0, y1, c));
}
/** View factor from the origin with normal +z to a rectangle in x = d.
 * @customfunction ELEMENT_TO_PERPENDICULAR_RECTANGLE_OFFSET
 * @param d Plane distance in the shared length unit; finite and positive.
 * @param y0 Lower y bound in the shared length unit; finite.
 * @param y1 Upper y bound, greater than y0 in the shared length unit; finite.
 * @param z0 Lower z bound in the shared length unit; finite and nonnegative.
 * @param z1 Upper z bound, greater than z0 in the shared length unit; finite.
 * @returns Dimensionless view factor.
 */
export function element_to_perpendicular_rectangle_offset(
  d: number,
  y0: number,
  y1: number,
  z0: number,
  z1: number,
): number {
  return call(() => engine().f64.elementToPerpendicularRectangleOffset(d, y0, y1, z0, z1));
}
/** View factor from a differential element to an offset parallel disk.
 * @customfunction ELEMENT_TO_PARALLEL_DISK_OFFSET
 * @param r Disk radius in the shared length unit; finite and positive.
 * @param h Plane height in the shared length unit; finite and positive.
 * @param e Axis offset in the shared length unit; finite and nonnegative.
 * @returns Dimensionless view factor.
 */
export function element_to_parallel_disk_offset(r: number, h: number, e: number): number {
  return call(() => engine().f64.elementToParallelDiskOffset(r, h, e));
}
/** View factor from a differential element to an offset parallel annulus.
 * @customfunction ELEMENT_TO_PARALLEL_ANNULUS_OFFSET
 * @param r_inner Inner radius in the shared length unit; finite and positive.
 * @param r_outer Outer radius in the shared length unit; finite and greater than r_inner.
 * @param h Plane height in the shared length unit; finite and positive.
 * @param e Axis offset in the shared length unit; finite and nonnegative.
 * @returns Dimensionless view factor.
 */
export function element_to_parallel_annulus_offset(
  r_inner: number,
  r_outer: number,
  h: number,
  e: number,
): number {
  return call(() => engine().f64.elementToParallelAnnulusOffset(r_inner, r_outer, h, e));
}
/** View factor between offset parallel rectangles with parallel edges.
 * @customfunction PARALLEL_RECTANGLES_OFFSET
 * @param r1 Range read row by row: x0,x1,y0,y1 in one length unit; finite, x0<x1, y0<y1.
 * @param r2 Range read row by row: x0,x1,y0,y1 in one length unit; finite, x0<x1, y0<y1.
 * @param z Plane separation in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function parallel_rectangles_offset(r1: number[][], r2: number[][], z: number): number {
  return call(() => engine().f64.parallelRectanglesOffset(r1.flat(), r2.flat(), z));
}
/** View factor between offset perpendicular rectangles with parallel edges.
 * @customfunction PERPENDICULAR_RECTANGLES_OFFSET
 * @param r1 Range read row by row: x0,x1,y0,y1 in one length unit; finite, x0<x1, y0<y1. x0>=0; r2 x denotes z.
 * @param r2 Range read row by row: x0,x1,y0,y1 in one length unit; finite, x0<x1, y0<y1. x0>=0; r2 x denotes z.
 * @returns Dimensionless view factor.
 */
export function perpendicular_rectangles_offset(r1: number[][], r2: number[][]): number {
  return call(() => engine().f64.perpendicularRectanglesOffset(r1.flat(), r2.flat()));
}
/** View factor between equal directly opposed parallel rectangles.
 * @customfunction PARALLEL_RECTANGLES
 * @param a Width in the shared length unit; finite and positive.
 * @param b Height in the shared length unit; finite and positive.
 * @param c Plane separation in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function parallel_rectangles(a: number, b: number, c: number): number {
  return call(() => engine().f64.parallelRectangles(a, b, c));
}
/** View factor between perpendicular rectangles sharing an edge.
 * @customfunction PERPENDICULAR_RECTANGLES
 * @param w Source width in the shared length unit; finite and positive.
 * @param h Target height in the shared length unit; finite and positive.
 * @param l Common edge length in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function perpendicular_rectangles(w: number, h: number, l: number): number {
  return call(() => engine().f64.perpendicularRectangles(w, h, l));
}
/** Reverse view factor from reciprocity F21 = F12 A1 / A2.
 * @customfunction RECIPROCITY
 * @param f12 Dimensionless forward factor; finite in [0,1].
 * @param a1 Source area in the shared squared length unit (length for 2D); finite and positive.
 * @param a2 Target area in the same unit as a1; finite and positive.
 * @returns Dimensionless view factor.
 */
export function reciprocity(f12: number, a1: number, a2: number): number {
  return call(() => engine().f64.reciprocity(f12, a1, a2));
}
/** Last view factor from the enclosure summation rule.
 * @customfunction SUMMATION_REMAINDER
 * @param known Dimensionless factors read row by row; finite in [0,1], sum at most 1.
 * @returns Dimensionless view factor.
 */
export function summation_remainder(known: number[][]): number {
  return call(() => engine().f64.summationRemainder(known.flat()));
}
/** Gray diffuse two-surface exchange factor normalized to area a1.
 * @customfunction TWO_SURFACE_EXCHANGE
 * @param e1 Dimensionless emissivity; finite in (0,1].
 * @param e2 Dimensionless emissivity; finite in (0,1].
 * @param a1 Area in the shared squared length unit; finite and positive.
 * @param a2 Area in the same unit as a1; finite and positive.
 * @param f12 Dimensionless factor; finite in (0,1], f12*a1/a2<=1.
 * @returns Dimensionless exchange factor.
 */
export function two_surface_exchange(
  e1: number,
  e2: number,
  a1: number,
  a2: number,
  f12: number,
): number {
  return call(() => engine().f64.twoSurfaceExchange(e1, e2, a1, a2, f12));
}
/** Exchange factor with an adiabatic third surface.
 * @customfunction RERADIATING_EXCHANGE
 * @param e1 Dimensionless emissivity; finite in (0,1].
 * @param e2 Dimensionless emissivity; finite in (0,1].
 * @param a1 Area in the shared squared length unit; finite and positive.
 * @param a2 Area in the same unit as a1; finite and positive.
 * @param f12 Dimensionless factor; finite in (0,1], f12*a1/a2<=1.
 * @returns Dimensionless exchange factor.
 */
export function reradiating_exchange(
  e1: number,
  e2: number,
  a1: number,
  a2: number,
  f12: number,
): number {
  return call(() => engine().f64.reradiatingExchange(e1, e2, a1, a2, f12));
}
/** Exchange factor for parallel gray plates with identical shields.
 * @customfunction SHIELDED_PLATES_EXCHANGE
 * @param e1 Dimensionless emissivity; finite in (0,1].
 * @param e2 Dimensionless emissivity; finite in (0,1].
 * @param e_shield Dimensionless shield emissivity; finite in (0,1], even for zero shields.
 * @param shields Dimensionless count; finite whole number in [0,65535] (wrapper limit).
 * @returns Dimensionless exchange factor.
 */
export function shielded_plates_exchange(
  e1: number,
  e2: number,
  e_shield: number,
  shields: number,
): number {
  return call(() => {
    integer(shields, "shields", 0, 65535);
    return engine().f64.shieldedPlatesExchange(e1, e2, e_shield, shields);
  });
}
/** Net outward heat flows; the wrapper owns work and q buffers.
 * @customfunction GRAY_ENCLOSURE_HEAT_FLOWS
 * @param n Dimensionless surface count; finite whole number in [1,4096] (wrapper limit).
 * @param f Dimensionless n-by-n factors read row by row; finite in [0,1], row sums within 2^-10 of 1.
 * @param area n areas read row by row; finite and positive in one squared length unit.
 * @param emissivity n dimensionless emissivities read row by row; finite in (0,1].
 * @param eb n emissive powers per area read row by row; finite and nonnegative.
 * @returns Column of n heat flows in area times emissive-power-per-area units.
 */
export function gray_enclosure_heat_flows(
  n: number,
  f: number[][],
  area: number[][],
  emissivity: number[][],
  eb: number[][],
): number[][] {
  return call(() => {
    integer(n, "n", 1, 4096);
    const result = engine().f64.grayEnclosureHeatFlows(
      n,
      f.flat(),
      area.flat(),
      emissivity.flat(),
      eb.flat(),
    );
    return (typeof result === "number" ? [result] : result).map((value): number[] => [value]);
  });
}
/** View factor between two flat polygons in any position, by contour integration; nothing between them is considered.
 * @customfunction POLYGON_VIEW_FACTOR
 * @param a Corner points of polygon a, one row of x, y, z for each corner, in order, in the shared length unit; at least 3 rows, finite, flat. The front is the side from which the corners run counterclockwise.
 * @param b Corner points of polygon b, in the same form as a.
 * @returns One row: F from a to b, F from b to a (dimensionless), area of a, area of b (squared length unit) and the absolute error estimate of F from a to b.
 */
export function polygon_view_factor(a: number[][], b: number[][]): number[][] {
  return call(() => {
    const result = engine().f64.polygonViewFactor(
      a as [number, number, number][],
      b as [number, number, number][],
    );
    return [[result.fAb, result.fBa, result.areaA, result.areaB, result.errorEstimate]];
  });
}
/** View factor from a sphere to a coaxial disk; sphere clear of disk plane.
 * @customfunction SPHERE_TO_COAXIAL_DISK
 * @param r Disk radius in the shared length unit; finite and positive.
 * @param h Center-to-plane distance in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function sphere_to_coaxial_disk(r: number, h: number): number {
  return call(() => engine().f64.sphereToCoaxialDisk(r, h));
}
/** View factor from a sphere centered above a rectangle corner; sphere clear of plane.
 * @customfunction SPHERE_TO_RECTANGLE_CORNER
 * @param a Rectangle width in the shared length unit; finite and positive.
 * @param b Rectangle height in the shared length unit; finite and positive.
 * @param h Center-to-plane distance in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function sphere_to_rectangle_corner(a: number, b: number, h: number): number {
  return call(() => engine().f64.sphereToRectangleCorner(a, b, h));
}
/** View factor from the outer sphere to the concentric inner sphere.
 * @customfunction CONCENTRIC_SPHERES
 * @param r_inner Inner radius in the shared length unit; finite and positive.
 * @param r_outer Outer radius in the shared length unit; finite and greater than r_inner.
 * @returns Dimensionless view factor.
 */
export function concentric_spheres(r_inner: number, r_outer: number): number {
  return call(() => engine().f64.concentricSpheres(r_inner, r_outer));
}
/** View factor from a sphere at the origin to a rectangle; sphere clear of plane.
 * @customfunction SPHERE_TO_PARALLEL_RECTANGLE_OFFSET
 * @param x0 Lower x bound in the shared length unit; finite.
 * @param x1 Upper x bound in the shared length unit; finite and greater than x0.
 * @param y0 Lower y bound in the shared length unit; finite.
 * @param y1 Upper y bound in the shared length unit; finite and greater than y0.
 * @param h Center-to-plane distance in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function sphere_to_parallel_rectangle_offset(
  x0: number,
  x1: number,
  y0: number,
  y1: number,
  h: number,
): number {
  return call(() => engine().f64.sphereToParallelRectangleOffset(x0, x1, y0, y1, h));
}
/** View factor from a sphere to a coaxial annulus; sphere clear of plane.
 * @customfunction SPHERE_TO_COAXIAL_ANNULUS
 * @param r_inner Inner radius in the shared length unit; finite and nonnegative.
 * @param r_outer Outer radius in the shared length unit; finite and greater than r_inner.
 * @param h Center-to-plane distance in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function sphere_to_coaxial_annulus(r_inner: number, r_outer: number, h: number): number {
  return call(() => engine().f64.sphereToCoaxialAnnulus(r_inner, r_outer, h));
}
/** View factor from a sphere at the origin to a triangle; sphere clear of plane.
 * @customfunction SPHERE_TO_TRIANGLE
 * @param p0 Three finite coordinates in one length unit read row by row; nondegenerate plane clear of origin.
 * @param p1 Three finite coordinates in one length unit read row by row; nondegenerate plane clear of origin.
 * @param p2 Three finite coordinates in one length unit read row by row; nondegenerate plane clear of origin.
 * @returns Dimensionless view factor.
 */
export function sphere_to_triangle(p0: number[][], p1: number[][], p2: number[][]): number {
  return call(() => engine().f64.sphereToTriangle(p0.flat(), p1.flat(), p2.flat()));
}
/** View factor from the crossed-strings rule; resulting factor must be in [0,1].
 * @customfunction CROSSED_STRINGS
 * @param crossed Crossed string length sum in the shared length unit; finite and positive.
 * @param uncrossed Uncrossed string length sum in the shared length unit; finite and positive.
 * @param w1 Source width in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function crossed_strings(crossed: number, uncrossed: number, w1: number): number {
  return call(() => engine().f64.crossedStrings(crossed, uncrossed, w1));
}
/** View factor between equal opposed infinitely long strips.
 * @customfunction PARALLEL_STRIPS
 * @param w Width in the shared length unit; finite and positive.
 * @param h Perpendicular gap in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function parallel_strips(w: number, h: number): number {
  return call(() => engine().f64.parallelStrips(w, h));
}
/** View factor between infinitely long strips sharing an edge.
 * @customfunction STRIPS_COMMON_EDGE
 * @param w1 Source width in the shared length unit; finite and positive.
 * @param w2 Target width in the shared length unit; finite and positive.
 * @param angle Included angle in radians; finite and strictly between 0 and pi.
 * @returns Dimensionless view factor.
 */
export function strips_common_edge(w1: number, w2: number, angle: number): number {
  return call(() => engine().f64.stripsCommonEdge(w1, w2, angle));
}
/** View factor between offset infinitely long parallel strips.
 * @customfunction PARALLEL_STRIPS_OFFSET
 * @param w1 Source width in the shared length unit; finite and positive.
 * @param w2 Target width in the shared length unit; finite and positive.
 * @param s Offset between strip starts in the shared length unit; finite.
 * @param h Perpendicular gap in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function parallel_strips_offset(w1: number, w2: number, s: number, h: number): number {
  return call(() => engine().f64.parallelStripsOffset(w1, w2, s, h));
}
/** View factor between equal infinitely long parallel cylinders.
 * @customfunction PARALLEL_CYLINDERS
 * @param r Radius in the shared length unit; finite and positive.
 * @param d Axis separation in the shared length unit; finite and at least 2*r.
 * @returns Dimensionless view factor.
 */
export function parallel_cylinders(r: number, d: number): number {
  return call(() => engine().f64.parallelCylinders(r, d));
}
/** View factor from the outer cylinder to the concentric inner cylinder.
 * @customfunction CONCENTRIC_CYLINDERS
 * @param r_inner Inner radius in the shared length unit; finite and positive.
 * @param r_outer Outer radius in the shared length unit; finite and greater than r_inner.
 * @returns Dimensionless view factor.
 */
export function concentric_cylinders(r_inner: number, r_outer: number): number {
  return call(() => engine().f64.concentricCylinders(r_inner, r_outer));
}
/** View factor from an infinite plane to a parallel row of tubes.
 * @customfunction PLANE_TO_TUBE_ROW
 * @param d Tube diameter in the shared length unit; finite and positive.
 * @param s Center pitch in the shared length unit; finite and at least d.
 * @returns Dimensionless view factor.
 */
export function plane_to_tube_row(d: number, s: number): number {
  return call(() => engine().f64.planeToTubeRow(d, s));
}
/** View factor from a strip to an infinitely long parallel cylinder.
 * @customfunction STRIP_TO_CYLINDER
 * @param r Radius in the shared length unit; finite and positive.
 * @param b1 Start coordinate from axis projection in the shared length unit; finite.
 * @param b2 End coordinate in the shared length unit; finite and greater than b1.
 * @param c Axis-to-plane distance in the shared length unit; finite and greater than r.
 * @returns Dimensionless view factor.
 */
export function strip_to_cylinder(r: number, b1: number, b2: number, c: number): number {
  return call(() => engine().f64.stripToCylinder(r, b1, b2, c));
}
/** View factor between unequal infinitely long parallel cylinders.
 * @customfunction PARALLEL_CYLINDERS_UNEQUAL
 * @param r1 Source radius in the shared length unit; finite and positive.
 * @param r2 Target radius in the shared length unit; finite and positive.
 * @param d Axis separation in the shared length unit; finite and at least r1+r2.
 * @returns Dimensionless view factor.
 */
export function parallel_cylinders_unequal(r1: number, r2: number, d: number): number {
  return call(() => engine().f64.parallelCylindersUnequal(r1, r2, d));
}
/** View factor from the inner lateral surface of a cone to its base.
 * @customfunction CONE_LATERAL_TO_BASE
 * @param half_angle Half angle in radians; finite and strictly between 0 and pi/2.
 * @returns Dimensionless view factor.
 */
export function cone_lateral_to_base(half_angle: number): number {
  return call(() => engine().f64.coneLateralToBase(half_angle));
}
/** View factor from the inner lateral surface of a cone to itself.
 * @customfunction CONE_LATERAL_TO_LATERAL
 * @param half_angle Half angle in radians; finite and strictly between 0 and pi/2.
 * @returns Dimensionless view factor.
 */
export function cone_lateral_to_lateral(half_angle: number): number {
  return call(() => engine().f64.coneLateralToLateral(half_angle));
}
/** View factor from one end disk of a frustum to its inner lateral surface.
 * @customfunction FRUSTUM_END_TO_LATERAL
 * @param r_end Radius of the source end in the shared length unit; finite and positive.
 * @param r_other Radius of the other end in the shared length unit; finite and positive.
 * @param h Distance between the ends in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function frustum_end_to_lateral(r_end: number, r_other: number, h: number): number {
  return call(() => engine().f64.frustumEndToLateral(r_end, r_other, h));
}
/** View factor from the inner lateral surface of a frustum to one end disk.
 * @customfunction FRUSTUM_LATERAL_TO_END
 * @param r_end Radius of the target end in the shared length unit; finite and positive.
 * @param r_other Radius of the other end in the shared length unit; finite and positive.
 * @param h Distance between the ends in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function frustum_lateral_to_end(r_end: number, r_other: number, h: number): number {
  return call(() => engine().f64.frustumLateralToEnd(r_end, r_other, h));
}
/** View factor from the inner lateral surface of a frustum to itself.
 * @customfunction FRUSTUM_LATERAL_TO_LATERAL
 * @param r1 Radius of one end in the shared length unit; finite and positive.
 * @param r2 Radius of the other end in the shared length unit; finite and positive.
 * @param h Distance between the ends in the shared length unit; finite and positive.
 * @returns Dimensionless view factor.
 */
export function frustum_lateral_to_lateral(r1: number, r2: number, h: number): number {
  return call(() => engine().f64.frustumLateralToLateral(r1, r2, h));
}
