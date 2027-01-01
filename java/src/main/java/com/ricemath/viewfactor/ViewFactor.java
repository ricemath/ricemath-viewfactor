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

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r1 the measured r1
     * @param r2 the measured r2
     * @param h the measured h
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult coaxialDisks(Measured r1, Measured r2, Measured h) {
        return coaxialDisksPropagate(new double[] {r1.value(), r2.value(), h.value()}, new double[] {r1.stdDev(), r2.stdDev(), h.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult coaxialDisksPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_coaxial_disks_propagate", new String[] {"r1", "r2", "h"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r1 the measured r1
     * @param r_inner the measured r_inner
     * @param r_outer the measured r_outer
     * @param h the measured h
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult diskToCoaxialAnnulus(Measured r1, Measured r_inner, Measured r_outer, Measured h) {
        return diskToCoaxialAnnulusPropagate(new double[] {r1.value(), r_inner.value(), r_outer.value(), h.value()}, new double[] {r1.stdDev(), r_inner.stdDev(), r_outer.stdDev(), h.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult diskToCoaxialAnnulusPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_disk_to_coaxial_annulus_propagate", new String[] {"r1", "r_inner", "r_outer", "h"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r the measured r
     * @param h the measured h
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult cylinderEndToEnd(Measured r, Measured h) {
        return cylinderEndToEndPropagate(new double[] {r.value(), h.value()}, new double[] {r.stdDev(), h.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult cylinderEndToEndPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_cylinder_end_to_end_propagate", new String[] {"r", "h"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r the measured r
     * @param h the measured h
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult cylinderEndToSide(Measured r, Measured h) {
        return cylinderEndToSidePropagate(new double[] {r.value(), h.value()}, new double[] {r.stdDev(), h.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult cylinderEndToSidePropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_cylinder_end_to_side_propagate", new String[] {"r", "h"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r the measured r
     * @param h the measured h
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult cylinderSideToEnd(Measured r, Measured h) {
        return cylinderSideToEndPropagate(new double[] {r.value(), h.value()}, new double[] {r.stdDev(), h.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult cylinderSideToEndPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_cylinder_side_to_end_propagate", new String[] {"r", "h"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r the measured r
     * @param h the measured h
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult cylinderSideToSelf(Measured r, Measured h) {
        return cylinderSideToSelfPropagate(new double[] {r.value(), h.value()}, new double[] {r.stdDev(), h.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult cylinderSideToSelfPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_cylinder_side_to_self_propagate", new String[] {"r", "h"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r the measured r
     * @param h the measured h
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult sphereToCoaxialDisk(Measured r, Measured h) {
        return sphereToCoaxialDiskPropagate(new double[] {r.value(), h.value()}, new double[] {r.stdDev(), h.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult sphereToCoaxialDiskPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_sphere_to_coaxial_disk_propagate", new String[] {"r", "h"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param a the measured a
     * @param b the measured b
     * @param h the measured h
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult sphereToRectangleCorner(Measured a, Measured b, Measured h) {
        return sphereToRectangleCornerPropagate(new double[] {a.value(), b.value(), h.value()}, new double[] {a.stdDev(), b.stdDev(), h.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult sphereToRectangleCornerPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_sphere_to_rectangle_corner_propagate", new String[] {"a", "b", "h"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r_inner the measured r_inner
     * @param r_outer the measured r_outer
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult concentricSpheres(Measured r_inner, Measured r_outer) {
        return concentricSpheresPropagate(new double[] {r_inner.value(), r_outer.value()}, new double[] {r_inner.stdDev(), r_outer.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult concentricSpheresPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_concentric_spheres_propagate", new String[] {"r_inner", "r_outer"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param crossed the measured crossed
     * @param uncrossed the measured uncrossed
     * @param w1 the measured w1
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult crossedStrings(Measured crossed, Measured uncrossed, Measured w1) {
        return crossedStringsPropagate(new double[] {crossed.value(), uncrossed.value(), w1.value()}, new double[] {crossed.stdDev(), uncrossed.stdDev(), w1.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult crossedStringsPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_crossed_strings_propagate", new String[] {"crossed", "uncrossed", "w1"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param w the measured w
     * @param h the measured h
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult parallelStrips(Measured w, Measured h) {
        return parallelStripsPropagate(new double[] {w.value(), h.value()}, new double[] {w.stdDev(), h.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult parallelStripsPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_parallel_strips_propagate", new String[] {"w", "h"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param w1 the measured w1
     * @param w2 the measured w2
     * @param angle the measured angle
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult stripsCommonEdge(Measured w1, Measured w2, Measured angle) {
        return stripsCommonEdgePropagate(new double[] {w1.value(), w2.value(), angle.value()}, new double[] {w1.stdDev(), w2.stdDev(), angle.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult stripsCommonEdgePropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_strips_common_edge_propagate", new String[] {"w1", "w2", "angle"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param w1 the measured w1
     * @param w2 the measured w2
     * @param s the measured s
     * @param h the measured h
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult parallelStripsOffset(Measured w1, Measured w2, Measured s, Measured h) {
        return parallelStripsOffsetPropagate(new double[] {w1.value(), w2.value(), s.value(), h.value()}, new double[] {w1.stdDev(), w2.stdDev(), s.stdDev(), h.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult parallelStripsOffsetPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_parallel_strips_offset_propagate", new String[] {"w1", "w2", "s", "h"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r the measured r
     * @param d the measured d
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult parallelCylinders(Measured r, Measured d) {
        return parallelCylindersPropagate(new double[] {r.value(), d.value()}, new double[] {r.stdDev(), d.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult parallelCylindersPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_parallel_cylinders_propagate", new String[] {"r", "d"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r_inner the measured r_inner
     * @param r_outer the measured r_outer
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult concentricCylinders(Measured r_inner, Measured r_outer) {
        return concentricCylindersPropagate(new double[] {r_inner.value(), r_outer.value()}, new double[] {r_inner.stdDev(), r_outer.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult concentricCylindersPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_concentric_cylinders_propagate", new String[] {"r_inner", "r_outer"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param d the measured d
     * @param s the measured s
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult planeToTubeRow(Measured d, Measured s) {
        return planeToTubeRowPropagate(new double[] {d.value(), s.value()}, new double[] {d.stdDev(), s.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult planeToTubeRowPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_plane_to_tube_row_propagate", new String[] {"d", "s"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r the measured r
     * @param b1 the measured b1
     * @param b2 the measured b2
     * @param c the measured c
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult stripToCylinder(Measured r, Measured b1, Measured b2, Measured c) {
        return stripToCylinderPropagate(new double[] {r.value(), b1.value(), b2.value(), c.value()}, new double[] {r.stdDev(), b1.stdDev(), b2.stdDev(), c.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult stripToCylinderPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_strip_to_cylinder_propagate", new String[] {"r", "b1", "b2", "c"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param a the measured a
     * @param b the measured b
     * @param c the measured c
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult elementToParallelRectangle(Measured a, Measured b, Measured c) {
        return elementToParallelRectanglePropagate(new double[] {a.value(), b.value(), c.value()}, new double[] {a.stdDev(), b.stdDev(), c.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult elementToParallelRectanglePropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_element_to_parallel_rectangle_propagate", new String[] {"a", "b", "c"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param a the measured a
     * @param b the measured b
     * @param c the measured c
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult elementToPerpendicularRectangle(Measured a, Measured b, Measured c) {
        return elementToPerpendicularRectanglePropagate(new double[] {a.value(), b.value(), c.value()}, new double[] {a.stdDev(), b.stdDev(), c.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult elementToPerpendicularRectanglePropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_element_to_perpendicular_rectangle_propagate", new String[] {"a", "b", "c"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r the measured r
     * @param h the measured h
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult elementToCoaxialDisk(Measured r, Measured h) {
        return elementToCoaxialDiskPropagate(new double[] {r.value(), h.value()}, new double[] {r.stdDev(), h.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult elementToCoaxialDiskPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_element_to_coaxial_disk_propagate", new String[] {"r", "h"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r the measured r
     * @param d the measured d
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult elementToSphere(Measured r, Measured d) {
        return elementToSpherePropagate(new double[] {r.value(), d.value()}, new double[] {r.stdDev(), d.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult elementToSpherePropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_element_to_sphere_propagate", new String[] {"r", "d"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r_inner the measured r_inner
     * @param r_outer the measured r_outer
     * @param l the measured l
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult coaxialCylindersOuterToInner(Measured r_inner, Measured r_outer, Measured l) {
        return coaxialCylindersOuterToInnerPropagate(new double[] {r_inner.value(), r_outer.value(), l.value()}, new double[] {r_inner.stdDev(), r_outer.stdDev(), l.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult coaxialCylindersOuterToInnerPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_coaxial_cylinders_outer_to_inner_propagate", new String[] {"r_inner", "r_outer", "l"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r_inner the measured r_inner
     * @param r_outer the measured r_outer
     * @param l the measured l
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult coaxialCylindersInnerToOuter(Measured r_inner, Measured r_outer, Measured l) {
        return coaxialCylindersInnerToOuterPropagate(new double[] {r_inner.value(), r_outer.value(), l.value()}, new double[] {r_inner.stdDev(), r_outer.stdDev(), l.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult coaxialCylindersInnerToOuterPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_coaxial_cylinders_inner_to_outer_propagate", new String[] {"r_inner", "r_outer", "l"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r_inner the measured r_inner
     * @param r_outer the measured r_outer
     * @param l the measured l
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult coaxialCylindersOuterToSelf(Measured r_inner, Measured r_outer, Measured l) {
        return coaxialCylindersOuterToSelfPropagate(new double[] {r_inner.value(), r_outer.value(), l.value()}, new double[] {r_inner.stdDev(), r_outer.stdDev(), l.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult coaxialCylindersOuterToSelfPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_coaxial_cylinders_outer_to_self_propagate", new String[] {"r_inner", "r_outer", "l"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r_inner the measured r_inner
     * @param r_outer the measured r_outer
     * @param l the measured l
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult coaxialCylindersOuterToEnd(Measured r_inner, Measured r_outer, Measured l) {
        return coaxialCylindersOuterToEndPropagate(new double[] {r_inner.value(), r_outer.value(), l.value()}, new double[] {r_inner.stdDev(), r_outer.stdDev(), l.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult coaxialCylindersOuterToEndPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_coaxial_cylinders_outer_to_end_propagate", new String[] {"r_inner", "r_outer", "l"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r_inner the measured r_inner
     * @param r_outer the measured r_outer
     * @param r2 the measured r2
     * @param h the measured h
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult annulusToCoaxialDisk(Measured r_inner, Measured r_outer, Measured r2, Measured h) {
        return annulusToCoaxialDiskPropagate(new double[] {r_inner.value(), r_outer.value(), r2.value(), h.value()}, new double[] {r_inner.stdDev(), r_outer.stdDev(), r2.stdDev(), h.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult annulusToCoaxialDiskPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_annulus_to_coaxial_disk_propagate", new String[] {"r_inner", "r_outer", "r2", "h"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r1_inner the measured r1_inner
     * @param r1_outer the measured r1_outer
     * @param r2_inner the measured r2_inner
     * @param r2_outer the measured r2_outer
     * @param h the measured h
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult annulusToCoaxialAnnulus(Measured r1_inner, Measured r1_outer, Measured r2_inner, Measured r2_outer, Measured h) {
        return annulusToCoaxialAnnulusPropagate(new double[] {r1_inner.value(), r1_outer.value(), r2_inner.value(), r2_outer.value(), h.value()}, new double[] {r1_inner.stdDev(), r1_outer.stdDev(), r2_inner.stdDev(), r2_outer.stdDev(), h.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult annulusToCoaxialAnnulusPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_annulus_to_coaxial_annulus_propagate", new String[] {"r1_inner", "r1_outer", "r2_inner", "r2_outer", "h"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param x0 the measured x0
     * @param x1 the measured x1
     * @param y0 the measured y0
     * @param y1 the measured y1
     * @param c the measured c
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult elementToParallelRectangleOffset(Measured x0, Measured x1, Measured y0, Measured y1, Measured c) {
        return elementToParallelRectangleOffsetPropagate(new double[] {x0.value(), x1.value(), y0.value(), y1.value(), c.value()}, new double[] {x0.stdDev(), x1.stdDev(), y0.stdDev(), y1.stdDev(), c.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult elementToParallelRectangleOffsetPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_element_to_parallel_rectangle_offset_propagate", new String[] {"x0", "x1", "y0", "y1", "c"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param d the measured d
     * @param y0 the measured y0
     * @param y1 the measured y1
     * @param z0 the measured z0
     * @param z1 the measured z1
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult elementToPerpendicularRectangleOffset(Measured d, Measured y0, Measured y1, Measured z0, Measured z1) {
        return elementToPerpendicularRectangleOffsetPropagate(new double[] {d.value(), y0.value(), y1.value(), z0.value(), z1.value()}, new double[] {d.stdDev(), y0.stdDev(), y1.stdDev(), z0.stdDev(), z1.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult elementToPerpendicularRectangleOffsetPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_element_to_perpendicular_rectangle_offset_propagate", new String[] {"d", "y0", "y1", "z0", "z1"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r the measured r
     * @param h the measured h
     * @param e the measured e
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult elementToParallelDiskOffset(Measured r, Measured h, Measured e) {
        return elementToParallelDiskOffsetPropagate(new double[] {r.value(), h.value(), e.value()}, new double[] {r.stdDev(), h.stdDev(), e.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult elementToParallelDiskOffsetPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_element_to_parallel_disk_offset_propagate", new String[] {"r", "h", "e"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r_inner the measured r_inner
     * @param r_outer the measured r_outer
     * @param h the measured h
     * @param e the measured e
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult elementToParallelAnnulusOffset(Measured r_inner, Measured r_outer, Measured h, Measured e) {
        return elementToParallelAnnulusOffsetPropagate(new double[] {r_inner.value(), r_outer.value(), h.value(), e.value()}, new double[] {r_inner.stdDev(), r_outer.stdDev(), h.stdDev(), e.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult elementToParallelAnnulusOffsetPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_element_to_parallel_annulus_offset_propagate", new String[] {"r_inner", "r_outer", "h", "e"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param e1 the measured e1
     * @param e2 the measured e2
     * @param a1 the measured a1
     * @param a2 the measured a2
     * @param f12 the measured f12
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult twoSurfaceExchange(Measured e1, Measured e2, Measured a1, Measured a2, Measured f12) {
        return twoSurfaceExchangePropagate(new double[] {e1.value(), e2.value(), a1.value(), a2.value(), f12.value()}, new double[] {e1.stdDev(), e2.stdDev(), a1.stdDev(), a2.stdDev(), f12.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult twoSurfaceExchangePropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_two_surface_exchange_propagate", new String[] {"e1", "e2", "a1", "a2", "f12"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param e1 the measured e1
     * @param e2 the measured e2
     * @param a1 the measured a1
     * @param a2 the measured a2
     * @param f12 the measured f12
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult reradiatingExchange(Measured e1, Measured e2, Measured a1, Measured a2, Measured f12) {
        return reradiatingExchangePropagate(new double[] {e1.value(), e2.value(), a1.value(), a2.value(), f12.value()}, new double[] {e1.stdDev(), e2.stdDev(), a1.stdDev(), a2.stdDev(), f12.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult reradiatingExchangePropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_reradiating_exchange_propagate", new String[] {"e1", "e2", "a1", "a2", "f12"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param x0 the measured x0
     * @param x1 the measured x1
     * @param y0 the measured y0
     * @param y1 the measured y1
     * @param h the measured h
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult sphereToParallelRectangleOffset(Measured x0, Measured x1, Measured y0, Measured y1, Measured h) {
        return sphereToParallelRectangleOffsetPropagate(new double[] {x0.value(), x1.value(), y0.value(), y1.value(), h.value()}, new double[] {x0.stdDev(), x1.stdDev(), y0.stdDev(), y1.stdDev(), h.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult sphereToParallelRectangleOffsetPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_sphere_to_parallel_rectangle_offset_propagate", new String[] {"x0", "x1", "y0", "y1", "h"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r_inner the measured r_inner
     * @param r_outer the measured r_outer
     * @param h the measured h
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult sphereToCoaxialAnnulus(Measured r_inner, Measured r_outer, Measured h) {
        return sphereToCoaxialAnnulusPropagate(new double[] {r_inner.value(), r_outer.value(), h.value()}, new double[] {r_inner.stdDev(), r_outer.stdDev(), h.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult sphereToCoaxialAnnulusPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_sphere_to_coaxial_annulus_propagate", new String[] {"r_inner", "r_outer", "h"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r1 the measured r1
     * @param r2 the measured r2
     * @param d the measured d
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult parallelCylindersUnequal(Measured r1, Measured r2, Measured d) {
        return parallelCylindersUnequalPropagate(new double[] {r1.value(), r2.value(), d.value()}, new double[] {r1.stdDev(), r2.stdDev(), d.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult parallelCylindersUnequalPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_parallel_cylinders_unequal_propagate", new String[] {"r1", "r2", "d"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param half_angle the measured half_angle
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult coneLateralToBase(Measured half_angle) {
        return coneLateralToBasePropagate(new double[] {half_angle.value()}, new double[] {half_angle.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult coneLateralToBasePropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_cone_lateral_to_base_propagate", new String[] {"half_angle"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param half_angle the measured half_angle
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult coneLateralToLateral(Measured half_angle) {
        return coneLateralToLateralPropagate(new double[] {half_angle.value()}, new double[] {half_angle.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult coneLateralToLateralPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_cone_lateral_to_lateral_propagate", new String[] {"half_angle"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r_end the measured r_end
     * @param r_other the measured r_other
     * @param h the measured h
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult frustumEndToLateral(Measured r_end, Measured r_other, Measured h) {
        return frustumEndToLateralPropagate(new double[] {r_end.value(), r_other.value(), h.value()}, new double[] {r_end.stdDev(), r_other.stdDev(), h.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult frustumEndToLateralPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_frustum_end_to_lateral_propagate", new String[] {"r_end", "r_other", "h"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r_end the measured r_end
     * @param r_other the measured r_other
     * @param h the measured h
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult frustumLateralToEnd(Measured r_end, Measured r_other, Measured h) {
        return frustumLateralToEndPropagate(new double[] {r_end.value(), r_other.value(), h.value()}, new double[] {r_end.stdDev(), r_other.stdDev(), h.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult frustumLateralToEndPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_frustum_lateral_to_end_propagate", new String[] {"r_end", "r_other", "h"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param r1 the measured r1
     * @param r2 the measured r2
     * @param h the measured h
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult frustumLateralToLateral(Measured r1, Measured r2, Measured h) {
        return frustumLateralToLateralPropagate(new double[] {r1.value(), r2.value(), h.value()}, new double[] {r1.stdDev(), r2.stdDev(), h.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult frustumLateralToLateralPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_frustum_lateral_to_lateral_propagate", new String[] {"r1", "r2", "h"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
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
    public static MeasuredResult parallelRectanglesOffset(Measured r1_x0, Measured r1_x1, Measured r1_y0, Measured r1_y1, Measured r2_x0, Measured r2_x1, Measured r2_y0, Measured r2_y1, Measured z) {
        return parallelRectanglesOffsetPropagate(new double[] {r1_x0.value(), r1_x1.value(), r1_y0.value(), r1_y1.value(), r2_x0.value(), r2_x1.value(), r2_y0.value(), r2_y1.value(), z.value()}, new double[] {r1_x0.stdDev(), r1_x1.stdDev(), r1_y0.stdDev(), r1_y1.stdDev(), r2_x0.stdDev(), r2_x1.stdDev(), r2_y0.stdDev(), r2_y1.stdDev(), z.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult parallelRectanglesOffsetPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_parallel_rectangles_offset_propagate", new String[] {"r1_x0", "r1_x1", "r1_y0", "r1_y1", "r2_x0", "r2_x1", "r2_y0", "r2_y1", "z"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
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
    public static MeasuredResult perpendicularRectanglesOffset(Measured r1_x0, Measured r1_x1, Measured r1_y0, Measured r1_y1, Measured r2_x0, Measured r2_x1, Measured r2_y0, Measured r2_y1) {
        return perpendicularRectanglesOffsetPropagate(new double[] {r1_x0.value(), r1_x1.value(), r1_y0.value(), r1_y1.value(), r2_x0.value(), r2_x1.value(), r2_y0.value(), r2_y1.value()}, new double[] {r1_x0.stdDev(), r1_x1.stdDev(), r1_y0.stdDev(), r1_y1.stdDev(), r2_x0.stdDev(), r2_x1.stdDev(), r2_y0.stdDev(), r2_y1.stdDev()}, null);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult perpendicularRectanglesOffsetPropagate(double[] value, double[] stdDev, double[] corr) {
        return Native.propagate("rm_viewfactor_perpendicular_rectangles_offset_propagate", new String[] {"r1_x0", "r1_x1", "r1_y0", "r1_y1", "r2_x0", "r2_x1", "r2_y0", "r2_y1"}, value, stdDev, corr);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes measured inputs and gives the value, the standard deviation and the gradient.
     *
     * @param e1 the measured e1
     * @param e2 the measured e2
     * @param e_shield the measured e_shield
     * @param shields the count of shields; it is fixed and has no uncertainty
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult shieldedPlatesExchange(Measured e1, Measured e2, Measured e_shield, int shields) {
        return shieldedPlatesExchangePropagate(new double[] {e1.value(), e2.value(), e_shield.value()}, new double[] {e1.stdDev(), e2.stdDev(), e_shield.stdDev()}, null, shields);
    }

    /**
     * View-factor functions of the C library, called through the Foreign Function and Memory API. Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @param shields the count of shields; it is fixed and has no uncertainty
     * @return the result; its value has the same bits as the plain method
     * @throws ViewFactorException when the library rejects the input or the output is unavailable
     */
    public static MeasuredResult shieldedPlatesExchangePropagate(double[] value, double[] stdDev, double[] corr, int shields) {
        return Native.propagate("rm_viewfactor_shielded_plates_exchange_propagate", new String[] {"e1", "e2", "e_shield"}, value, stdDev, corr, shields);
    }
    /**
     * Integrates two flat polygons, with coordinates packed as x, y, z triples in one unit.
     * Scratch space is private to this call.
     * @param a coordinates of the first polygon
     * @param b coordinates of the second polygon
     * @param flatTol relative planarity tolerance
     * @param relTol relative integration tolerance
     * @param maxDepth maximum integration depth (unsigned C integer)
     * @param maxLeaves maximum accepted intervals per edge (unsigned C integer)
     * @return F_ab, F_ba, area_a, area_b, error estimate
     */
    public static double[] polygonViewFactor(double[] a, double[] b, double flatTol,
            double relTol, int maxDepth, int maxLeaves) {
        if (a.length % 3 != 0 || b.length % 3 != 0) {
            throw new IllegalArgumentException("Polygon coordinates need complete x, y, z triples");
        }
        double[] work = new double[Math.addExact(Math.addExact(a.length, b.length), 6)];
        return (double[]) Native.invoke("rm_viewfactor_polygon_view_factor", new Object[] {
            new Native.Ptr(a), (long) a.length / 3, new Native.Ptr(b), (long) b.length / 3,
            new Native.Ptr(work), (long) work.length / 3, flatTol, relTol, maxDepth, maxLeaves
        }, 3);
    }

    /**
     * Integrates two flat polygons, with coordinates packed as x, y, z triples in one unit.
     * Scratch space is private to this call.
     * @param a coordinates of the first polygon
     * @param b coordinates of the second polygon
     * @param flatTol relative planarity tolerance
     * @param relTol relative integration tolerance
     * @param maxDepth maximum integration depth (unsigned C integer)
     * @param maxLeaves maximum accepted intervals per edge (unsigned C integer)
     * @return F_ab, F_ba, area_a, area_b, error estimate
     */
    public static float[] polygonViewFactor(float[] a, float[] b, float flatTol,
            float relTol, int maxDepth, int maxLeaves) {
        if (a.length % 3 != 0 || b.length % 3 != 0) {
            throw new IllegalArgumentException("Polygon coordinates need complete x, y, z triples");
        }
        float[] work = new float[Math.addExact(Math.addExact(a.length, b.length), 6)];
        return (float[]) Native.invoke("rm_viewfactor_polygon_view_factor_f32", new Object[] {
            new Native.Ptr(a), (long) a.length / 3, new Native.Ptr(b), (long) b.length / 3,
            new Native.Ptr(work), (long) work.length / 3, flatTol, relTol, maxDepth, maxLeaves
        }, 4);
    }

}
