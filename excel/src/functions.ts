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
