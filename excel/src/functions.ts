import { call, engine } from "./engine.ts";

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
