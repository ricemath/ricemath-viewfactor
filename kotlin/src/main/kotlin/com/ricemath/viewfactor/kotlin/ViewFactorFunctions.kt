// DO NOT EDIT: written by tools/gen_kotlin.py from the Java package.
// Change the generator, then run it again.

@file:JvmName("ViewFactorFunctions")

package com.ricemath.viewfactor.kotlin

import com.ricemath.viewfactor.ViewFactor as JavaViewFactor

/**
 * Gives the version text of the C library.
 *
 * C functions: `rm_viewfactor_version`
 *
 * @return the version text
 */
fun version(): String =
    JavaViewFactor.version()

/**
 * You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas.
 *
 * C functions: `rm_viewfactor_reciprocity`
 *
 * @param f12 View factor from surface 1 to surface 2. Finite number from 0 to 1. (no unit)
 * @param a1 Area of surface 1. Finite and greater than 0. (area, any unit; same unit as `a2`)
 * @param a2 Area of surface 2. Finite and greater than 0. (area)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun reciprocity(f12: Double, a1: Double, a2: Double): Double =
    JavaViewFactor.reciprocity(f12, a1, a2)

/**
 * You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas. Uses single precision.
 *
 * C functions: `rm_viewfactor_reciprocity_f32`
 *
 * @param f12 View factor from surface 1 to surface 2. Finite number from 0 to 1. (no unit)
 * @param a1 Area of surface 1. Finite and greater than 0. (area, any unit; same unit as `a2`)
 * @param a2 Area of surface 2. Finite and greater than 0. (area)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun reciprocity(f12: Float, a1: Float, a2: Float): Float =
    JavaViewFactor.reciprocity(f12, a1, a2)

/**
 * How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other.
 *
 * C functions: `rm_viewfactor_parallel_rectangles`
 *
 * @param a First side of both rectangles. Finite and greater than 0. (length, one unit for all lengths)
 * @param b Second side of both rectangles. Finite and greater than 0. (length, one unit for all lengths)
 * @param c Distance between the two rectangles. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun parallelRectangles(a: Double, b: Double, c: Double): Double =
    JavaViewFactor.parallelRectangles(a, b, c)

/**
 * How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other. Uses single precision.
 *
 * C functions: `rm_viewfactor_parallel_rectangles_f32`
 *
 * @param a First side of both rectangles. Finite and greater than 0. (length, one unit for all lengths)
 * @param b Second side of both rectangles. Finite and greater than 0. (length, one unit for all lengths)
 * @param c Distance between the two rectangles. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun parallelRectangles(a: Float, b: Float, c: Float): Float =
    JavaViewFactor.parallelRectangles(a, b, c)

/**
 * How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box.
 *
 * C functions: `rm_viewfactor_perpendicular_rectangles`
 *
 * @param w Width of the first rectangle, across the shared edge. Finite and greater than 0. (length, one unit for all lengths)
 * @param h Height of the second rectangle, away from the shared edge. Finite and greater than 0. (length, one unit for all lengths)
 * @param l Length of the shared edge. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun perpendicularRectangles(w: Double, h: Double, l: Double): Double =
    JavaViewFactor.perpendicularRectangles(w, h, l)

/**
 * How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box. Uses single precision.
 *
 * C functions: `rm_viewfactor_perpendicular_rectangles_f32`
 *
 * @param w Width of the first rectangle, across the shared edge. Finite and greater than 0. (length, one unit for all lengths)
 * @param h Height of the second rectangle, away from the shared edge. Finite and greater than 0. (length, one unit for all lengths)
 * @param l Length of the shared edge. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun perpendicularRectangles(w: Float, h: Float, l: Float): Float =
    JavaViewFactor.perpendicularRectangles(w, h, l)

/**
 * How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target.
 *
 * C functions: `rm_viewfactor_coaxial_disks`
 *
 * @param r1 Radius of the first disk. Finite and greater than 0. (length, one unit for all lengths)
 * @param r2 Radius of the second disk. Finite and greater than 0. (length, one unit for all lengths)
 * @param h Distance between the two disks. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun coaxialDisks(r1: Double, r2: Double, h: Double): Double =
    JavaViewFactor.coaxialDisks(r1, r2, h)

/**
 * How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target. Uses single precision.
 *
 * C functions: `rm_viewfactor_coaxial_disks_f32`
 *
 * @param r1 Radius of the first disk. Finite and greater than 0. (length, one unit for all lengths)
 * @param r2 Radius of the second disk. Finite and greater than 0. (length, one unit for all lengths)
 * @param h Distance between the two disks. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun coaxialDisks(r1: Float, r2: Float, h: Float): Float =
    JavaViewFactor.coaxialDisks(r1, r2, h)

/**
 * How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle.
 *
 * C functions: `rm_viewfactor_disk_to_coaxial_annulus`
 *
 * @param r1 Radius of the disk. Finite and greater than 0. (length, one unit for all lengths)
 * @param r_inner Inner radius of the ring. Finite and at least 0. (length, same unit)
 * @param r_outer Outer radius of the ring. Finite, greater than 0 and greater than `r_inner`. (length, one unit for all lengths)
 * @param h Distance between the disk and the ring. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun diskToCoaxialAnnulus(r1: Double, r_inner: Double, r_outer: Double, h: Double): Double =
    JavaViewFactor.diskToCoaxialAnnulus(r1, r_inner, r_outer, h)

/**
 * How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle. Uses single precision.
 *
 * C functions: `rm_viewfactor_disk_to_coaxial_annulus_f32`
 *
 * @param r1 Radius of the disk. Finite and greater than 0. (length, one unit for all lengths)
 * @param r_inner Inner radius of the ring. Finite and at least 0. (length, same unit)
 * @param r_outer Outer radius of the ring. Finite, greater than 0 and greater than `r_inner`. (length, one unit for all lengths)
 * @param h Distance between the disk and the ring. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun diskToCoaxialAnnulus(r1: Float, r_inner: Float, r_outer: Float, h: Float): Float =
    JavaViewFactor.diskToCoaxialAnnulus(r1, r_inner, r_outer, h)

/**
 * How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity.
 *
 * C functions: `rm_viewfactor_cylinder_end_to_end`
 *
 * @param r Radius of the cylinder. Finite and greater than 0. (length, one unit for all lengths)
 * @param h Height of the cylinder (distance between the two end disks). Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun cylinderEndToEnd(r: Double, h: Double): Double =
    JavaViewFactor.cylinderEndToEnd(r, h)

/**
 * How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity. Uses single precision.
 *
 * C functions: `rm_viewfactor_cylinder_end_to_end_f32`
 *
 * @param r Radius of the cylinder. Finite and greater than 0. (length, one unit for all lengths)
 * @param h Height of the cylinder (distance between the two end disks). Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun cylinderEndToEnd(r: Float, h: Float): Float =
    JavaViewFactor.cylinderEndToEnd(r, h)

/**
 * How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall.
 *
 * C functions: `rm_viewfactor_cylinder_end_to_side`
 *
 * @param r Radius of the cylinder. Finite and greater than 0. (length, one unit for all lengths)
 * @param h Height of the cylinder (distance between the two end disks). Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun cylinderEndToSide(r: Double, h: Double): Double =
    JavaViewFactor.cylinderEndToSide(r, h)

/**
 * How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall. Uses single precision.
 *
 * C functions: `rm_viewfactor_cylinder_end_to_side_f32`
 *
 * @param r Radius of the cylinder. Finite and greater than 0. (length, one unit for all lengths)
 * @param h Height of the cylinder (distance between the two end disks). Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun cylinderEndToSide(r: Float, h: Float): Float =
    JavaViewFactor.cylinderEndToSide(r, h)

/**
 * How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction.
 *
 * C functions: `rm_viewfactor_cylinder_side_to_end`
 *
 * @param r Radius of the cylinder. Finite and greater than 0. (length, one unit for all lengths)
 * @param h Height of the cylinder (distance between the two end disks). Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun cylinderSideToEnd(r: Double, h: Double): Double =
    JavaViewFactor.cylinderSideToEnd(r, h)

/**
 * How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction. Uses single precision.
 *
 * C functions: `rm_viewfactor_cylinder_side_to_end_f32`
 *
 * @param r Radius of the cylinder. Finite and greater than 0. (length, one unit for all lengths)
 * @param h Height of the cylinder (distance between the two end disks). Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun cylinderSideToEnd(r: Float, h: Float): Float =
    JavaViewFactor.cylinderSideToEnd(r, h)

/**
 * How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can.
 *
 * C functions: `rm_viewfactor_cylinder_side_to_self`
 *
 * @param r Radius of the cylinder. Finite and greater than 0. (length, one unit for all lengths)
 * @param h Height of the cylinder (distance between the two end disks). Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun cylinderSideToSelf(r: Double, h: Double): Double =
    JavaViewFactor.cylinderSideToSelf(r, h)

/**
 * How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can. Uses single precision.
 *
 * C functions: `rm_viewfactor_cylinder_side_to_self_f32`
 *
 * @param r Radius of the cylinder. Finite and greater than 0. (length, one unit for all lengths)
 * @param h Height of the cylinder (distance between the two end disks). Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun cylinderSideToSelf(r: Float, h: Float): Float =
    JavaViewFactor.cylinderSideToSelf(r, h)

/**
 * How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target.
 *
 * C functions: `rm_viewfactor_sphere_to_coaxial_disk`
 *
 * @param r Radius of the disk. Finite and greater than 0. (length, one unit for all lengths)
 * @param h Distance from the centre of the sphere to the plane of the disk. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun sphereToCoaxialDisk(r: Double, h: Double): Double =
    JavaViewFactor.sphereToCoaxialDisk(r, h)

/**
 * How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target. Uses single precision.
 *
 * C functions: `rm_viewfactor_sphere_to_coaxial_disk_f32`
 *
 * @param r Radius of the disk. Finite and greater than 0. (length, one unit for all lengths)
 * @param h Distance from the centre of the sphere to the plane of the disk. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun sphereToCoaxialDisk(r: Float, h: Float): Float =
    JavaViewFactor.sphereToCoaxialDisk(r, h)

/**
 * How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre.
 *
 * C functions: `rm_viewfactor_sphere_to_rectangle_corner`
 *
 * @param a First side of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
 * @param b Second side of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
 * @param h Distance from the centre of the sphere to the plane of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun sphereToRectangleCorner(a: Double, b: Double, h: Double): Double =
    JavaViewFactor.sphereToRectangleCorner(a, b, h)

/**
 * How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre. Uses single precision.
 *
 * C functions: `rm_viewfactor_sphere_to_rectangle_corner_f32`
 *
 * @param a First side of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
 * @param b Second side of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
 * @param h Distance from the centre of the sphere to the plane of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun sphereToRectangleCorner(a: Float, b: Float, h: Float): Float =
    JavaViewFactor.sphereToRectangleCorner(a, b, h)

/**
 * How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell.
 *
 * C functions: `rm_viewfactor_concentric_spheres`
 *
 * @param r_inner Radius of the inner sphere. Finite and greater than 0. (length, one unit for all lengths)
 * @param r_outer Radius of the outer sphere. Finite, greater than 0 and greater than `r_inner`. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun concentricSpheres(r_inner: Double, r_outer: Double): Double =
    JavaViewFactor.concentricSpheres(r_inner, r_outer)

/**
 * How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell. Uses single precision.
 *
 * C functions: `rm_viewfactor_concentric_spheres_f32`
 *
 * @param r_inner Radius of the inner sphere. Finite and greater than 0. (length, one unit for all lengths)
 * @param r_outer Radius of the outer sphere. Finite, greater than 0 and greater than `r_inner`. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun concentricSpheres(r_inner: Float, r_outer: Float): Float =
    JavaViewFactor.concentricSpheres(r_inner, r_outer)

/**
 * How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides.
 *
 * C functions: `rm_viewfactor_crossed_strings`
 *
 * @param crossed Sum of the lengths of the two crossed strings. Finite and greater than 0. (length, one unit for all lengths)
 * @param uncrossed Sum of the lengths of the two uncrossed strings. Finite and greater than 0. (length, one unit for all lengths)
 * @param w1 Width of the first strip. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun crossedStrings(crossed: Double, uncrossed: Double, w1: Double): Double =
    JavaViewFactor.crossedStrings(crossed, uncrossed, w1)

/**
 * How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides. Uses single precision.
 *
 * C functions: `rm_viewfactor_crossed_strings_f32`
 *
 * @param crossed Sum of the lengths of the two crossed strings. Finite and greater than 0. (length, one unit for all lengths)
 * @param uncrossed Sum of the lengths of the two uncrossed strings. Finite and greater than 0. (length, one unit for all lengths)
 * @param w1 Width of the first strip. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun crossedStrings(crossed: Float, uncrossed: Float, w1: Float): Float =
    JavaViewFactor.crossedStrings(crossed, uncrossed, w1)

/**
 * How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width.
 *
 * C functions: `rm_viewfactor_parallel_strips`
 *
 * @param w Width of both strips. Finite and greater than 0. (length, one unit for all lengths)
 * @param h Distance between the strips. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun parallelStrips(w: Double, h: Double): Double =
    JavaViewFactor.parallelStrips(w, h)

/**
 * How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width. Uses single precision.
 *
 * C functions: `rm_viewfactor_parallel_strips_f32`
 *
 * @param w Width of both strips. Finite and greater than 0. (length, one unit for all lengths)
 * @param h Distance between the strips. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun parallelStrips(w: Float, h: Float): Float =
    JavaViewFactor.parallelStrips(w, h)

/**
 * How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof.
 *
 * C functions: `rm_viewfactor_strips_common_edge`
 *
 * @param w1 Width of the first strip. Finite and greater than 0. (length, one unit for all lengths)
 * @param w2 Width of the second strip. Finite and greater than 0. (length, one unit for all lengths)
 * @param angle Angle between the two strips. Finite, greater than 0 and less than pi. (radian)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun stripsCommonEdge(w1: Double, w2: Double, angle: Double): Double =
    JavaViewFactor.stripsCommonEdge(w1, w2, angle)

/**
 * How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof. Uses single precision.
 *
 * C functions: `rm_viewfactor_strips_common_edge_f32`
 *
 * @param w1 Width of the first strip. Finite and greater than 0. (length, one unit for all lengths)
 * @param w2 Width of the second strip. Finite and greater than 0. (length, one unit for all lengths)
 * @param angle Angle between the two strips. Finite, greater than 0 and less than pi. (radian)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun stripsCommonEdge(w1: Float, w2: Float, angle: Float): Float =
    JavaViewFactor.stripsCommonEdge(w1, w2, angle)

/**
 * How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips.
 *
 * C functions: `rm_viewfactor_parallel_strips_offset`
 *
 * @param w1 Width of the first strip. Finite and greater than 0. (length, one unit for all lengths)
 * @param w2 Width of the second strip. Finite and greater than 0. (length, one unit for all lengths)
 * @param s Sideways shift of the start of the second strip; it can be negative. Finite number, any sign. (length, same unit as the other lengths)
 * @param h Distance between the strips. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun parallelStripsOffset(w1: Double, w2: Double, s: Double, h: Double): Double =
    JavaViewFactor.parallelStripsOffset(w1, w2, s, h)

/**
 * How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips. Uses single precision.
 *
 * C functions: `rm_viewfactor_parallel_strips_offset_f32`
 *
 * @param w1 Width of the first strip. Finite and greater than 0. (length, one unit for all lengths)
 * @param w2 Width of the second strip. Finite and greater than 0. (length, one unit for all lengths)
 * @param s Sideways shift of the start of the second strip; it can be negative. Finite number, any sign. (length, same unit as the other lengths)
 * @param h Distance between the strips. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun parallelStripsOffset(w1: Float, w2: Float, s: Float, h: Float): Float =
    JavaViewFactor.parallelStripsOffset(w1, w2, s, h)

/**
 * How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side.
 *
 * C functions: `rm_viewfactor_parallel_cylinders`
 *
 * @param r Radius of both cylinders. Finite and greater than 0. (length, one unit for all lengths)
 * @param d Distance between the two axes. Finite and at least `2 r` (the pipes may touch, but not overlap). (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun parallelCylinders(r: Double, d: Double): Double =
    JavaViewFactor.parallelCylinders(r, d)

/**
 * How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side. Uses single precision.
 *
 * C functions: `rm_viewfactor_parallel_cylinders_f32`
 *
 * @param r Radius of both cylinders. Finite and greater than 0. (length, one unit for all lengths)
 * @param d Distance between the two axes. Finite and at least `2 r` (the pipes may touch, but not overlap). (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun parallelCylinders(r: Float, d: Float): Float =
    JavaViewFactor.parallelCylinders(r, d)

/**
 * How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe.
 *
 * C functions: `rm_viewfactor_concentric_cylinders`
 *
 * @param r_inner Radius of the inner cylinder. Finite and greater than 0. (length, one unit for all lengths)
 * @param r_outer Radius of the outer cylinder. Finite, greater than 0 and greater than `r_inner`. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun concentricCylinders(r_inner: Double, r_outer: Double): Double =
    JavaViewFactor.concentricCylinders(r_inner, r_outer)

/**
 * How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe. Uses single precision.
 *
 * C functions: `rm_viewfactor_concentric_cylinders_f32`
 *
 * @param r_inner Radius of the inner cylinder. Finite and greater than 0. (length, one unit for all lengths)
 * @param r_outer Radius of the outer cylinder. Finite, greater than 0 and greater than `r_inner`. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun concentricCylinders(r_inner: Float, r_outer: Float): Float =
    JavaViewFactor.concentricCylinders(r_inner, r_outer)

/**
 * How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger.
 *
 * C functions: `rm_viewfactor_plane_to_tube_row`
 *
 * @param d Outer diameter of one tube. Finite and greater than 0. (length, one unit for all lengths)
 * @param s Distance between the centres of two next tubes (the pitch). Finite and at least `d`. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun planeToTubeRow(d: Double, s: Double): Double =
    JavaViewFactor.planeToTubeRow(d, s)

/**
 * How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger. Uses single precision.
 *
 * C functions: `rm_viewfactor_plane_to_tube_row_f32`
 *
 * @param d Outer diameter of one tube. Finite and greater than 0. (length, one unit for all lengths)
 * @param s Distance between the centres of two next tubes (the pitch). Finite and at least `d`. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun planeToTubeRow(d: Float, s: Float): Float =
    JavaViewFactor.planeToTubeRow(d, s)

/**
 * How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees.
 *
 * C functions: `rm_viewfactor_strip_to_cylinder`
 *
 * @param r Radius of the cylinder. Finite and greater than 0. (length, one unit for all lengths)
 * @param b1 Start of the strip, measured on the plane from the foot of the pipe axis. Finite number, any sign. (length, same unit as the other lengths)
 * @param b2 End of the strip. Finite and greater than `b1`. (length, same unit as the other lengths)
 * @param c Distance from the pipe axis to the plane. Finite and greater than `r`. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun stripToCylinder(r: Double, b1: Double, b2: Double, c: Double): Double =
    JavaViewFactor.stripToCylinder(r, b1, b2, c)

/**
 * How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees. Uses single precision.
 *
 * C functions: `rm_viewfactor_strip_to_cylinder_f32`
 *
 * @param r Radius of the cylinder. Finite and greater than 0. (length, one unit for all lengths)
 * @param b1 Start of the strip, measured on the plane from the foot of the pipe axis. Finite number, any sign. (length, same unit as the other lengths)
 * @param b2 End of the strip. Finite and greater than `b1`. (length, same unit as the other lengths)
 * @param c Distance from the pipe axis to the plane. Finite and greater than `r`. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun stripToCylinder(r: Float, b1: Float, b2: Float, c: Float): Float =
    JavaViewFactor.stripToCylinder(r, b1, b2, c)

/**
 * How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall.
 *
 * C functions: `rm_viewfactor_element_to_parallel_rectangle`
 *
 * @param a First side of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
 * @param b Second side of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
 * @param c Distance from the patch to the plane of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun elementToParallelRectangle(a: Double, b: Double, c: Double): Double =
    JavaViewFactor.elementToParallelRectangle(a, b, c)

/**
 * How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall. Uses single precision.
 *
 * C functions: `rm_viewfactor_element_to_parallel_rectangle_f32`
 *
 * @param a First side of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
 * @param b Second side of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
 * @param c Distance from the patch to the plane of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun elementToParallelRectangle(a: Float, b: Float, c: Float): Float =
    JavaViewFactor.elementToParallelRectangle(a, b, c)

/**
 * How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall.
 *
 * C functions: `rm_viewfactor_element_to_perpendicular_rectangle`
 *
 * @param a Length of the rectangle side that lies in the plane of the patch. Finite and greater than 0. (length, one unit for all lengths)
 * @param b Height of the rectangle, away from the plane of the patch. Finite and greater than 0. (length, one unit for all lengths)
 * @param c Distance from the patch to the plane of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun elementToPerpendicularRectangle(a: Double, b: Double, c: Double): Double =
    JavaViewFactor.elementToPerpendicularRectangle(a, b, c)

/**
 * How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall. Uses single precision.
 *
 * C functions: `rm_viewfactor_element_to_perpendicular_rectangle_f32`
 *
 * @param a Length of the rectangle side that lies in the plane of the patch. Finite and greater than 0. (length, one unit for all lengths)
 * @param b Height of the rectangle, away from the plane of the patch. Finite and greater than 0. (length, one unit for all lengths)
 * @param c Distance from the patch to the plane of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun elementToPerpendicularRectangle(a: Float, b: Float, c: Float): Float =
    JavaViewFactor.elementToPerpendicularRectangle(a, b, c)

/**
 * How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window.
 *
 * C functions: `rm_viewfactor_element_to_coaxial_disk`
 *
 * @param r Radius of the disk. Finite and greater than 0. (length, one unit for all lengths)
 * @param h Distance from the patch to the disk. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun elementToCoaxialDisk(r: Double, h: Double): Double =
    JavaViewFactor.elementToCoaxialDisk(r, h)

/**
 * How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window. Uses single precision.
 *
 * C functions: `rm_viewfactor_element_to_coaxial_disk_f32`
 *
 * @param r Radius of the disk. Finite and greater than 0. (length, one unit for all lengths)
 * @param h Distance from the patch to the disk. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun elementToCoaxialDisk(r: Float, h: Float): Float =
    JavaViewFactor.elementToCoaxialDisk(r, h)

/**
 * How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank.
 *
 * C functions: `rm_viewfactor_element_to_sphere`
 *
 * @param r Radius of the sphere. Finite and greater than 0. (length, one unit for all lengths)
 * @param d Distance from the patch to the centre of the sphere. Finite and greater than (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun elementToSphere(r: Double, d: Double): Double =
    JavaViewFactor.elementToSphere(r, d)

/**
 * How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank. Uses single precision.
 *
 * C functions: `rm_viewfactor_element_to_sphere_f32`
 *
 * @param r Radius of the sphere. Finite and greater than 0. (length, one unit for all lengths)
 * @param d Distance from the patch to the centre of the sphere. Finite and greater than (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun elementToSphere(r: Float, d: Float): Float =
    JavaViewFactor.elementToSphere(r, d)

/**
 * How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles.
 *
 * C functions: `rm_viewfactor_parallel_rectangles_offset`
 *
 * @param r1 A rectangle with the sides x0, x1, y0 and y1.
 * @param r2 A rectangle with the sides x0, x1, y0 and y1.
 * @param z Distance between the two planes. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun parallelRectanglesOffset(r1: Rect, r2: Rect, z: Double): Double =
    JavaViewFactor.parallelRectanglesOffset(r1, r2, z)

/**
 * How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles. Uses single precision.
 *
 * C functions: `rm_viewfactor_parallel_rectangles_offset_f32`
 *
 * @param r1 A rectangle with the sides x0, x1, y0 and y1.
 * @param r2 A rectangle with the sides x0, x1, y0 and y1.
 * @param z Distance between the two planes. Finite and greater than 0. (length, one unit for all lengths)
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun parallelRectanglesOffset(r1: RectF32, r2: RectF32, z: Float): Float =
    JavaViewFactor.parallelRectanglesOffset(r1, r2, z)

/**
 * You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left.
 *
 * C functions: `rm_viewfactor_summation_remainder`
 *
 * @param known The known view factors of one surface to the other surfaces.
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun summationRemainder(known: DoubleArray): Double =
    JavaViewFactor.summationRemainder(known)

/**
 * You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left. Uses single precision.
 *
 * C functions: `rm_viewfactor_summation_remainder_f32`
 *
 * @param known The known view factors of one surface to the other surfaces.
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun summationRemainder(known: FloatArray): Float =
    JavaViewFactor.summationRemainder(known)

/**
 * The view factor from the concave outer side to the convex inner side of equal-length coaxial cylinders.
 *
 * C functions: `rm_viewfactor_coaxial_cylinders_outer_to_inner`
 *
 * @param r_inner the value of r_inner, see the page of the library
 * @param r_outer the value of r_outer, see the page of the library
 * @param l the value of l, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun coaxialCylindersOuterToInner(r_inner: Double, r_outer: Double, l: Double): Double =
    JavaViewFactor.coaxialCylindersOuterToInner(r_inner, r_outer, l)

/**
 * The view factor from the concave outer side to the convex inner side of equal-length coaxial cylinders. Uses single precision.
 *
 * C functions: `rm_viewfactor_coaxial_cylinders_outer_to_inner_f32`
 *
 * @param r_inner the value of r_inner, see the page of the library
 * @param r_outer the value of r_outer, see the page of the library
 * @param l the value of l, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun coaxialCylindersOuterToInner(r_inner: Float, r_outer: Float, l: Float): Float =
    JavaViewFactor.coaxialCylindersOuterToInner(r_inner, r_outer, l)

/**
 * The view factor from the convex inner side to the concave outer side of equal-length coaxial cylinders.
 *
 * C functions: `rm_viewfactor_coaxial_cylinders_inner_to_outer`
 *
 * @param r_inner the value of r_inner, see the page of the library
 * @param r_outer the value of r_outer, see the page of the library
 * @param l the value of l, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun coaxialCylindersInnerToOuter(r_inner: Double, r_outer: Double, l: Double): Double =
    JavaViewFactor.coaxialCylindersInnerToOuter(r_inner, r_outer, l)

/**
 * The view factor from the convex inner side to the concave outer side of equal-length coaxial cylinders. Uses single precision.
 *
 * C functions: `rm_viewfactor_coaxial_cylinders_inner_to_outer_f32`
 *
 * @param r_inner the value of r_inner, see the page of the library
 * @param r_outer the value of r_outer, see the page of the library
 * @param l the value of l, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun coaxialCylindersInnerToOuter(r_inner: Float, r_outer: Float, l: Float): Float =
    JavaViewFactor.coaxialCylindersInnerToOuter(r_inner, r_outer, l)

/**
 * The view factor from the concave outer side to itself of equal-length coaxial cylinders.
 *
 * C functions: `rm_viewfactor_coaxial_cylinders_outer_to_self`
 *
 * @param r_inner the value of r_inner, see the page of the library
 * @param r_outer the value of r_outer, see the page of the library
 * @param l the value of l, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun coaxialCylindersOuterToSelf(r_inner: Double, r_outer: Double, l: Double): Double =
    JavaViewFactor.coaxialCylindersOuterToSelf(r_inner, r_outer, l)

/**
 * The view factor from the concave outer side to itself of equal-length coaxial cylinders. Uses single precision.
 *
 * C functions: `rm_viewfactor_coaxial_cylinders_outer_to_self_f32`
 *
 * @param r_inner the value of r_inner, see the page of the library
 * @param r_outer the value of r_outer, see the page of the library
 * @param l the value of l, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun coaxialCylindersOuterToSelf(r_inner: Float, r_outer: Float, l: Float): Float =
    JavaViewFactor.coaxialCylindersOuterToSelf(r_inner, r_outer, l)

/**
 * The view factor from the concave outer side to one end annulus of equal-length coaxial cylinders.
 *
 * C functions: `rm_viewfactor_coaxial_cylinders_outer_to_end`
 *
 * @param r_inner the value of r_inner, see the page of the library
 * @param r_outer the value of r_outer, see the page of the library
 * @param l the value of l, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun coaxialCylindersOuterToEnd(r_inner: Double, r_outer: Double, l: Double): Double =
    JavaViewFactor.coaxialCylindersOuterToEnd(r_inner, r_outer, l)

/**
 * The view factor from the concave outer side to one end annulus of equal-length coaxial cylinders. Uses single precision.
 *
 * C functions: `rm_viewfactor_coaxial_cylinders_outer_to_end_f32`
 *
 * @param r_inner the value of r_inner, see the page of the library
 * @param r_outer the value of r_outer, see the page of the library
 * @param l the value of l, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun coaxialCylindersOuterToEnd(r_inner: Float, r_outer: Float, l: Float): Float =
    JavaViewFactor.coaxialCylindersOuterToEnd(r_inner, r_outer, l)

/**
 * View factor from a coaxial parallel annulus to a disk.
 *
 * C functions: `rm_viewfactor_annulus_to_coaxial_disk`
 *
 * @param r_inner the value of r_inner, see the page of the library
 * @param r_outer the value of r_outer, see the page of the library
 * @param r2 the value of r2, see the page of the library
 * @param h the value of h, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun annulusToCoaxialDisk(r_inner: Double, r_outer: Double, r2: Double, h: Double): Double =
    JavaViewFactor.annulusToCoaxialDisk(r_inner, r_outer, r2, h)

/**
 * View factor from a coaxial parallel annulus to a disk. Uses single precision.
 *
 * C functions: `rm_viewfactor_annulus_to_coaxial_disk_f32`
 *
 * @param r_inner the value of r_inner, see the page of the library
 * @param r_outer the value of r_outer, see the page of the library
 * @param r2 the value of r2, see the page of the library
 * @param h the value of h, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun annulusToCoaxialDisk(r_inner: Float, r_outer: Float, r2: Float, h: Float): Float =
    JavaViewFactor.annulusToCoaxialDisk(r_inner, r_outer, r2, h)

/**
 * View factor between coaxial parallel annuli, using disk superposition and reciprocity.
 *
 * C functions: `rm_viewfactor_annulus_to_coaxial_annulus`
 *
 * @param r1_inner the value of r1_inner, see the page of the library
 * @param r1_outer the value of r1_outer, see the page of the library
 * @param r2_inner the value of r2_inner, see the page of the library
 * @param r2_outer the value of r2_outer, see the page of the library
 * @param h the value of h, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun annulusToCoaxialAnnulus(r1_inner: Double, r1_outer: Double, r2_inner: Double, r2_outer: Double, h: Double): Double =
    JavaViewFactor.annulusToCoaxialAnnulus(r1_inner, r1_outer, r2_inner, r2_outer, h)

/**
 * View factor between coaxial parallel annuli, using disk superposition and reciprocity. Uses single precision.
 *
 * C functions: `rm_viewfactor_annulus_to_coaxial_annulus_f32`
 *
 * @param r1_inner the value of r1_inner, see the page of the library
 * @param r1_outer the value of r1_outer, see the page of the library
 * @param r2_inner the value of r2_inner, see the page of the library
 * @param r2_outer the value of r2_outer, see the page of the library
 * @param h the value of h, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun annulusToCoaxialAnnulus(r1_inner: Float, r1_outer: Float, r2_inner: Float, r2_outer: Float, h: Float): Float =
    JavaViewFactor.annulusToCoaxialAnnulus(r1_inner, r1_outer, r2_inner, r2_outer, h)

/**
 * View factor from the origin, normal +z, to a rectangle in the plane `z = c`.
 *
 * C functions: `rm_viewfactor_element_to_parallel_rectangle_offset`
 *
 * @param x0 the value of x0, see the page of the library
 * @param x1 the value of x1, see the page of the library
 * @param y0 the value of y0, see the page of the library
 * @param y1 the value of y1, see the page of the library
 * @param c the value of c, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun elementToParallelRectangleOffset(x0: Double, x1: Double, y0: Double, y1: Double, c: Double): Double =
    JavaViewFactor.elementToParallelRectangleOffset(x0, x1, y0, y1, c)

/**
 * View factor from the origin, normal +z, to a rectangle in the plane `z = c`. Uses single precision.
 *
 * C functions: `rm_viewfactor_element_to_parallel_rectangle_offset_f32`
 *
 * @param x0 the value of x0, see the page of the library
 * @param x1 the value of x1, see the page of the library
 * @param y0 the value of y0, see the page of the library
 * @param y1 the value of y1, see the page of the library
 * @param c the value of c, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun elementToParallelRectangleOffset(x0: Float, x1: Float, y0: Float, y1: Float, c: Float): Float =
    JavaViewFactor.elementToParallelRectangleOffset(x0, x1, y0, y1, c)

/**
 * View factor from the origin, normal +z, to a rectangle facing it in `x = d &gt; 0`.
 *
 * C functions: `rm_viewfactor_element_to_perpendicular_rectangle_offset`
 *
 * @param d the value of d, see the page of the library
 * @param y0 the value of y0, see the page of the library
 * @param y1 the value of y1, see the page of the library
 * @param z0 the value of z0, see the page of the library
 * @param z1 the value of z1, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun elementToPerpendicularRectangleOffset(d: Double, y0: Double, y1: Double, z0: Double, z1: Double): Double =
    JavaViewFactor.elementToPerpendicularRectangleOffset(d, y0, y1, z0, z1)

/**
 * View factor from the origin, normal +z, to a rectangle facing it in `x = d &gt; 0`. Uses single precision.
 *
 * C functions: `rm_viewfactor_element_to_perpendicular_rectangle_offset_f32`
 *
 * @param d the value of d, see the page of the library
 * @param y0 the value of y0, see the page of the library
 * @param y1 the value of y1, see the page of the library
 * @param z0 the value of z0, see the page of the library
 * @param z1 the value of z1, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun elementToPerpendicularRectangleOffset(d: Float, y0: Float, y1: Float, z0: Float, z1: Float): Float =
    JavaViewFactor.elementToPerpendicularRectangleOffset(d, y0, y1, z0, z1)

/**
 * View factor to a parallel disk of radius `r`, height `h`, and axis offset `e`.
 *
 * C functions: `rm_viewfactor_element_to_parallel_disk_offset`
 *
 * @param r the value of r, see the page of the library
 * @param h the value of h, see the page of the library
 * @param e the value of e, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun elementToParallelDiskOffset(r: Double, h: Double, e: Double): Double =
    JavaViewFactor.elementToParallelDiskOffset(r, h, e)

/**
 * View factor to a parallel disk of radius `r`, height `h`, and axis offset `e`. Uses single precision.
 *
 * C functions: `rm_viewfactor_element_to_parallel_disk_offset_f32`
 *
 * @param r the value of r, see the page of the library
 * @param h the value of h, see the page of the library
 * @param e the value of e, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun elementToParallelDiskOffset(r: Float, h: Float, e: Float): Float =
    JavaViewFactor.elementToParallelDiskOffset(r, h, e)

/**
 * View factor to a parallel annulus with radii `r_inner &lt; r_outer` and offset `e`.
 *
 * C functions: `rm_viewfactor_element_to_parallel_annulus_offset`
 *
 * @param r_inner the value of r_inner, see the page of the library
 * @param r_outer the value of r_outer, see the page of the library
 * @param h the value of h, see the page of the library
 * @param e the value of e, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun elementToParallelAnnulusOffset(r_inner: Double, r_outer: Double, h: Double, e: Double): Double =
    JavaViewFactor.elementToParallelAnnulusOffset(r_inner, r_outer, h, e)

/**
 * View factor to a parallel annulus with radii `r_inner &lt; r_outer` and offset `e`. Uses single precision.
 *
 * C functions: `rm_viewfactor_element_to_parallel_annulus_offset_f32`
 *
 * @param r_inner the value of r_inner, see the page of the library
 * @param r_outer the value of r_outer, see the page of the library
 * @param h the value of h, see the page of the library
 * @param e the value of e, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun elementToParallelAnnulusOffset(r_inner: Float, r_outer: Float, h: Float, e: Float): Float =
    JavaViewFactor.elementToParallelAnnulusOffset(r_inner, r_outer, h, e)

/**
 * View factor between perpendicular rectangles with parallel edges.
 *
 * C functions: `rm_viewfactor_perpendicular_rectangles_offset`
 *
 * @param r1 A rectangle with the sides x0, x1, y0 and y1.
 * @param r2 A rectangle with the sides x0, x1, y0 and y1.
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun perpendicularRectanglesOffset(r1: Rect, r2: Rect): Double =
    JavaViewFactor.perpendicularRectanglesOffset(r1, r2)

/**
 * View factor between perpendicular rectangles with parallel edges. Uses single precision.
 *
 * C functions: `rm_viewfactor_perpendicular_rectangles_offset_f32`
 *
 * @param r1 A rectangle with the sides x0, x1, y0 and y1.
 * @param r2 A rectangle with the sides x0, x1, y0 and y1.
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun perpendicularRectanglesOffset(r1: RectF32, r2: RectF32): Float =
    JavaViewFactor.perpendicularRectanglesOffset(r1, r2)

/**
 * Gray diffuse two-surface enclosure exchange factor, normalized to area `a1`.
 *
 * C functions: `rm_viewfactor_two_surface_exchange`
 *
 * @param e1 the value of e1, see the page of the library
 * @param e2 the value of e2, see the page of the library
 * @param a1 the value of a1, see the page of the library
 * @param a2 the value of a2, see the page of the library
 * @param f12 the value of f12, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun twoSurfaceExchange(e1: Double, e2: Double, a1: Double, a2: Double, f12: Double): Double =
    JavaViewFactor.twoSurfaceExchange(e1, e2, a1, a2, f12)

/**
 * Gray diffuse two-surface enclosure exchange factor, normalized to area `a1`. Uses single precision.
 *
 * C functions: `rm_viewfactor_two_surface_exchange_f32`
 *
 * @param e1 the value of e1, see the page of the library
 * @param e2 the value of e2, see the page of the library
 * @param a1 the value of a1, see the page of the library
 * @param a2 the value of a2, see the page of the library
 * @param f12 the value of f12, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun twoSurfaceExchange(e1: Float, e2: Float, a1: Float, a2: Float, f12: Float): Float =
    JavaViewFactor.twoSurfaceExchange(e1, e2, a1, a2, f12)

/**
 * Exchange between two gray diffuse surfaces with a third, adiabatic surface.
 *
 * C functions: `rm_viewfactor_reradiating_exchange`
 *
 * @param e1 the value of e1, see the page of the library
 * @param e2 the value of e2, see the page of the library
 * @param a1 the value of a1, see the page of the library
 * @param a2 the value of a2, see the page of the library
 * @param f12 the value of f12, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun reradiatingExchange(e1: Double, e2: Double, a1: Double, a2: Double, f12: Double): Double =
    JavaViewFactor.reradiatingExchange(e1, e2, a1, a2, f12)

/**
 * Exchange between two gray diffuse surfaces with a third, adiabatic surface. Uses single precision.
 *
 * C functions: `rm_viewfactor_reradiating_exchange_f32`
 *
 * @param e1 the value of e1, see the page of the library
 * @param e2 the value of e2, see the page of the library
 * @param a1 the value of a1, see the page of the library
 * @param a2 the value of a2, see the page of the library
 * @param f12 the value of f12, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun reradiatingExchange(e1: Float, e2: Float, a1: Float, a2: Float, f12: Float): Float =
    JavaViewFactor.reradiatingExchange(e1, e2, a1, a2, f12)

/**
 * Sphere at the origin to a rectangle in the plane `z = h`.
 *
 * C functions: `rm_viewfactor_sphere_to_parallel_rectangle_offset`
 *
 * @param x0 the value of x0, see the page of the library
 * @param x1 the value of x1, see the page of the library
 * @param y0 the value of y0, see the page of the library
 * @param y1 the value of y1, see the page of the library
 * @param h the value of h, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun sphereToParallelRectangleOffset(x0: Double, x1: Double, y0: Double, y1: Double, h: Double): Double =
    JavaViewFactor.sphereToParallelRectangleOffset(x0, x1, y0, y1, h)

/**
 * Sphere at the origin to a rectangle in the plane `z = h`. Uses single precision.
 *
 * C functions: `rm_viewfactor_sphere_to_parallel_rectangle_offset_f32`
 *
 * @param x0 the value of x0, see the page of the library
 * @param x1 the value of x1, see the page of the library
 * @param y0 the value of y0, see the page of the library
 * @param y1 the value of y1, see the page of the library
 * @param h the value of h, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun sphereToParallelRectangleOffset(x0: Float, x1: Float, y0: Float, y1: Float, h: Float): Float =
    JavaViewFactor.sphereToParallelRectangleOffset(x0, x1, y0, y1, h)

/**
 * Sphere to a coaxial annulus, without subtracting nearly equal disk factors.
 *
 * C functions: `rm_viewfactor_sphere_to_coaxial_annulus`
 *
 * @param r_inner the value of r_inner, see the page of the library
 * @param r_outer the value of r_outer, see the page of the library
 * @param h the value of h, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun sphereToCoaxialAnnulus(r_inner: Double, r_outer: Double, h: Double): Double =
    JavaViewFactor.sphereToCoaxialAnnulus(r_inner, r_outer, h)

/**
 * Sphere to a coaxial annulus, without subtracting nearly equal disk factors. Uses single precision.
 *
 * C functions: `rm_viewfactor_sphere_to_coaxial_annulus_f32`
 *
 * @param r_inner the value of r_inner, see the page of the library
 * @param r_outer the value of r_outer, see the page of the library
 * @param h the value of h, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun sphereToCoaxialAnnulus(r_inner: Float, r_outer: Float, h: Float): Float =
    JavaViewFactor.sphereToCoaxialAnnulus(r_inner, r_outer, h)

/**
 * The view factor from cylinder 1 (radius `r1`) to cylinder 2 (radius `r2`), two
 *
 * C functions: `rm_viewfactor_parallel_cylinders_unequal`
 *
 * @param r1 the value of r1, see the page of the library
 * @param r2 the value of r2, see the page of the library
 * @param d the value of d, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun parallelCylindersUnequal(r1: Double, r2: Double, d: Double): Double =
    JavaViewFactor.parallelCylindersUnequal(r1, r2, d)

/**
 * The view factor from cylinder 1 (radius `r1`) to cylinder 2 (radius `r2`), two Uses single precision.
 *
 * C functions: `rm_viewfactor_parallel_cylinders_unequal_f32`
 *
 * @param r1 the value of r1, see the page of the library
 * @param r2 the value of r2, see the page of the library
 * @param d the value of d, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun parallelCylindersUnequal(r1: Float, r2: Float, d: Float): Float =
    JavaViewFactor.parallelCylindersUnequal(r1, r2, d)

/**
 * View factor from the lateral surface of a closed right circular cone to its base disk.
 *
 * C functions: `rm_viewfactor_cone_lateral_to_base`
 *
 * @param half_angle the value of half_angle, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun coneLateralToBase(half_angle: Double): Double =
    JavaViewFactor.coneLateralToBase(half_angle)

/**
 * View factor from the lateral surface of a closed right circular cone to its base disk. Uses single precision.
 *
 * C functions: `rm_viewfactor_cone_lateral_to_base_f32`
 *
 * @param half_angle the value of half_angle, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun coneLateralToBase(half_angle: Float): Float =
    JavaViewFactor.coneLateralToBase(half_angle)

/**
 * View factor from the lateral surface of a closed right circular cone to itself.
 *
 * C functions: `rm_viewfactor_cone_lateral_to_lateral`
 *
 * @param half_angle the value of half_angle, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun coneLateralToLateral(half_angle: Double): Double =
    JavaViewFactor.coneLateralToLateral(half_angle)

/**
 * View factor from the lateral surface of a closed right circular cone to itself. Uses single precision.
 *
 * C functions: `rm_viewfactor_cone_lateral_to_lateral_f32`
 *
 * @param half_angle the value of half_angle, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun coneLateralToLateral(half_angle: Float): Float =
    JavaViewFactor.coneLateralToLateral(half_angle)

/**
 * View factor from an end disk of a conical frustum to its lateral surface.
 *
 * C functions: `rm_viewfactor_frustum_end_to_lateral`
 *
 * @param r_end the value of r_end, see the page of the library
 * @param r_other the value of r_other, see the page of the library
 * @param h the value of h, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun frustumEndToLateral(r_end: Double, r_other: Double, h: Double): Double =
    JavaViewFactor.frustumEndToLateral(r_end, r_other, h)

/**
 * View factor from an end disk of a conical frustum to its lateral surface. Uses single precision.
 *
 * C functions: `rm_viewfactor_frustum_end_to_lateral_f32`
 *
 * @param r_end the value of r_end, see the page of the library
 * @param r_other the value of r_other, see the page of the library
 * @param h the value of h, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun frustumEndToLateral(r_end: Float, r_other: Float, h: Float): Float =
    JavaViewFactor.frustumEndToLateral(r_end, r_other, h)

/**
 * View factor from the lateral surface of a conical frustum to one of its end disks.
 *
 * C functions: `rm_viewfactor_frustum_lateral_to_end`
 *
 * @param r_end the value of r_end, see the page of the library
 * @param r_other the value of r_other, see the page of the library
 * @param h the value of h, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun frustumLateralToEnd(r_end: Double, r_other: Double, h: Double): Double =
    JavaViewFactor.frustumLateralToEnd(r_end, r_other, h)

/**
 * View factor from the lateral surface of a conical frustum to one of its end disks. Uses single precision.
 *
 * C functions: `rm_viewfactor_frustum_lateral_to_end_f32`
 *
 * @param r_end the value of r_end, see the page of the library
 * @param r_other the value of r_other, see the page of the library
 * @param h the value of h, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun frustumLateralToEnd(r_end: Float, r_other: Float, h: Float): Float =
    JavaViewFactor.frustumLateralToEnd(r_end, r_other, h)

/**
 * View factor from the lateral surface of a conical frustum to itself.
 *
 * C functions: `rm_viewfactor_frustum_lateral_to_lateral`
 *
 * @param r1 the value of r1, see the page of the library
 * @param r2 the value of r2, see the page of the library
 * @param h the value of h, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun frustumLateralToLateral(r1: Double, r2: Double, h: Double): Double =
    JavaViewFactor.frustumLateralToLateral(r1, r2, h)

/**
 * View factor from the lateral surface of a conical frustum to itself. Uses single precision.
 *
 * C functions: `rm_viewfactor_frustum_lateral_to_lateral_f32`
 *
 * @param r1 the value of r1, see the page of the library
 * @param r2 the value of r2, see the page of the library
 * @param h the value of h, see the page of the library
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun frustumLateralToLateral(r1: Float, r2: Float, h: Float): Float =
    JavaViewFactor.frustumLateralToLateral(r1, r2, h)

/**
 * Exchange factor for infinite parallel gray plates with `shields` identical shields.
 *
 * C functions: `rm_viewfactor_shielded_plates_exchange`
 *
 * @param e1 the value of e1, see the page of the library
 * @param e2 the value of e2, see the page of the library
 * @param e_shield the value of e_shield, see the page of the library
 * @param shields Number of shields, from 0.
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun shieldedPlatesExchange(e1: Double, e2: Double, e_shield: Double, shields: Int): Double =
    JavaViewFactor.shieldedPlatesExchange(e1, e2, e_shield, shields)

/**
 * Exchange factor for infinite parallel gray plates with `shields` identical shields. Uses single precision.
 *
 * C functions: `rm_viewfactor_shielded_plates_exchange_f32`
 *
 * @param e1 the value of e1, see the page of the library
 * @param e2 the value of e2, see the page of the library
 * @param e_shield the value of e_shield, see the page of the library
 * @param shields Number of shields, from 0.
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun shieldedPlatesExchange(e1: Float, e2: Float, e_shield: Float, shields: Int): Float =
    JavaViewFactor.shieldedPlatesExchange(e1, e2, e_shield, shields)

/**
 * Sphere at the origin to a triangle, using its unsigned solid angle and nested hypot norms.
 *
 * C functions: `rm_viewfactor_sphere_to_triangle`
 *
 * @param p0 A corner of the triangle as three coordinates x, y, z.
 * @param p1 A corner of the triangle as three coordinates x, y, z.
 * @param p2 A corner of the triangle as three coordinates x, y, z.
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun sphereToTriangle(p0: DoubleArray, p1: DoubleArray, p2: DoubleArray): Double =
    JavaViewFactor.sphereToTriangle(p0, p1, p2)

/**
 * Sphere at the origin to a triangle, using its unsigned solid angle and nested hypot norms. Uses single precision.
 *
 * C functions: `rm_viewfactor_sphere_to_triangle_f32`
 *
 * @param p0 A corner of the triangle as three coordinates x, y, z.
 * @param p1 A corner of the triangle as three coordinates x, y, z.
 * @param p2 A corner of the triangle as three coordinates x, y, z.
 * @return the result of the function (no unit for a view factor)
 * @throws ViewFactorException when the library rejects the input
 */
fun sphereToTriangle(p0: FloatArray, p1: FloatArray, p2: FloatArray): Float =
    JavaViewFactor.sphereToTriangle(p0, p1, p2)

/**
 * Net outward heat flows of an n-surface gray diffuse enclosure.
 *
 * C functions: `rm_viewfactor_gray_enclosure_heat_flows`
 *
 * @param n Number of surfaces, at least 1.
 * @param f View factors, row by row, n by n.
 * @param area Surface areas, one per surface.
 * @param emissivity Emissivities, one per surface.
 * @param eb Black-body emissive powers, one per surface.
 * @return the heat flows, one per surface
 * @throws ViewFactorException when the library rejects the input
 */
fun grayEnclosureHeatFlows(n: Int, f: DoubleArray, area: DoubleArray, emissivity: DoubleArray, eb: DoubleArray): DoubleArray =
    JavaViewFactor.grayEnclosureHeatFlows(n, f, area, emissivity, eb)

/**
 * Net outward heat flows of an n-surface gray diffuse enclosure. Uses single precision.
 *
 * C functions: `rm_viewfactor_gray_enclosure_heat_flows_f32`
 *
 * @param n Number of surfaces, at least 1.
 * @param f View factors, row by row, n by n.
 * @param area Surface areas, one per surface.
 * @param emissivity Emissivities, one per surface.
 * @param eb Black-body emissive powers, one per surface.
 * @return the heat flows, one per surface
 * @throws ViewFactorException when the library rejects the input
 */
fun grayEnclosureHeatFlows(n: Int, f: FloatArray, area: FloatArray, emissivity: FloatArray, eb: FloatArray): FloatArray =
    JavaViewFactor.grayEnclosureHeatFlows(n, f, area, emissivity, eb)

/**
 * Gives the reverse view factor from the two areas. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_reciprocity_f32_u`, `rm_viewfactor_reciprocity_u`
 *
 * @param f12 the measured f12
 * @param a1 the measured a1
 * @param a2 the measured a2
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun reciprocity(f12: Measured, a1: Measured, a2: Measured): MeasuredResult =
    JavaViewFactor.reciprocity(f12, a1, a2)

/**
 * Gives the reverse view factor from the two areas. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_reciprocity_propagate`, `rm_viewfactor_reciprocity_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun reciprocityPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.reciprocityPropagate(value, stdDev, corr)

/**
 * Gives the view factor between two equal rectangles that face each other. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_parallel_rectangles_f32_u`, `rm_viewfactor_parallel_rectangles_u`
 *
 * @param a the measured a
 * @param b the measured b
 * @param c the measured c
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun parallelRectangles(a: Measured, b: Measured, c: Measured): MeasuredResult =
    JavaViewFactor.parallelRectangles(a, b, c)

/**
 * Gives the view factor between two equal rectangles that face each other. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_parallel_rectangles_propagate`, `rm_viewfactor_parallel_rectangles_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun parallelRectanglesPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.parallelRectanglesPropagate(value, stdDev, corr)

/**
 * Gives the view factor between two rectangles that share an edge at a right angle. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_perpendicular_rectangles_f32_u`, `rm_viewfactor_perpendicular_rectangles_u`
 *
 * @param w the measured w
 * @param h the measured h
 * @param l the measured l
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun perpendicularRectangles(w: Measured, h: Measured, l: Measured): MeasuredResult =
    JavaViewFactor.perpendicularRectangles(w, h, l)

/**
 * Gives the view factor between two rectangles that share an edge at a right angle. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_perpendicular_rectangles_propagate`, `rm_viewfactor_perpendicular_rectangles_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun perpendicularRectanglesPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.perpendicularRectanglesPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_coaxial_disks_f32_u`, `rm_viewfactor_coaxial_disks_u`
 *
 * @param r1 the measured r1
 * @param r2 the measured r2
 * @param h the measured h
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun coaxialDisks(r1: Measured, r2: Measured, h: Measured): MeasuredResult =
    JavaViewFactor.coaxialDisks(r1, r2, h)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_coaxial_disks_propagate`, `rm_viewfactor_coaxial_disks_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun coaxialDisksPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.coaxialDisksPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_disk_to_coaxial_annulus_f32_u`, `rm_viewfactor_disk_to_coaxial_annulus_u`
 *
 * @param r1 the measured r1
 * @param r_inner the measured r_inner
 * @param r_outer the measured r_outer
 * @param h the measured h
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun diskToCoaxialAnnulus(r1: Measured, r_inner: Measured, r_outer: Measured, h: Measured): MeasuredResult =
    JavaViewFactor.diskToCoaxialAnnulus(r1, r_inner, r_outer, h)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_disk_to_coaxial_annulus_propagate`, `rm_viewfactor_disk_to_coaxial_annulus_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun diskToCoaxialAnnulusPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.diskToCoaxialAnnulusPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_cylinder_end_to_end_f32_u`, `rm_viewfactor_cylinder_end_to_end_u`
 *
 * @param r the measured r
 * @param h the measured h
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun cylinderEndToEnd(r: Measured, h: Measured): MeasuredResult =
    JavaViewFactor.cylinderEndToEnd(r, h)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_cylinder_end_to_end_propagate`, `rm_viewfactor_cylinder_end_to_end_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun cylinderEndToEndPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.cylinderEndToEndPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_cylinder_end_to_side_f32_u`, `rm_viewfactor_cylinder_end_to_side_u`
 *
 * @param r the measured r
 * @param h the measured h
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun cylinderEndToSide(r: Measured, h: Measured): MeasuredResult =
    JavaViewFactor.cylinderEndToSide(r, h)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_cylinder_end_to_side_propagate`, `rm_viewfactor_cylinder_end_to_side_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun cylinderEndToSidePropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.cylinderEndToSidePropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_cylinder_side_to_end_f32_u`, `rm_viewfactor_cylinder_side_to_end_u`
 *
 * @param r the measured r
 * @param h the measured h
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun cylinderSideToEnd(r: Measured, h: Measured): MeasuredResult =
    JavaViewFactor.cylinderSideToEnd(r, h)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_cylinder_side_to_end_propagate`, `rm_viewfactor_cylinder_side_to_end_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun cylinderSideToEndPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.cylinderSideToEndPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_cylinder_side_to_self_f32_u`, `rm_viewfactor_cylinder_side_to_self_u`
 *
 * @param r the measured r
 * @param h the measured h
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun cylinderSideToSelf(r: Measured, h: Measured): MeasuredResult =
    JavaViewFactor.cylinderSideToSelf(r, h)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_cylinder_side_to_self_propagate`, `rm_viewfactor_cylinder_side_to_self_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun cylinderSideToSelfPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.cylinderSideToSelfPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_sphere_to_coaxial_disk_f32_u`, `rm_viewfactor_sphere_to_coaxial_disk_u`
 *
 * @param r the measured r
 * @param h the measured h
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun sphereToCoaxialDisk(r: Measured, h: Measured): MeasuredResult =
    JavaViewFactor.sphereToCoaxialDisk(r, h)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_sphere_to_coaxial_disk_propagate`, `rm_viewfactor_sphere_to_coaxial_disk_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun sphereToCoaxialDiskPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.sphereToCoaxialDiskPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_sphere_to_rectangle_corner_f32_u`, `rm_viewfactor_sphere_to_rectangle_corner_u`
 *
 * @param a the measured a
 * @param b the measured b
 * @param h the measured h
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun sphereToRectangleCorner(a: Measured, b: Measured, h: Measured): MeasuredResult =
    JavaViewFactor.sphereToRectangleCorner(a, b, h)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_sphere_to_rectangle_corner_propagate`, `rm_viewfactor_sphere_to_rectangle_corner_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun sphereToRectangleCornerPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.sphereToRectangleCornerPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_concentric_spheres_f32_u`, `rm_viewfactor_concentric_spheres_u`
 *
 * @param r_inner the measured r_inner
 * @param r_outer the measured r_outer
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun concentricSpheres(r_inner: Measured, r_outer: Measured): MeasuredResult =
    JavaViewFactor.concentricSpheres(r_inner, r_outer)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_concentric_spheres_propagate`, `rm_viewfactor_concentric_spheres_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun concentricSpheresPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.concentricSpheresPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_crossed_strings_f32_u`, `rm_viewfactor_crossed_strings_u`
 *
 * @param crossed the measured crossed
 * @param uncrossed the measured uncrossed
 * @param w1 the measured w1
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun crossedStrings(crossed: Measured, uncrossed: Measured, w1: Measured): MeasuredResult =
    JavaViewFactor.crossedStrings(crossed, uncrossed, w1)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_crossed_strings_propagate`, `rm_viewfactor_crossed_strings_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun crossedStringsPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.crossedStringsPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_parallel_strips_f32_u`, `rm_viewfactor_parallel_strips_u`
 *
 * @param w the measured w
 * @param h the measured h
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun parallelStrips(w: Measured, h: Measured): MeasuredResult =
    JavaViewFactor.parallelStrips(w, h)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_parallel_strips_propagate`, `rm_viewfactor_parallel_strips_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun parallelStripsPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.parallelStripsPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_strips_common_edge_f32_u`, `rm_viewfactor_strips_common_edge_u`
 *
 * @param w1 the measured w1
 * @param w2 the measured w2
 * @param angle the measured angle
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun stripsCommonEdge(w1: Measured, w2: Measured, angle: Measured): MeasuredResult =
    JavaViewFactor.stripsCommonEdge(w1, w2, angle)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_strips_common_edge_propagate`, `rm_viewfactor_strips_common_edge_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun stripsCommonEdgePropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.stripsCommonEdgePropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_parallel_strips_offset_f32_u`, `rm_viewfactor_parallel_strips_offset_u`
 *
 * @param w1 the measured w1
 * @param w2 the measured w2
 * @param s the measured s
 * @param h the measured h
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun parallelStripsOffset(w1: Measured, w2: Measured, s: Measured, h: Measured): MeasuredResult =
    JavaViewFactor.parallelStripsOffset(w1, w2, s, h)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_parallel_strips_offset_propagate`, `rm_viewfactor_parallel_strips_offset_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun parallelStripsOffsetPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.parallelStripsOffsetPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_parallel_cylinders_f32_u`, `rm_viewfactor_parallel_cylinders_u`
 *
 * @param r the measured r
 * @param d the measured d
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun parallelCylinders(r: Measured, d: Measured): MeasuredResult =
    JavaViewFactor.parallelCylinders(r, d)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_parallel_cylinders_propagate`, `rm_viewfactor_parallel_cylinders_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun parallelCylindersPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.parallelCylindersPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_concentric_cylinders_f32_u`, `rm_viewfactor_concentric_cylinders_u`
 *
 * @param r_inner the measured r_inner
 * @param r_outer the measured r_outer
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun concentricCylinders(r_inner: Measured, r_outer: Measured): MeasuredResult =
    JavaViewFactor.concentricCylinders(r_inner, r_outer)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_concentric_cylinders_propagate`, `rm_viewfactor_concentric_cylinders_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun concentricCylindersPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.concentricCylindersPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_plane_to_tube_row_f32_u`, `rm_viewfactor_plane_to_tube_row_u`
 *
 * @param d the measured d
 * @param s the measured s
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun planeToTubeRow(d: Measured, s: Measured): MeasuredResult =
    JavaViewFactor.planeToTubeRow(d, s)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_plane_to_tube_row_propagate`, `rm_viewfactor_plane_to_tube_row_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun planeToTubeRowPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.planeToTubeRowPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_strip_to_cylinder_f32_u`, `rm_viewfactor_strip_to_cylinder_u`
 *
 * @param r the measured r
 * @param b1 the measured b1
 * @param b2 the measured b2
 * @param c the measured c
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun stripToCylinder(r: Measured, b1: Measured, b2: Measured, c: Measured): MeasuredResult =
    JavaViewFactor.stripToCylinder(r, b1, b2, c)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_strip_to_cylinder_propagate`, `rm_viewfactor_strip_to_cylinder_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun stripToCylinderPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.stripToCylinderPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_element_to_parallel_rectangle_f32_u`, `rm_viewfactor_element_to_parallel_rectangle_u`
 *
 * @param a the measured a
 * @param b the measured b
 * @param c the measured c
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun elementToParallelRectangle(a: Measured, b: Measured, c: Measured): MeasuredResult =
    JavaViewFactor.elementToParallelRectangle(a, b, c)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_element_to_parallel_rectangle_propagate`, `rm_viewfactor_element_to_parallel_rectangle_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun elementToParallelRectanglePropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.elementToParallelRectanglePropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_element_to_perpendicular_rectangle_f32_u`, `rm_viewfactor_element_to_perpendicular_rectangle_u`
 *
 * @param a the measured a
 * @param b the measured b
 * @param c the measured c
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun elementToPerpendicularRectangle(a: Measured, b: Measured, c: Measured): MeasuredResult =
    JavaViewFactor.elementToPerpendicularRectangle(a, b, c)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_element_to_perpendicular_rectangle_propagate`, `rm_viewfactor_element_to_perpendicular_rectangle_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun elementToPerpendicularRectanglePropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.elementToPerpendicularRectanglePropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_element_to_coaxial_disk_f32_u`, `rm_viewfactor_element_to_coaxial_disk_u`
 *
 * @param r the measured r
 * @param h the measured h
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun elementToCoaxialDisk(r: Measured, h: Measured): MeasuredResult =
    JavaViewFactor.elementToCoaxialDisk(r, h)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_element_to_coaxial_disk_propagate`, `rm_viewfactor_element_to_coaxial_disk_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun elementToCoaxialDiskPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.elementToCoaxialDiskPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_element_to_sphere_f32_u`, `rm_viewfactor_element_to_sphere_u`
 *
 * @param r the measured r
 * @param d the measured d
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun elementToSphere(r: Measured, d: Measured): MeasuredResult =
    JavaViewFactor.elementToSphere(r, d)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_element_to_sphere_propagate`, `rm_viewfactor_element_to_sphere_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun elementToSpherePropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.elementToSpherePropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_coaxial_cylinders_outer_to_inner_f32_u`, `rm_viewfactor_coaxial_cylinders_outer_to_inner_u`
 *
 * @param r_inner the measured r_inner
 * @param r_outer the measured r_outer
 * @param l the measured l
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun coaxialCylindersOuterToInner(r_inner: Measured, r_outer: Measured, l: Measured): MeasuredResult =
    JavaViewFactor.coaxialCylindersOuterToInner(r_inner, r_outer, l)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_coaxial_cylinders_outer_to_inner_propagate`, `rm_viewfactor_coaxial_cylinders_outer_to_inner_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun coaxialCylindersOuterToInnerPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.coaxialCylindersOuterToInnerPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_coaxial_cylinders_inner_to_outer_f32_u`, `rm_viewfactor_coaxial_cylinders_inner_to_outer_u`
 *
 * @param r_inner the measured r_inner
 * @param r_outer the measured r_outer
 * @param l the measured l
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun coaxialCylindersInnerToOuter(r_inner: Measured, r_outer: Measured, l: Measured): MeasuredResult =
    JavaViewFactor.coaxialCylindersInnerToOuter(r_inner, r_outer, l)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_coaxial_cylinders_inner_to_outer_propagate`, `rm_viewfactor_coaxial_cylinders_inner_to_outer_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun coaxialCylindersInnerToOuterPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.coaxialCylindersInnerToOuterPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_coaxial_cylinders_outer_to_self_f32_u`, `rm_viewfactor_coaxial_cylinders_outer_to_self_u`
 *
 * @param r_inner the measured r_inner
 * @param r_outer the measured r_outer
 * @param l the measured l
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun coaxialCylindersOuterToSelf(r_inner: Measured, r_outer: Measured, l: Measured): MeasuredResult =
    JavaViewFactor.coaxialCylindersOuterToSelf(r_inner, r_outer, l)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_coaxial_cylinders_outer_to_self_propagate`, `rm_viewfactor_coaxial_cylinders_outer_to_self_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun coaxialCylindersOuterToSelfPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.coaxialCylindersOuterToSelfPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_coaxial_cylinders_outer_to_end_f32_u`, `rm_viewfactor_coaxial_cylinders_outer_to_end_u`
 *
 * @param r_inner the measured r_inner
 * @param r_outer the measured r_outer
 * @param l the measured l
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun coaxialCylindersOuterToEnd(r_inner: Measured, r_outer: Measured, l: Measured): MeasuredResult =
    JavaViewFactor.coaxialCylindersOuterToEnd(r_inner, r_outer, l)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_coaxial_cylinders_outer_to_end_propagate`, `rm_viewfactor_coaxial_cylinders_outer_to_end_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun coaxialCylindersOuterToEndPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.coaxialCylindersOuterToEndPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_annulus_to_coaxial_disk_f32_u`, `rm_viewfactor_annulus_to_coaxial_disk_u`
 *
 * @param r_inner the measured r_inner
 * @param r_outer the measured r_outer
 * @param r2 the measured r2
 * @param h the measured h
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun annulusToCoaxialDisk(r_inner: Measured, r_outer: Measured, r2: Measured, h: Measured): MeasuredResult =
    JavaViewFactor.annulusToCoaxialDisk(r_inner, r_outer, r2, h)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_annulus_to_coaxial_disk_propagate`, `rm_viewfactor_annulus_to_coaxial_disk_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun annulusToCoaxialDiskPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.annulusToCoaxialDiskPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_annulus_to_coaxial_annulus_f32_u`, `rm_viewfactor_annulus_to_coaxial_annulus_u`
 *
 * @param r1_inner the measured r1_inner
 * @param r1_outer the measured r1_outer
 * @param r2_inner the measured r2_inner
 * @param r2_outer the measured r2_outer
 * @param h the measured h
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun annulusToCoaxialAnnulus(r1_inner: Measured, r1_outer: Measured, r2_inner: Measured, r2_outer: Measured, h: Measured): MeasuredResult =
    JavaViewFactor.annulusToCoaxialAnnulus(r1_inner, r1_outer, r2_inner, r2_outer, h)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_annulus_to_coaxial_annulus_propagate`, `rm_viewfactor_annulus_to_coaxial_annulus_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun annulusToCoaxialAnnulusPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.annulusToCoaxialAnnulusPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_element_to_parallel_rectangle_offset_f32_u`, `rm_viewfactor_element_to_parallel_rectangle_offset_u`
 *
 * @param x0 the measured x0
 * @param x1 the measured x1
 * @param y0 the measured y0
 * @param y1 the measured y1
 * @param c the measured c
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun elementToParallelRectangleOffset(x0: Measured, x1: Measured, y0: Measured, y1: Measured, c: Measured): MeasuredResult =
    JavaViewFactor.elementToParallelRectangleOffset(x0, x1, y0, y1, c)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_element_to_parallel_rectangle_offset_propagate`, `rm_viewfactor_element_to_parallel_rectangle_offset_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun elementToParallelRectangleOffsetPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.elementToParallelRectangleOffsetPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_element_to_perpendicular_rectangle_offset_f32_u`, `rm_viewfactor_element_to_perpendicular_rectangle_offset_u`
 *
 * @param d the measured d
 * @param y0 the measured y0
 * @param y1 the measured y1
 * @param z0 the measured z0
 * @param z1 the measured z1
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun elementToPerpendicularRectangleOffset(d: Measured, y0: Measured, y1: Measured, z0: Measured, z1: Measured): MeasuredResult =
    JavaViewFactor.elementToPerpendicularRectangleOffset(d, y0, y1, z0, z1)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_element_to_perpendicular_rectangle_offset_propagate`, `rm_viewfactor_element_to_perpendicular_rectangle_offset_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun elementToPerpendicularRectangleOffsetPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.elementToPerpendicularRectangleOffsetPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_element_to_parallel_disk_offset_f32_u`, `rm_viewfactor_element_to_parallel_disk_offset_u`
 *
 * @param r the measured r
 * @param h the measured h
 * @param e the measured e
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun elementToParallelDiskOffset(r: Measured, h: Measured, e: Measured): MeasuredResult =
    JavaViewFactor.elementToParallelDiskOffset(r, h, e)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_element_to_parallel_disk_offset_propagate`, `rm_viewfactor_element_to_parallel_disk_offset_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun elementToParallelDiskOffsetPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.elementToParallelDiskOffsetPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_element_to_parallel_annulus_offset_f32_u`, `rm_viewfactor_element_to_parallel_annulus_offset_u`
 *
 * @param r_inner the measured r_inner
 * @param r_outer the measured r_outer
 * @param h the measured h
 * @param e the measured e
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun elementToParallelAnnulusOffset(r_inner: Measured, r_outer: Measured, h: Measured, e: Measured): MeasuredResult =
    JavaViewFactor.elementToParallelAnnulusOffset(r_inner, r_outer, h, e)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_element_to_parallel_annulus_offset_propagate`, `rm_viewfactor_element_to_parallel_annulus_offset_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun elementToParallelAnnulusOffsetPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.elementToParallelAnnulusOffsetPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_two_surface_exchange_f32_u`, `rm_viewfactor_two_surface_exchange_u`
 *
 * @param e1 the measured e1
 * @param e2 the measured e2
 * @param a1 the measured a1
 * @param a2 the measured a2
 * @param f12 the measured f12
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun twoSurfaceExchange(e1: Measured, e2: Measured, a1: Measured, a2: Measured, f12: Measured): MeasuredResult =
    JavaViewFactor.twoSurfaceExchange(e1, e2, a1, a2, f12)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_two_surface_exchange_propagate`, `rm_viewfactor_two_surface_exchange_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun twoSurfaceExchangePropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.twoSurfaceExchangePropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_reradiating_exchange_f32_u`, `rm_viewfactor_reradiating_exchange_u`
 *
 * @param e1 the measured e1
 * @param e2 the measured e2
 * @param a1 the measured a1
 * @param a2 the measured a2
 * @param f12 the measured f12
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun reradiatingExchange(e1: Measured, e2: Measured, a1: Measured, a2: Measured, f12: Measured): MeasuredResult =
    JavaViewFactor.reradiatingExchange(e1, e2, a1, a2, f12)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_reradiating_exchange_propagate`, `rm_viewfactor_reradiating_exchange_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun reradiatingExchangePropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.reradiatingExchangePropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_sphere_to_parallel_rectangle_offset_f32_u`, `rm_viewfactor_sphere_to_parallel_rectangle_offset_u`
 *
 * @param x0 the measured x0
 * @param x1 the measured x1
 * @param y0 the measured y0
 * @param y1 the measured y1
 * @param h the measured h
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun sphereToParallelRectangleOffset(x0: Measured, x1: Measured, y0: Measured, y1: Measured, h: Measured): MeasuredResult =
    JavaViewFactor.sphereToParallelRectangleOffset(x0, x1, y0, y1, h)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_sphere_to_parallel_rectangle_offset_propagate`, `rm_viewfactor_sphere_to_parallel_rectangle_offset_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun sphereToParallelRectangleOffsetPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.sphereToParallelRectangleOffsetPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_sphere_to_coaxial_annulus_f32_u`, `rm_viewfactor_sphere_to_coaxial_annulus_u`
 *
 * @param r_inner the measured r_inner
 * @param r_outer the measured r_outer
 * @param h the measured h
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun sphereToCoaxialAnnulus(r_inner: Measured, r_outer: Measured, h: Measured): MeasuredResult =
    JavaViewFactor.sphereToCoaxialAnnulus(r_inner, r_outer, h)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_sphere_to_coaxial_annulus_propagate`, `rm_viewfactor_sphere_to_coaxial_annulus_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun sphereToCoaxialAnnulusPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.sphereToCoaxialAnnulusPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_parallel_cylinders_unequal_f32_u`, `rm_viewfactor_parallel_cylinders_unequal_u`
 *
 * @param r1 the measured r1
 * @param r2 the measured r2
 * @param d the measured d
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun parallelCylindersUnequal(r1: Measured, r2: Measured, d: Measured): MeasuredResult =
    JavaViewFactor.parallelCylindersUnequal(r1, r2, d)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_parallel_cylinders_unequal_propagate`, `rm_viewfactor_parallel_cylinders_unequal_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun parallelCylindersUnequalPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.parallelCylindersUnequalPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_cone_lateral_to_base_f32_u`, `rm_viewfactor_cone_lateral_to_base_u`
 *
 * @param half_angle the measured half_angle
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun coneLateralToBase(half_angle: Measured): MeasuredResult =
    JavaViewFactor.coneLateralToBase(half_angle)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_cone_lateral_to_base_propagate`, `rm_viewfactor_cone_lateral_to_base_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun coneLateralToBasePropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.coneLateralToBasePropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_cone_lateral_to_lateral_f32_u`, `rm_viewfactor_cone_lateral_to_lateral_u`
 *
 * @param half_angle the measured half_angle
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun coneLateralToLateral(half_angle: Measured): MeasuredResult =
    JavaViewFactor.coneLateralToLateral(half_angle)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_cone_lateral_to_lateral_propagate`, `rm_viewfactor_cone_lateral_to_lateral_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun coneLateralToLateralPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.coneLateralToLateralPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_frustum_end_to_lateral_f32_u`, `rm_viewfactor_frustum_end_to_lateral_u`
 *
 * @param r_end the measured r_end
 * @param r_other the measured r_other
 * @param h the measured h
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun frustumEndToLateral(r_end: Measured, r_other: Measured, h: Measured): MeasuredResult =
    JavaViewFactor.frustumEndToLateral(r_end, r_other, h)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_frustum_end_to_lateral_propagate`, `rm_viewfactor_frustum_end_to_lateral_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun frustumEndToLateralPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.frustumEndToLateralPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_frustum_lateral_to_end_f32_u`, `rm_viewfactor_frustum_lateral_to_end_u`
 *
 * @param r_end the measured r_end
 * @param r_other the measured r_other
 * @param h the measured h
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun frustumLateralToEnd(r_end: Measured, r_other: Measured, h: Measured): MeasuredResult =
    JavaViewFactor.frustumLateralToEnd(r_end, r_other, h)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_frustum_lateral_to_end_propagate`, `rm_viewfactor_frustum_lateral_to_end_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun frustumLateralToEndPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.frustumLateralToEndPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_frustum_lateral_to_lateral_f32_u`, `rm_viewfactor_frustum_lateral_to_lateral_u`
 *
 * @param r1 the measured r1
 * @param r2 the measured r2
 * @param h the measured h
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun frustumLateralToLateral(r1: Measured, r2: Measured, h: Measured): MeasuredResult =
    JavaViewFactor.frustumLateralToLateral(r1, r2, h)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_frustum_lateral_to_lateral_propagate`, `rm_viewfactor_frustum_lateral_to_lateral_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun frustumLateralToLateralPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.frustumLateralToLateralPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_parallel_rectangles_offset_f32_u`, `rm_viewfactor_parallel_rectangles_offset_u`
 *
 * @param r1_x0 the measured r1_x0
 * @param r1_x1 the measured r1_x1
 * @param r1_y0 the measured r1_y0
 * @param r1_y1 the measured r1_y1
 * @param r2_x0 the measured r2_x0
 * @param r2_x1 the measured r2_x1
 * @param r2_y0 the measured r2_y0
 * @param r2_y1 the measured r2_y1
 * @param z the measured z
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun parallelRectanglesOffset(r1_x0: Measured, r1_x1: Measured, r1_y0: Measured, r1_y1: Measured, r2_x0: Measured, r2_x1: Measured, r2_y0: Measured, r2_y1: Measured, z: Measured): MeasuredResult =
    JavaViewFactor.parallelRectanglesOffset(r1_x0, r1_x1, r1_y0, r1_y1, r2_x0, r2_x1, r2_y0, r2_y1, z)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_parallel_rectangles_offset_propagate`, `rm_viewfactor_parallel_rectangles_offset_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun parallelRectanglesOffsetPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.parallelRectanglesOffsetPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_perpendicular_rectangles_offset_f32_u`, `rm_viewfactor_perpendicular_rectangles_offset_u`
 *
 * @param r1_x0 the measured r1_x0
 * @param r1_x1 the measured r1_x1
 * @param r1_y0 the measured r1_y0
 * @param r1_y1 the measured r1_y1
 * @param r2_x0 the measured r2_x0
 * @param r2_x1 the measured r2_x1
 * @param r2_y0 the measured r2_y0
 * @param r2_y1 the measured r2_y1
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun perpendicularRectanglesOffset(r1_x0: Measured, r1_x1: Measured, r1_y0: Measured, r1_y1: Measured, r2_x0: Measured, r2_x1: Measured, r2_y0: Measured, r2_y1: Measured): MeasuredResult =
    JavaViewFactor.perpendicularRectanglesOffset(r1_x0, r1_x1, r1_y0, r1_y1, r2_x0, r2_x1, r2_y0, r2_y1)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_perpendicular_rectangles_offset_propagate`, `rm_viewfactor_perpendicular_rectangles_offset_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun perpendicularRectanglesOffsetPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
    JavaViewFactor.perpendicularRectanglesOffsetPropagate(value, stdDev, corr)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
 *
 * C functions: `rm_viewfactor_shielded_plates_exchange_f32_u`, `rm_viewfactor_shielded_plates_exchange_u`
 *
 * @param e1 the measured e1
 * @param e2 the measured e2
 * @param e_shield the measured e_shield
 * @param shields the count of shields; it is fixed and has no uncertainty
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun shieldedPlatesExchange(e1: Measured, e2: Measured, e_shield: Measured, shields: Int): MeasuredResult =
    JavaViewFactor.shieldedPlatesExchange(e1, e2, e_shield, shields)

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
 *
 * C functions: `rm_viewfactor_shielded_plates_exchange_propagate`, `rm_viewfactor_shielded_plates_exchange_propagate_f32`
 *
 * @param value the nominal inputs, in the order of the plain method
 * @param stdDev the standard deviations, in the same order
 * @param corr the row-major correlation matrix, or null for the identity
 * @param shields the count of shields; it is fixed and has no uncertainty
 * @return the result; its value has the same bits as the plain method
 * @throws ViewFactorException when the library rejects the input or the output is unavailable
 */
fun shieldedPlatesExchangePropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, shields: Int): MeasuredResult =
    JavaViewFactor.shieldedPlatesExchangePropagate(value, stdDev, corr, shields)

/**
 * Integrates two flat polygons, with coordinates packed as x, y, z triples in one unit. Scratch space is private to this call.
 *
 * C functions: `rm_viewfactor_polygon_view_factor`
 *
 * @param a coordinates of the first polygon
 * @param b coordinates of the second polygon
 * @param flatTol relative planarity tolerance
 * @param relTol relative integration tolerance
 * @param maxDepth maximum integration depth (unsigned C integer)
 * @param maxLeaves maximum accepted intervals per edge (unsigned C integer)
 * @return F_ab, F_ba, area_a, area_b, error estimate
 */
fun polygonViewFactor(a: DoubleArray, b: DoubleArray, flatTol: Double, relTol: Double, maxDepth: Int, maxLeaves: Int): DoubleArray =
    JavaViewFactor.polygonViewFactor(a, b, flatTol, relTol, maxDepth, maxLeaves)

/**
 * Integrates two flat polygons, with coordinates packed as x, y, z triples in one unit. Scratch space is private to this call.
 *
 * C functions: `rm_viewfactor_polygon_view_factor_f32`
 *
 * @param a coordinates of the first polygon
 * @param b coordinates of the second polygon
 * @param flatTol relative planarity tolerance
 * @param relTol relative integration tolerance
 * @param maxDepth maximum integration depth (unsigned C integer)
 * @param maxLeaves maximum accepted intervals per edge (unsigned C integer)
 * @return F_ab, F_ba, area_a, area_b, error estimate
 */
fun polygonViewFactor(a: FloatArray, b: FloatArray, flatTol: Float, relTol: Float, maxDepth: Int, maxLeaves: Int): FloatArray =
    JavaViewFactor.polygonViewFactor(a, b, flatTol, relTol, maxDepth, maxLeaves)
