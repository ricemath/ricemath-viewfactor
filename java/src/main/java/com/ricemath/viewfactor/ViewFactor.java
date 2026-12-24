package com.ricemath.viewfactor;

/**
 * View-factor functions of the C library, called through the Foreign Function and Memory API.
 *
 * <p>Each function takes <code>double</code> arguments. A second method of the same name takes
 * <code>float</code> arguments and uses single precision. Write the arguments as <code>1.0</code>
 * and not <code>1</code>: an integer literal picks the <code>float</code> method.
 * Each method may be called from more than one thread.
 */
public final class ViewFactor {
    private ViewFactor() {
    }

    /**
     * Gives the version text of the C library.
     *
     * @return the version text
     */
    public static String version() {
        return Native.version();
    }

    /**
     * You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas.
     *
     * @param f12 View factor from surface 1 to surface 2. Finite number from 0 to 1. (no unit)
     * @param a1 Area of surface 1. Finite and greater than 0. (area, any unit; same unit as <code>a2</code>)
     * @param a2 Area of surface 2. Finite and greater than 0. (area)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double reciprocity(double f12, double a1, double a2) {
        return Native.callD("rm_viewfactor_reciprocity", f12, a1, a2);
    }

    /**
     * You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas. Uses single precision.
     *
     * @param f12 View factor from surface 1 to surface 2. Finite number from 0 to 1. (no unit)
     * @param a1 Area of surface 1. Finite and greater than 0. (area, any unit; same unit as <code>a2</code>)
     * @param a2 Area of surface 2. Finite and greater than 0. (area)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float reciprocity(float f12, float a1, float a2) {
        return Native.callF("rm_viewfactor_reciprocity_f32", f12, a1, a2);
    }

    /**
     * How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other.
     *
     * @param a First side of both rectangles. Finite and greater than 0. (length, one unit for all lengths)
     * @param b Second side of both rectangles. Finite and greater than 0. (length, one unit for all lengths)
     * @param c Distance between the two rectangles. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double parallelRectangles(double a, double b, double c) {
        return Native.callD("rm_viewfactor_parallel_rectangles", a, b, c);
    }

    /**
     * How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other. Uses single precision.
     *
     * @param a First side of both rectangles. Finite and greater than 0. (length, one unit for all lengths)
     * @param b Second side of both rectangles. Finite and greater than 0. (length, one unit for all lengths)
     * @param c Distance between the two rectangles. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float parallelRectangles(float a, float b, float c) {
        return Native.callF("rm_viewfactor_parallel_rectangles_f32", a, b, c);
    }

    /**
     * How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box.
     *
     * @param w Width of the first rectangle, across the shared edge. Finite and greater than 0. (length, one unit for all lengths)
     * @param h Height of the second rectangle, away from the shared edge. Finite and greater than 0. (length, one unit for all lengths)
     * @param l Length of the shared edge. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double perpendicularRectangles(double w, double h, double l) {
        return Native.callD("rm_viewfactor_perpendicular_rectangles", w, h, l);
    }

    /**
     * How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box. Uses single precision.
     *
     * @param w Width of the first rectangle, across the shared edge. Finite and greater than 0. (length, one unit for all lengths)
     * @param h Height of the second rectangle, away from the shared edge. Finite and greater than 0. (length, one unit for all lengths)
     * @param l Length of the shared edge. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float perpendicularRectangles(float w, float h, float l) {
        return Native.callF("rm_viewfactor_perpendicular_rectangles_f32", w, h, l);
    }

    /**
     * How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target.
     *
     * @param r1 Radius of the first disk. Finite and greater than 0. (length, one unit for all lengths)
     * @param r2 Radius of the second disk. Finite and greater than 0. (length, one unit for all lengths)
     * @param h Distance between the two disks. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double coaxialDisks(double r1, double r2, double h) {
        return Native.callD("rm_viewfactor_coaxial_disks", r1, r2, h);
    }

    /**
     * How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target. Uses single precision.
     *
     * @param r1 Radius of the first disk. Finite and greater than 0. (length, one unit for all lengths)
     * @param r2 Radius of the second disk. Finite and greater than 0. (length, one unit for all lengths)
     * @param h Distance between the two disks. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float coaxialDisks(float r1, float r2, float h) {
        return Native.callF("rm_viewfactor_coaxial_disks_f32", r1, r2, h);
    }

    /**
     * How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle.
     *
     * @param r1 Radius of the disk. Finite and greater than 0. (length, one unit for all lengths)
     * @param r_inner Inner radius of the ring. Finite and at least 0. (length, same unit)
     * @param r_outer Outer radius of the ring. Finite, greater than 0 and greater than <code>r_inner</code>. (length, one unit for all lengths)
     * @param h Distance between the disk and the ring. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double diskToCoaxialAnnulus(double r1, double r_inner, double r_outer, double h) {
        return Native.callD("rm_viewfactor_disk_to_coaxial_annulus", r1, r_inner, r_outer, h);
    }

    /**
     * How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle. Uses single precision.
     *
     * @param r1 Radius of the disk. Finite and greater than 0. (length, one unit for all lengths)
     * @param r_inner Inner radius of the ring. Finite and at least 0. (length, same unit)
     * @param r_outer Outer radius of the ring. Finite, greater than 0 and greater than <code>r_inner</code>. (length, one unit for all lengths)
     * @param h Distance between the disk and the ring. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float diskToCoaxialAnnulus(float r1, float r_inner, float r_outer, float h) {
        return Native.callF("rm_viewfactor_disk_to_coaxial_annulus_f32", r1, r_inner, r_outer, h);
    }

    /**
     * How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity.
     *
     * @param r Radius of the cylinder. Finite and greater than 0. (length, one unit for all lengths)
     * @param h Height of the cylinder (distance between the two end disks). Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double cylinderEndToEnd(double r, double h) {
        return Native.callD("rm_viewfactor_cylinder_end_to_end", r, h);
    }

    /**
     * How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity. Uses single precision.
     *
     * @param r Radius of the cylinder. Finite and greater than 0. (length, one unit for all lengths)
     * @param h Height of the cylinder (distance between the two end disks). Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float cylinderEndToEnd(float r, float h) {
        return Native.callF("rm_viewfactor_cylinder_end_to_end_f32", r, h);
    }

    /**
     * How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall.
     *
     * @param r Radius of the cylinder. Finite and greater than 0. (length, one unit for all lengths)
     * @param h Height of the cylinder (distance between the two end disks). Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double cylinderEndToSide(double r, double h) {
        return Native.callD("rm_viewfactor_cylinder_end_to_side", r, h);
    }

    /**
     * How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall. Uses single precision.
     *
     * @param r Radius of the cylinder. Finite and greater than 0. (length, one unit for all lengths)
     * @param h Height of the cylinder (distance between the two end disks). Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float cylinderEndToSide(float r, float h) {
        return Native.callF("rm_viewfactor_cylinder_end_to_side_f32", r, h);
    }

    /**
     * How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction.
     *
     * @param r Radius of the cylinder. Finite and greater than 0. (length, one unit for all lengths)
     * @param h Height of the cylinder (distance between the two end disks). Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double cylinderSideToEnd(double r, double h) {
        return Native.callD("rm_viewfactor_cylinder_side_to_end", r, h);
    }

    /**
     * How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction. Uses single precision.
     *
     * @param r Radius of the cylinder. Finite and greater than 0. (length, one unit for all lengths)
     * @param h Height of the cylinder (distance between the two end disks). Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float cylinderSideToEnd(float r, float h) {
        return Native.callF("rm_viewfactor_cylinder_side_to_end_f32", r, h);
    }

    /**
     * How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can.
     *
     * @param r Radius of the cylinder. Finite and greater than 0. (length, one unit for all lengths)
     * @param h Height of the cylinder (distance between the two end disks). Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double cylinderSideToSelf(double r, double h) {
        return Native.callD("rm_viewfactor_cylinder_side_to_self", r, h);
    }

    /**
     * How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can. Uses single precision.
     *
     * @param r Radius of the cylinder. Finite and greater than 0. (length, one unit for all lengths)
     * @param h Height of the cylinder (distance between the two end disks). Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float cylinderSideToSelf(float r, float h) {
        return Native.callF("rm_viewfactor_cylinder_side_to_self_f32", r, h);
    }

    /**
     * How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target.
     *
     * @param r Radius of the disk. Finite and greater than 0. (length, one unit for all lengths)
     * @param h Distance from the centre of the sphere to the plane of the disk. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double sphereToCoaxialDisk(double r, double h) {
        return Native.callD("rm_viewfactor_sphere_to_coaxial_disk", r, h);
    }

    /**
     * How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target. Uses single precision.
     *
     * @param r Radius of the disk. Finite and greater than 0. (length, one unit for all lengths)
     * @param h Distance from the centre of the sphere to the plane of the disk. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float sphereToCoaxialDisk(float r, float h) {
        return Native.callF("rm_viewfactor_sphere_to_coaxial_disk_f32", r, h);
    }

    /**
     * How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre.
     *
     * @param a First side of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
     * @param b Second side of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
     * @param h Distance from the centre of the sphere to the plane of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double sphereToRectangleCorner(double a, double b, double h) {
        return Native.callD("rm_viewfactor_sphere_to_rectangle_corner", a, b, h);
    }

    /**
     * How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre. Uses single precision.
     *
     * @param a First side of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
     * @param b Second side of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
     * @param h Distance from the centre of the sphere to the plane of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float sphereToRectangleCorner(float a, float b, float h) {
        return Native.callF("rm_viewfactor_sphere_to_rectangle_corner_f32", a, b, h);
    }

    /**
     * How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell.
     *
     * @param r_inner Radius of the inner sphere. Finite and greater than 0. (length, one unit for all lengths)
     * @param r_outer Radius of the outer sphere. Finite, greater than 0 and greater than <code>r_inner</code>. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double concentricSpheres(double r_inner, double r_outer) {
        return Native.callD("rm_viewfactor_concentric_spheres", r_inner, r_outer);
    }

    /**
     * How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell. Uses single precision.
     *
     * @param r_inner Radius of the inner sphere. Finite and greater than 0. (length, one unit for all lengths)
     * @param r_outer Radius of the outer sphere. Finite, greater than 0 and greater than <code>r_inner</code>. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float concentricSpheres(float r_inner, float r_outer) {
        return Native.callF("rm_viewfactor_concentric_spheres_f32", r_inner, r_outer);
    }

    /**
     * How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides.
     *
     * @param crossed Sum of the lengths of the two crossed strings. Finite and greater than 0. (length, one unit for all lengths)
     * @param uncrossed Sum of the lengths of the two uncrossed strings. Finite and greater than 0. (length, one unit for all lengths)
     * @param w1 Width of the first strip. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double crossedStrings(double crossed, double uncrossed, double w1) {
        return Native.callD("rm_viewfactor_crossed_strings", crossed, uncrossed, w1);
    }

    /**
     * How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides. Uses single precision.
     *
     * @param crossed Sum of the lengths of the two crossed strings. Finite and greater than 0. (length, one unit for all lengths)
     * @param uncrossed Sum of the lengths of the two uncrossed strings. Finite and greater than 0. (length, one unit for all lengths)
     * @param w1 Width of the first strip. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float crossedStrings(float crossed, float uncrossed, float w1) {
        return Native.callF("rm_viewfactor_crossed_strings_f32", crossed, uncrossed, w1);
    }

    /**
     * How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width.
     *
     * @param w Width of both strips. Finite and greater than 0. (length, one unit for all lengths)
     * @param h Distance between the strips. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double parallelStrips(double w, double h) {
        return Native.callD("rm_viewfactor_parallel_strips", w, h);
    }

    /**
     * How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width. Uses single precision.
     *
     * @param w Width of both strips. Finite and greater than 0. (length, one unit for all lengths)
     * @param h Distance between the strips. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float parallelStrips(float w, float h) {
        return Native.callF("rm_viewfactor_parallel_strips_f32", w, h);
    }

    /**
     * How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof.
     *
     * @param w1 Width of the first strip. Finite and greater than 0. (length, one unit for all lengths)
     * @param w2 Width of the second strip. Finite and greater than 0. (length, one unit for all lengths)
     * @param angle Angle between the two strips. Finite, greater than 0 and less than pi. (radian)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double stripsCommonEdge(double w1, double w2, double angle) {
        return Native.callD("rm_viewfactor_strips_common_edge", w1, w2, angle);
    }

    /**
     * How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof. Uses single precision.
     *
     * @param w1 Width of the first strip. Finite and greater than 0. (length, one unit for all lengths)
     * @param w2 Width of the second strip. Finite and greater than 0. (length, one unit for all lengths)
     * @param angle Angle between the two strips. Finite, greater than 0 and less than pi. (radian)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float stripsCommonEdge(float w1, float w2, float angle) {
        return Native.callF("rm_viewfactor_strips_common_edge_f32", w1, w2, angle);
    }

    /**
     * How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips.
     *
     * @param w1 Width of the first strip. Finite and greater than 0. (length, one unit for all lengths)
     * @param w2 Width of the second strip. Finite and greater than 0. (length, one unit for all lengths)
     * @param s Sideways shift of the start of the second strip; it can be negative. Finite number, any sign. (length, same unit as the other lengths)
     * @param h Distance between the strips. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double parallelStripsOffset(double w1, double w2, double s, double h) {
        return Native.callD("rm_viewfactor_parallel_strips_offset", w1, w2, s, h);
    }

    /**
     * How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips. Uses single precision.
     *
     * @param w1 Width of the first strip. Finite and greater than 0. (length, one unit for all lengths)
     * @param w2 Width of the second strip. Finite and greater than 0. (length, one unit for all lengths)
     * @param s Sideways shift of the start of the second strip; it can be negative. Finite number, any sign. (length, same unit as the other lengths)
     * @param h Distance between the strips. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float parallelStripsOffset(float w1, float w2, float s, float h) {
        return Native.callF("rm_viewfactor_parallel_strips_offset_f32", w1, w2, s, h);
    }

    /**
     * How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side.
     *
     * @param r Radius of both cylinders. Finite and greater than 0. (length, one unit for all lengths)
     * @param d Distance between the two axes. Finite and at least <code>2 r</code> (the pipes may touch, but not overlap). (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double parallelCylinders(double r, double d) {
        return Native.callD("rm_viewfactor_parallel_cylinders", r, d);
    }

    /**
     * How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side. Uses single precision.
     *
     * @param r Radius of both cylinders. Finite and greater than 0. (length, one unit for all lengths)
     * @param d Distance between the two axes. Finite and at least <code>2 r</code> (the pipes may touch, but not overlap). (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float parallelCylinders(float r, float d) {
        return Native.callF("rm_viewfactor_parallel_cylinders_f32", r, d);
    }

    /**
     * How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe.
     *
     * @param r_inner Radius of the inner cylinder. Finite and greater than 0. (length, one unit for all lengths)
     * @param r_outer Radius of the outer cylinder. Finite, greater than 0 and greater than <code>r_inner</code>. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double concentricCylinders(double r_inner, double r_outer) {
        return Native.callD("rm_viewfactor_concentric_cylinders", r_inner, r_outer);
    }

    /**
     * How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe. Uses single precision.
     *
     * @param r_inner Radius of the inner cylinder. Finite and greater than 0. (length, one unit for all lengths)
     * @param r_outer Radius of the outer cylinder. Finite, greater than 0 and greater than <code>r_inner</code>. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float concentricCylinders(float r_inner, float r_outer) {
        return Native.callF("rm_viewfactor_concentric_cylinders_f32", r_inner, r_outer);
    }

    /**
     * How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger.
     *
     * @param d Outer diameter of one tube. Finite and greater than 0. (length, one unit for all lengths)
     * @param s Distance between the centres of two next tubes (the pitch). Finite and at least <code>d</code>. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double planeToTubeRow(double d, double s) {
        return Native.callD("rm_viewfactor_plane_to_tube_row", d, s);
    }

    /**
     * How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger. Uses single precision.
     *
     * @param d Outer diameter of one tube. Finite and greater than 0. (length, one unit for all lengths)
     * @param s Distance between the centres of two next tubes (the pitch). Finite and at least <code>d</code>. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float planeToTubeRow(float d, float s) {
        return Native.callF("rm_viewfactor_plane_to_tube_row_f32", d, s);
    }

    /**
     * How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees.
     *
     * @param r Radius of the cylinder. Finite and greater than 0. (length, one unit for all lengths)
     * @param b1 Start of the strip, measured on the plane from the foot of the pipe axis. Finite number, any sign. (length, same unit as the other lengths)
     * @param b2 End of the strip. Finite and greater than <code>b1</code>. (length, same unit as the other lengths)
     * @param c Distance from the pipe axis to the plane. Finite and greater than <code>r</code>. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double stripToCylinder(double r, double b1, double b2, double c) {
        return Native.callD("rm_viewfactor_strip_to_cylinder", r, b1, b2, c);
    }

    /**
     * How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees. Uses single precision.
     *
     * @param r Radius of the cylinder. Finite and greater than 0. (length, one unit for all lengths)
     * @param b1 Start of the strip, measured on the plane from the foot of the pipe axis. Finite number, any sign. (length, same unit as the other lengths)
     * @param b2 End of the strip. Finite and greater than <code>b1</code>. (length, same unit as the other lengths)
     * @param c Distance from the pipe axis to the plane. Finite and greater than <code>r</code>. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float stripToCylinder(float r, float b1, float b2, float c) {
        return Native.callF("rm_viewfactor_strip_to_cylinder_f32", r, b1, b2, c);
    }

    /**
     * How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall.
     *
     * @param a First side of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
     * @param b Second side of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
     * @param c Distance from the patch to the plane of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double elementToParallelRectangle(double a, double b, double c) {
        return Native.callD("rm_viewfactor_element_to_parallel_rectangle", a, b, c);
    }

    /**
     * How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall. Uses single precision.
     *
     * @param a First side of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
     * @param b Second side of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
     * @param c Distance from the patch to the plane of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float elementToParallelRectangle(float a, float b, float c) {
        return Native.callF("rm_viewfactor_element_to_parallel_rectangle_f32", a, b, c);
    }

    /**
     * How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall.
     *
     * @param a Length of the rectangle side that lies in the plane of the patch. Finite and greater than 0. (length, one unit for all lengths)
     * @param b Height of the rectangle, away from the plane of the patch. Finite and greater than 0. (length, one unit for all lengths)
     * @param c Distance from the patch to the plane of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double elementToPerpendicularRectangle(double a, double b, double c) {
        return Native.callD("rm_viewfactor_element_to_perpendicular_rectangle", a, b, c);
    }

    /**
     * How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall. Uses single precision.
     *
     * @param a Length of the rectangle side that lies in the plane of the patch. Finite and greater than 0. (length, one unit for all lengths)
     * @param b Height of the rectangle, away from the plane of the patch. Finite and greater than 0. (length, one unit for all lengths)
     * @param c Distance from the patch to the plane of the rectangle. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float elementToPerpendicularRectangle(float a, float b, float c) {
        return Native.callF("rm_viewfactor_element_to_perpendicular_rectangle_f32", a, b, c);
    }

    /**
     * How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window.
     *
     * @param r Radius of the disk. Finite and greater than 0. (length, one unit for all lengths)
     * @param h Distance from the patch to the disk. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double elementToCoaxialDisk(double r, double h) {
        return Native.callD("rm_viewfactor_element_to_coaxial_disk", r, h);
    }

    /**
     * How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window. Uses single precision.
     *
     * @param r Radius of the disk. Finite and greater than 0. (length, one unit for all lengths)
     * @param h Distance from the patch to the disk. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float elementToCoaxialDisk(float r, float h) {
        return Native.callF("rm_viewfactor_element_to_coaxial_disk_f32", r, h);
    }

    /**
     * How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank.
     *
     * @param r Radius of the sphere. Finite and greater than 0. (length, one unit for all lengths)
     * @param d Distance from the patch to the centre of the sphere. Finite and greater than (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double elementToSphere(double r, double d) {
        return Native.callD("rm_viewfactor_element_to_sphere", r, d);
    }

    /**
     * How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank. Uses single precision.
     *
     * @param r Radius of the sphere. Finite and greater than 0. (length, one unit for all lengths)
     * @param d Distance from the patch to the centre of the sphere. Finite and greater than (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float elementToSphere(float r, float d) {
        return Native.callF("rm_viewfactor_element_to_sphere_f32", r, d);
    }

    /**
     * How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles.
     *
     * @param r1 A rectangle with the sides x0, x1, y0 and y1.
     * @param r2 A rectangle with the sides x0, x1, y0 and y1.
     * @param z Distance between the two planes. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double parallelRectanglesOffset(Rect r1, Rect r2, double z) {
        return (Double) Native.invoke("rm_viewfactor_parallel_rectangles_offset", new Object[] {r1, r2, z}, 1);
    }

    /**
     * How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles. Uses single precision.
     *
     * @param r1 A rectangle with the sides x0, x1, y0 and y1.
     * @param r2 A rectangle with the sides x0, x1, y0 and y1.
     * @param z Distance between the two planes. Finite and greater than 0. (length, one unit for all lengths)
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float parallelRectanglesOffset(RectF32 r1, RectF32 r2, float z) {
        return (Float) Native.invoke("rm_viewfactor_parallel_rectangles_offset_f32", new Object[] {r1, r2, z}, 2);
    }

    /**
     * You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left.
     *
     * @param known The known view factors of one surface to the other surfaces.
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double summationRemainder(double[] known) {
        return (Double) Native.invoke("rm_viewfactor_summation_remainder", new Object[] {known}, 1);
    }

    /**
     * You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left. Uses single precision.
     *
     * @param known The known view factors of one surface to the other surfaces.
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float summationRemainder(float[] known) {
        return (Float) Native.invoke("rm_viewfactor_summation_remainder_f32", new Object[] {known}, 2);
    }

    /**
     * The view factor from the concave outer side to the convex inner side of equal-length coaxial cylinders.
     *
     * @param r_inner the value of r_inner, see the page of the library
     * @param r_outer the value of r_outer, see the page of the library
     * @param l the value of l, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double coaxialCylindersOuterToInner(double r_inner, double r_outer, double l) {
        return Native.callD("rm_viewfactor_coaxial_cylinders_outer_to_inner", r_inner, r_outer, l);
    }

    /**
     * The view factor from the concave outer side to the convex inner side of equal-length coaxial cylinders. Uses single precision.
     *
     * @param r_inner the value of r_inner, see the page of the library
     * @param r_outer the value of r_outer, see the page of the library
     * @param l the value of l, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float coaxialCylindersOuterToInner(float r_inner, float r_outer, float l) {
        return Native.callF("rm_viewfactor_coaxial_cylinders_outer_to_inner_f32", r_inner, r_outer, l);
    }

    /**
     * The view factor from the convex inner side to the concave outer side of equal-length coaxial cylinders.
     *
     * @param r_inner the value of r_inner, see the page of the library
     * @param r_outer the value of r_outer, see the page of the library
     * @param l the value of l, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double coaxialCylindersInnerToOuter(double r_inner, double r_outer, double l) {
        return Native.callD("rm_viewfactor_coaxial_cylinders_inner_to_outer", r_inner, r_outer, l);
    }

    /**
     * The view factor from the convex inner side to the concave outer side of equal-length coaxial cylinders. Uses single precision.
     *
     * @param r_inner the value of r_inner, see the page of the library
     * @param r_outer the value of r_outer, see the page of the library
     * @param l the value of l, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float coaxialCylindersInnerToOuter(float r_inner, float r_outer, float l) {
        return Native.callF("rm_viewfactor_coaxial_cylinders_inner_to_outer_f32", r_inner, r_outer, l);
    }

    /**
     * The view factor from the concave outer side to itself of equal-length coaxial cylinders.
     *
     * @param r_inner the value of r_inner, see the page of the library
     * @param r_outer the value of r_outer, see the page of the library
     * @param l the value of l, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double coaxialCylindersOuterToSelf(double r_inner, double r_outer, double l) {
        return Native.callD("rm_viewfactor_coaxial_cylinders_outer_to_self", r_inner, r_outer, l);
    }

    /**
     * The view factor from the concave outer side to itself of equal-length coaxial cylinders. Uses single precision.
     *
     * @param r_inner the value of r_inner, see the page of the library
     * @param r_outer the value of r_outer, see the page of the library
     * @param l the value of l, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float coaxialCylindersOuterToSelf(float r_inner, float r_outer, float l) {
        return Native.callF("rm_viewfactor_coaxial_cylinders_outer_to_self_f32", r_inner, r_outer, l);
    }

    /**
     * The view factor from the concave outer side to one end annulus of equal-length coaxial cylinders.
     *
     * @param r_inner the value of r_inner, see the page of the library
     * @param r_outer the value of r_outer, see the page of the library
     * @param l the value of l, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double coaxialCylindersOuterToEnd(double r_inner, double r_outer, double l) {
        return Native.callD("rm_viewfactor_coaxial_cylinders_outer_to_end", r_inner, r_outer, l);
    }

    /**
     * The view factor from the concave outer side to one end annulus of equal-length coaxial cylinders. Uses single precision.
     *
     * @param r_inner the value of r_inner, see the page of the library
     * @param r_outer the value of r_outer, see the page of the library
     * @param l the value of l, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float coaxialCylindersOuterToEnd(float r_inner, float r_outer, float l) {
        return Native.callF("rm_viewfactor_coaxial_cylinders_outer_to_end_f32", r_inner, r_outer, l);
    }

    /**
     * View factor from a coaxial parallel annulus to a disk.
     *
     * @param r_inner the value of r_inner, see the page of the library
     * @param r_outer the value of r_outer, see the page of the library
     * @param r2 the value of r2, see the page of the library
     * @param h the value of h, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double annulusToCoaxialDisk(double r_inner, double r_outer, double r2, double h) {
        return Native.callD("rm_viewfactor_annulus_to_coaxial_disk", r_inner, r_outer, r2, h);
    }

    /**
     * View factor from a coaxial parallel annulus to a disk. Uses single precision.
     *
     * @param r_inner the value of r_inner, see the page of the library
     * @param r_outer the value of r_outer, see the page of the library
     * @param r2 the value of r2, see the page of the library
     * @param h the value of h, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float annulusToCoaxialDisk(float r_inner, float r_outer, float r2, float h) {
        return Native.callF("rm_viewfactor_annulus_to_coaxial_disk_f32", r_inner, r_outer, r2, h);
    }

    /**
     * View factor between coaxial parallel annuli, using disk superposition and reciprocity.
     *
     * @param r1_inner the value of r1_inner, see the page of the library
     * @param r1_outer the value of r1_outer, see the page of the library
     * @param r2_inner the value of r2_inner, see the page of the library
     * @param r2_outer the value of r2_outer, see the page of the library
     * @param h the value of h, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double annulusToCoaxialAnnulus(double r1_inner, double r1_outer, double r2_inner, double r2_outer, double h) {
        return Native.callD("rm_viewfactor_annulus_to_coaxial_annulus", r1_inner, r1_outer, r2_inner, r2_outer, h);
    }

    /**
     * View factor between coaxial parallel annuli, using disk superposition and reciprocity. Uses single precision.
     *
     * @param r1_inner the value of r1_inner, see the page of the library
     * @param r1_outer the value of r1_outer, see the page of the library
     * @param r2_inner the value of r2_inner, see the page of the library
     * @param r2_outer the value of r2_outer, see the page of the library
     * @param h the value of h, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float annulusToCoaxialAnnulus(float r1_inner, float r1_outer, float r2_inner, float r2_outer, float h) {
        return Native.callF("rm_viewfactor_annulus_to_coaxial_annulus_f32", r1_inner, r1_outer, r2_inner, r2_outer, h);
    }

    /**
     * View factor from the origin, normal +z, to a rectangle in the plane <code>z = c</code>.
     *
     * @param x0 the value of x0, see the page of the library
     * @param x1 the value of x1, see the page of the library
     * @param y0 the value of y0, see the page of the library
     * @param y1 the value of y1, see the page of the library
     * @param c the value of c, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double elementToParallelRectangleOffset(double x0, double x1, double y0, double y1, double c) {
        return Native.callD("rm_viewfactor_element_to_parallel_rectangle_offset", x0, x1, y0, y1, c);
    }

    /**
     * View factor from the origin, normal +z, to a rectangle in the plane <code>z = c</code>. Uses single precision.
     *
     * @param x0 the value of x0, see the page of the library
     * @param x1 the value of x1, see the page of the library
     * @param y0 the value of y0, see the page of the library
     * @param y1 the value of y1, see the page of the library
     * @param c the value of c, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float elementToParallelRectangleOffset(float x0, float x1, float y0, float y1, float c) {
        return Native.callF("rm_viewfactor_element_to_parallel_rectangle_offset_f32", x0, x1, y0, y1, c);
    }

    /**
     * View factor from the origin, normal +z, to a rectangle facing it in <code>x = d &gt; 0</code>.
     *
     * @param d the value of d, see the page of the library
     * @param y0 the value of y0, see the page of the library
     * @param y1 the value of y1, see the page of the library
     * @param z0 the value of z0, see the page of the library
     * @param z1 the value of z1, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double elementToPerpendicularRectangleOffset(double d, double y0, double y1, double z0, double z1) {
        return Native.callD("rm_viewfactor_element_to_perpendicular_rectangle_offset", d, y0, y1, z0, z1);
    }

    /**
     * View factor from the origin, normal +z, to a rectangle facing it in <code>x = d &gt; 0</code>. Uses single precision.
     *
     * @param d the value of d, see the page of the library
     * @param y0 the value of y0, see the page of the library
     * @param y1 the value of y1, see the page of the library
     * @param z0 the value of z0, see the page of the library
     * @param z1 the value of z1, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float elementToPerpendicularRectangleOffset(float d, float y0, float y1, float z0, float z1) {
        return Native.callF("rm_viewfactor_element_to_perpendicular_rectangle_offset_f32", d, y0, y1, z0, z1);
    }

    /**
     * View factor to a parallel disk of radius <code>r</code>, height <code>h</code>, and axis offset <code>e</code>.
     *
     * @param r the value of r, see the page of the library
     * @param h the value of h, see the page of the library
     * @param e the value of e, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double elementToParallelDiskOffset(double r, double h, double e) {
        return Native.callD("rm_viewfactor_element_to_parallel_disk_offset", r, h, e);
    }

    /**
     * View factor to a parallel disk of radius <code>r</code>, height <code>h</code>, and axis offset <code>e</code>. Uses single precision.
     *
     * @param r the value of r, see the page of the library
     * @param h the value of h, see the page of the library
     * @param e the value of e, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float elementToParallelDiskOffset(float r, float h, float e) {
        return Native.callF("rm_viewfactor_element_to_parallel_disk_offset_f32", r, h, e);
    }

    /**
     * View factor to a parallel annulus with radii <code>r_inner &lt; r_outer</code> and offset <code>e</code>.
     *
     * @param r_inner the value of r_inner, see the page of the library
     * @param r_outer the value of r_outer, see the page of the library
     * @param h the value of h, see the page of the library
     * @param e the value of e, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double elementToParallelAnnulusOffset(double r_inner, double r_outer, double h, double e) {
        return Native.callD("rm_viewfactor_element_to_parallel_annulus_offset", r_inner, r_outer, h, e);
    }

    /**
     * View factor to a parallel annulus with radii <code>r_inner &lt; r_outer</code> and offset <code>e</code>. Uses single precision.
     *
     * @param r_inner the value of r_inner, see the page of the library
     * @param r_outer the value of r_outer, see the page of the library
     * @param h the value of h, see the page of the library
     * @param e the value of e, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float elementToParallelAnnulusOffset(float r_inner, float r_outer, float h, float e) {
        return Native.callF("rm_viewfactor_element_to_parallel_annulus_offset_f32", r_inner, r_outer, h, e);
    }

    /**
     * View factor between perpendicular rectangles with parallel edges.
     *
     * @param r1 A rectangle with the sides x0, x1, y0 and y1.
     * @param r2 A rectangle with the sides x0, x1, y0 and y1.
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double perpendicularRectanglesOffset(Rect r1, Rect r2) {
        return (Double) Native.invoke("rm_viewfactor_perpendicular_rectangles_offset", new Object[] {r1, r2}, 1);
    }

    /**
     * View factor between perpendicular rectangles with parallel edges. Uses single precision.
     *
     * @param r1 A rectangle with the sides x0, x1, y0 and y1.
     * @param r2 A rectangle with the sides x0, x1, y0 and y1.
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float perpendicularRectanglesOffset(RectF32 r1, RectF32 r2) {
        return (Float) Native.invoke("rm_viewfactor_perpendicular_rectangles_offset_f32", new Object[] {r1, r2}, 2);
    }

    /**
     * Gray diffuse two-surface enclosure exchange factor, normalized to area <code>a1</code>.
     *
     * @param e1 the value of e1, see the page of the library
     * @param e2 the value of e2, see the page of the library
     * @param a1 the value of a1, see the page of the library
     * @param a2 the value of a2, see the page of the library
     * @param f12 the value of f12, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double twoSurfaceExchange(double e1, double e2, double a1, double a2, double f12) {
        return Native.callD("rm_viewfactor_two_surface_exchange", e1, e2, a1, a2, f12);
    }

    /**
     * Gray diffuse two-surface enclosure exchange factor, normalized to area <code>a1</code>. Uses single precision.
     *
     * @param e1 the value of e1, see the page of the library
     * @param e2 the value of e2, see the page of the library
     * @param a1 the value of a1, see the page of the library
     * @param a2 the value of a2, see the page of the library
     * @param f12 the value of f12, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float twoSurfaceExchange(float e1, float e2, float a1, float a2, float f12) {
        return Native.callF("rm_viewfactor_two_surface_exchange_f32", e1, e2, a1, a2, f12);
    }

    /**
     * Exchange between two gray diffuse surfaces with a third, adiabatic surface.
     *
     * @param e1 the value of e1, see the page of the library
     * @param e2 the value of e2, see the page of the library
     * @param a1 the value of a1, see the page of the library
     * @param a2 the value of a2, see the page of the library
     * @param f12 the value of f12, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double reradiatingExchange(double e1, double e2, double a1, double a2, double f12) {
        return Native.callD("rm_viewfactor_reradiating_exchange", e1, e2, a1, a2, f12);
    }

    /**
     * Exchange between two gray diffuse surfaces with a third, adiabatic surface. Uses single precision.
     *
     * @param e1 the value of e1, see the page of the library
     * @param e2 the value of e2, see the page of the library
     * @param a1 the value of a1, see the page of the library
     * @param a2 the value of a2, see the page of the library
     * @param f12 the value of f12, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float reradiatingExchange(float e1, float e2, float a1, float a2, float f12) {
        return Native.callF("rm_viewfactor_reradiating_exchange_f32", e1, e2, a1, a2, f12);
    }

    /**
     * Sphere at the origin to a rectangle in the plane <code>z = h</code>.
     *
     * @param x0 the value of x0, see the page of the library
     * @param x1 the value of x1, see the page of the library
     * @param y0 the value of y0, see the page of the library
     * @param y1 the value of y1, see the page of the library
     * @param h the value of h, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double sphereToParallelRectangleOffset(double x0, double x1, double y0, double y1, double h) {
        return Native.callD("rm_viewfactor_sphere_to_parallel_rectangle_offset", x0, x1, y0, y1, h);
    }

    /**
     * Sphere at the origin to a rectangle in the plane <code>z = h</code>. Uses single precision.
     *
     * @param x0 the value of x0, see the page of the library
     * @param x1 the value of x1, see the page of the library
     * @param y0 the value of y0, see the page of the library
     * @param y1 the value of y1, see the page of the library
     * @param h the value of h, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float sphereToParallelRectangleOffset(float x0, float x1, float y0, float y1, float h) {
        return Native.callF("rm_viewfactor_sphere_to_parallel_rectangle_offset_f32", x0, x1, y0, y1, h);
    }

    /**
     * Sphere to a coaxial annulus, without subtracting nearly equal disk factors.
     *
     * @param r_inner the value of r_inner, see the page of the library
     * @param r_outer the value of r_outer, see the page of the library
     * @param h the value of h, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double sphereToCoaxialAnnulus(double r_inner, double r_outer, double h) {
        return Native.callD("rm_viewfactor_sphere_to_coaxial_annulus", r_inner, r_outer, h);
    }

    /**
     * Sphere to a coaxial annulus, without subtracting nearly equal disk factors. Uses single precision.
     *
     * @param r_inner the value of r_inner, see the page of the library
     * @param r_outer the value of r_outer, see the page of the library
     * @param h the value of h, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float sphereToCoaxialAnnulus(float r_inner, float r_outer, float h) {
        return Native.callF("rm_viewfactor_sphere_to_coaxial_annulus_f32", r_inner, r_outer, h);
    }

    /**
     * The view factor from cylinder 1 (radius <code>r1</code>) to cylinder 2 (radius <code>r2</code>), two
     *
     * @param r1 the value of r1, see the page of the library
     * @param r2 the value of r2, see the page of the library
     * @param d the value of d, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double parallelCylindersUnequal(double r1, double r2, double d) {
        return Native.callD("rm_viewfactor_parallel_cylinders_unequal", r1, r2, d);
    }

    /**
     * The view factor from cylinder 1 (radius <code>r1</code>) to cylinder 2 (radius <code>r2</code>), two Uses single precision.
     *
     * @param r1 the value of r1, see the page of the library
     * @param r2 the value of r2, see the page of the library
     * @param d the value of d, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float parallelCylindersUnequal(float r1, float r2, float d) {
        return Native.callF("rm_viewfactor_parallel_cylinders_unequal_f32", r1, r2, d);
    }

    /**
     * View factor from the lateral surface of a closed right circular cone to its base disk.
     *
     * @param half_angle the value of half_angle, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double coneLateralToBase(double half_angle) {
        return Native.callD("rm_viewfactor_cone_lateral_to_base", half_angle);
    }

    /**
     * View factor from the lateral surface of a closed right circular cone to its base disk. Uses single precision.
     *
     * @param half_angle the value of half_angle, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float coneLateralToBase(float half_angle) {
        return Native.callF("rm_viewfactor_cone_lateral_to_base_f32", half_angle);
    }

    /**
     * View factor from the lateral surface of a closed right circular cone to itself.
     *
     * @param half_angle the value of half_angle, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double coneLateralToLateral(double half_angle) {
        return Native.callD("rm_viewfactor_cone_lateral_to_lateral", half_angle);
    }

    /**
     * View factor from the lateral surface of a closed right circular cone to itself. Uses single precision.
     *
     * @param half_angle the value of half_angle, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float coneLateralToLateral(float half_angle) {
        return Native.callF("rm_viewfactor_cone_lateral_to_lateral_f32", half_angle);
    }

    /**
     * View factor from an end disk of a conical frustum to its lateral surface.
     *
     * @param r_end the value of r_end, see the page of the library
     * @param r_other the value of r_other, see the page of the library
     * @param h the value of h, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double frustumEndToLateral(double r_end, double r_other, double h) {
        return Native.callD("rm_viewfactor_frustum_end_to_lateral", r_end, r_other, h);
    }

    /**
     * View factor from an end disk of a conical frustum to its lateral surface. Uses single precision.
     *
     * @param r_end the value of r_end, see the page of the library
     * @param r_other the value of r_other, see the page of the library
     * @param h the value of h, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float frustumEndToLateral(float r_end, float r_other, float h) {
        return Native.callF("rm_viewfactor_frustum_end_to_lateral_f32", r_end, r_other, h);
    }

    /**
     * View factor from the lateral surface of a conical frustum to one of its end disks.
     *
     * @param r_end the value of r_end, see the page of the library
     * @param r_other the value of r_other, see the page of the library
     * @param h the value of h, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double frustumLateralToEnd(double r_end, double r_other, double h) {
        return Native.callD("rm_viewfactor_frustum_lateral_to_end", r_end, r_other, h);
    }

    /**
     * View factor from the lateral surface of a conical frustum to one of its end disks. Uses single precision.
     *
     * @param r_end the value of r_end, see the page of the library
     * @param r_other the value of r_other, see the page of the library
     * @param h the value of h, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float frustumLateralToEnd(float r_end, float r_other, float h) {
        return Native.callF("rm_viewfactor_frustum_lateral_to_end_f32", r_end, r_other, h);
    }

    /**
     * View factor from the lateral surface of a conical frustum to itself.
     *
     * @param r1 the value of r1, see the page of the library
     * @param r2 the value of r2, see the page of the library
     * @param h the value of h, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double frustumLateralToLateral(double r1, double r2, double h) {
        return Native.callD("rm_viewfactor_frustum_lateral_to_lateral", r1, r2, h);
    }

    /**
     * View factor from the lateral surface of a conical frustum to itself. Uses single precision.
     *
     * @param r1 the value of r1, see the page of the library
     * @param r2 the value of r2, see the page of the library
     * @param h the value of h, see the page of the library
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float frustumLateralToLateral(float r1, float r2, float h) {
        return Native.callF("rm_viewfactor_frustum_lateral_to_lateral_f32", r1, r2, h);
    }

    /**
     * Exchange factor for infinite parallel gray plates with <code>shields</code> identical shields.
     *
     * @param e1 the value of e1, see the page of the library
     * @param e2 the value of e2, see the page of the library
     * @param e_shield the value of e_shield, see the page of the library
     * @param shields Number of shields, from 0.
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double shieldedPlatesExchange(double e1, double e2, double e_shield, int shields) {
        return (Double) Native.invoke("rm_viewfactor_shielded_plates_exchange", new Object[] {e1, e2, e_shield, shields}, 1);
    }

    /**
     * Exchange factor for infinite parallel gray plates with <code>shields</code> identical shields. Uses single precision.
     *
     * @param e1 the value of e1, see the page of the library
     * @param e2 the value of e2, see the page of the library
     * @param e_shield the value of e_shield, see the page of the library
     * @param shields Number of shields, from 0.
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float shieldedPlatesExchange(float e1, float e2, float e_shield, int shields) {
        return (Float) Native.invoke("rm_viewfactor_shielded_plates_exchange_f32", new Object[] {e1, e2, e_shield, shields}, 2);
    }

    /**
     * Sphere at the origin to a triangle, using its unsigned solid angle and nested hypot norms.
     *
     * @param p0 A corner of the triangle as three coordinates x, y, z.
     * @param p1 A corner of the triangle as three coordinates x, y, z.
     * @param p2 A corner of the triangle as three coordinates x, y, z.
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static double sphereToTriangle(double[] p0, double[] p1, double[] p2) {
        Native.require3(p0, "p0");
        Native.require3(p1, "p1");
        Native.require3(p2, "p2");
        return (Double) Native.invoke("rm_viewfactor_sphere_to_triangle", new Object[] {new Native.Ptr(p0), new Native.Ptr(p1), new Native.Ptr(p2)}, 1);
    }

    /**
     * Sphere at the origin to a triangle, using its unsigned solid angle and nested hypot norms. Uses single precision.
     *
     * @param p0 A corner of the triangle as three coordinates x, y, z.
     * @param p1 A corner of the triangle as three coordinates x, y, z.
     * @param p2 A corner of the triangle as three coordinates x, y, z.
     * @return the result of the function (no unit for a view factor)
     * @throws ViewFactorException when the library rejects the input
     */
    public static float sphereToTriangle(float[] p0, float[] p1, float[] p2) {
        Native.require3(p0, "p0");
        Native.require3(p1, "p1");
        Native.require3(p2, "p2");
        return (Float) Native.invoke("rm_viewfactor_sphere_to_triangle_f32", new Object[] {new Native.Ptr(p0), new Native.Ptr(p1), new Native.Ptr(p2)}, 2);
    }

    /**
     * Net outward heat flows of an n-surface gray diffuse enclosure.
     *
     * @param n Number of surfaces, at least 1.
     * @param f View factors, row by row, n by n.
     * @param area Surface areas, one per surface.
     * @param emissivity Emissivities, one per surface.
     * @param eb Black-body emissive powers, one per surface.
     * @return the heat flows, one per surface
     * @throws ViewFactorException when the library rejects the input
     */
    public static double[] grayEnclosureHeatFlows(int n, double[] f, double[] area, double[] emissivity, double[] eb) {
        int count = Math.max(n, 0);
        long workLength = (long) count * (count + 1L);
        if (workLength > Integer.MAX_VALUE - 8) {
            throw new IllegalArgumentException("n is too large");
        }
        double[] work = new double[(int) workLength];
        double[] q = new double[count];
        Native.invoke("rm_viewfactor_gray_enclosure_heat_flows", new Object[] {(long) n, f, area, emissivity, eb, new Native.Out(work), new Native.Out(q)}, 0);
        return q;
    }

    /**
     * Net outward heat flows of an n-surface gray diffuse enclosure. Uses single precision.
     *
     * @param n Number of surfaces, at least 1.
     * @param f View factors, row by row, n by n.
     * @param area Surface areas, one per surface.
     * @param emissivity Emissivities, one per surface.
     * @param eb Black-body emissive powers, one per surface.
     * @return the heat flows, one per surface
     * @throws ViewFactorException when the library rejects the input
     */
    public static float[] grayEnclosureHeatFlows(int n, float[] f, float[] area, float[] emissivity, float[] eb) {
        int count = Math.max(n, 0);
        long workLength = (long) count * (count + 1L);
        if (workLength > Integer.MAX_VALUE - 8) {
            throw new IllegalArgumentException("n is too large");
        }
        float[] work = new float[(int) workLength];
        float[] q = new float[count];
        Native.invoke("rm_viewfactor_gray_enclosure_heat_flows_f32", new Object[] {(long) n, f, area, emissivity, eb, new Native.Out(work), new Native.Out(q)}, 0);
        return q;
    }

    /**
     * Gives the reverse view factor from the two areas. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param f12 the measured f12
     * @param a1 the measured a1
     * @param a2 the measured a2
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult reciprocity(Measured f12, Measured a1, Measured a2) {
        return reciprocityPropagate(new double[] {f12.value(), a1.value(), a2.value()}, new double[] {f12.stdDev(), a1.stdDev(), a2.stdDev()}, null);
    }

    /**
     * Gives the reverse view factor from the two areas. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult reciprocityPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_reciprocity_propagate", new String[] {"f12", "a1", "a2"}, value, stdDev, corr);
    }

    /**
     * Gives the view factor between two equal rectangles that face each other. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param a the measured a
     * @param b the measured b
     * @param c the measured c
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult parallelRectangles(Measured a, Measured b, Measured c) {
        return parallelRectanglesPropagate(new double[] {a.value(), b.value(), c.value()}, new double[] {a.stdDev(), b.stdDev(), c.stdDev()}, null);
    }

    /**
     * Gives the view factor between two equal rectangles that face each other. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult parallelRectanglesPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_parallel_rectangles_propagate", new String[] {"a", "b", "c"}, value, stdDev, corr);
    }

    /**
     * Gives the view factor between two rectangles that share an edge at a right angle. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param w the measured w
     * @param h the measured h
     * @param l the measured l
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult perpendicularRectangles(Measured w, Measured h, Measured l) {
        return perpendicularRectanglesPropagate(new double[] {w.value(), h.value(), l.value()}, new double[] {w.stdDev(), h.stdDev(), l.stdDev()}, null);
    }

    /**
     * Gives the view factor between two rectangles that share an edge at a right angle. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult perpendicularRectanglesPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_perpendicular_rectangles_propagate", new String[] {"w", "h", "l"}, value, stdDev, corr);
    }
}
