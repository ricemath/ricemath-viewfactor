using System.Runtime.InteropServices;

namespace RiceMath.Viewfactor;

/// <summary>The view-factor functions of the C library, as static methods.</summary>
public static unsafe partial class ViewFactor
{
    /// <summary>Gives the version text of the C library.</summary>
    public static string Version()
    {
        nint p = Native.Version();
        return Marshal.PtrToStringUTF8(p) ?? string.Empty;
    }

    /// <summary>You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas.</summary>
    public static double Reciprocity(double f12, double a1, double a2)
    {
        int code = Native.Reciprocity(f12, a1, a2, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas. Uses single precision.</summary>
    public static float Reciprocity(float f12, float a1, float a2)
    {
        int code = Native.ReciprocityF32(f12, a1, a2, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other.</summary>
    public static double ParallelRectangles(double a, double b, double c)
    {
        int code = Native.ParallelRectangles(a, b, c, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other. Uses single precision.</summary>
    public static float ParallelRectangles(float a, float b, float c)
    {
        int code = Native.ParallelRectanglesF32(a, b, c, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box.</summary>
    public static double PerpendicularRectangles(double w, double h, double l)
    {
        int code = Native.PerpendicularRectangles(w, h, l, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box. Uses single precision.</summary>
    public static float PerpendicularRectangles(float w, float h, float l)
    {
        int code = Native.PerpendicularRectanglesF32(w, h, l, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target.</summary>
    public static double CoaxialDisks(double r1, double r2, double h)
    {
        int code = Native.CoaxialDisks(r1, r2, h, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target. Uses single precision.</summary>
    public static float CoaxialDisks(float r1, float r2, float h)
    {
        int code = Native.CoaxialDisksF32(r1, r2, h, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle.</summary>
    public static double DiskToCoaxialAnnulus(double r1, double rInner, double rOuter, double h)
    {
        int code = Native.DiskToCoaxialAnnulus(r1, rInner, rOuter, h, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle. Uses single precision.</summary>
    public static float DiskToCoaxialAnnulus(float r1, float rInner, float rOuter, float h)
    {
        int code = Native.DiskToCoaxialAnnulusF32(r1, rInner, rOuter, h, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity.</summary>
    public static double CylinderEndToEnd(double r, double h)
    {
        int code = Native.CylinderEndToEnd(r, h, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity. Uses single precision.</summary>
    public static float CylinderEndToEnd(float r, float h)
    {
        int code = Native.CylinderEndToEndF32(r, h, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall.</summary>
    public static double CylinderEndToSide(double r, double h)
    {
        int code = Native.CylinderEndToSide(r, h, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall. Uses single precision.</summary>
    public static float CylinderEndToSide(float r, float h)
    {
        int code = Native.CylinderEndToSideF32(r, h, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction.</summary>
    public static double CylinderSideToEnd(double r, double h)
    {
        int code = Native.CylinderSideToEnd(r, h, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction. Uses single precision.</summary>
    public static float CylinderSideToEnd(float r, float h)
    {
        int code = Native.CylinderSideToEndF32(r, h, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can.</summary>
    public static double CylinderSideToSelf(double r, double h)
    {
        int code = Native.CylinderSideToSelf(r, h, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can. Uses single precision.</summary>
    public static float CylinderSideToSelf(float r, float h)
    {
        int code = Native.CylinderSideToSelfF32(r, h, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target.</summary>
    public static double SphereToCoaxialDisk(double r, double h)
    {
        int code = Native.SphereToCoaxialDisk(r, h, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target. Uses single precision.</summary>
    public static float SphereToCoaxialDisk(float r, float h)
    {
        int code = Native.SphereToCoaxialDiskF32(r, h, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre.</summary>
    public static double SphereToRectangleCorner(double a, double b, double h)
    {
        int code = Native.SphereToRectangleCorner(a, b, h, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre. Uses single precision.</summary>
    public static float SphereToRectangleCorner(float a, float b, float h)
    {
        int code = Native.SphereToRectangleCornerF32(a, b, h, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell.</summary>
    public static double ConcentricSpheres(double rInner, double rOuter)
    {
        int code = Native.ConcentricSpheres(rInner, rOuter, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell. Uses single precision.</summary>
    public static float ConcentricSpheres(float rInner, float rOuter)
    {
        int code = Native.ConcentricSpheresF32(rInner, rOuter, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides.</summary>
    public static double CrossedStrings(double crossed, double uncrossed, double w1)
    {
        int code = Native.CrossedStrings(crossed, uncrossed, w1, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides. Uses single precision.</summary>
    public static float CrossedStrings(float crossed, float uncrossed, float w1)
    {
        int code = Native.CrossedStringsF32(crossed, uncrossed, w1, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width.</summary>
    public static double ParallelStrips(double w, double h)
    {
        int code = Native.ParallelStrips(w, h, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width. Uses single precision.</summary>
    public static float ParallelStrips(float w, float h)
    {
        int code = Native.ParallelStripsF32(w, h, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof.</summary>
    public static double StripsCommonEdge(double w1, double w2, double angle)
    {
        int code = Native.StripsCommonEdge(w1, w2, angle, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof. Uses single precision.</summary>
    public static float StripsCommonEdge(float w1, float w2, float angle)
    {
        int code = Native.StripsCommonEdgeF32(w1, w2, angle, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips.</summary>
    public static double ParallelStripsOffset(double w1, double w2, double s, double h)
    {
        int code = Native.ParallelStripsOffset(w1, w2, s, h, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips. Uses single precision.</summary>
    public static float ParallelStripsOffset(float w1, float w2, float s, float h)
    {
        int code = Native.ParallelStripsOffsetF32(w1, w2, s, h, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side.</summary>
    public static double ParallelCylinders(double r, double d)
    {
        int code = Native.ParallelCylinders(r, d, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side. Uses single precision.</summary>
    public static float ParallelCylinders(float r, float d)
    {
        int code = Native.ParallelCylindersF32(r, d, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe.</summary>
    public static double ConcentricCylinders(double rInner, double rOuter)
    {
        int code = Native.ConcentricCylinders(rInner, rOuter, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe. Uses single precision.</summary>
    public static float ConcentricCylinders(float rInner, float rOuter)
    {
        int code = Native.ConcentricCylindersF32(rInner, rOuter, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger.</summary>
    public static double PlaneToTubeRow(double d, double s)
    {
        int code = Native.PlaneToTubeRow(d, s, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger. Uses single precision.</summary>
    public static float PlaneToTubeRow(float d, float s)
    {
        int code = Native.PlaneToTubeRowF32(d, s, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees.</summary>
    public static double StripToCylinder(double r, double b1, double b2, double c)
    {
        int code = Native.StripToCylinder(r, b1, b2, c, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees. Uses single precision.</summary>
    public static float StripToCylinder(float r, float b1, float b2, float c)
    {
        int code = Native.StripToCylinderF32(r, b1, b2, c, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall.</summary>
    public static double ElementToParallelRectangle(double a, double b, double c)
    {
        int code = Native.ElementToParallelRectangle(a, b, c, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall. Uses single precision.</summary>
    public static float ElementToParallelRectangle(float a, float b, float c)
    {
        int code = Native.ElementToParallelRectangleF32(a, b, c, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall.</summary>
    public static double ElementToPerpendicularRectangle(double a, double b, double c)
    {
        int code = Native.ElementToPerpendicularRectangle(a, b, c, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall. Uses single precision.</summary>
    public static float ElementToPerpendicularRectangle(float a, float b, float c)
    {
        int code = Native.ElementToPerpendicularRectangleF32(a, b, c, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window.</summary>
    public static double ElementToCoaxialDisk(double r, double h)
    {
        int code = Native.ElementToCoaxialDisk(r, h, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window. Uses single precision.</summary>
    public static float ElementToCoaxialDisk(float r, float h)
    {
        int code = Native.ElementToCoaxialDiskF32(r, h, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank.</summary>
    public static double ElementToSphere(double r, double d)
    {
        int code = Native.ElementToSphere(r, d, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank. Uses single precision.</summary>
    public static float ElementToSphere(float r, float d)
    {
        int code = Native.ElementToSphereF32(r, d, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles.</summary>
    public static double ParallelRectanglesOffset(in Rect r1, in Rect r2, double z)
    {
        int code = Native.ParallelRectanglesOffset(in r1, in r2, z, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left.</summary>
    public static unsafe double SummationRemainder(ReadOnlySpan<double> known)
    {
        double dummy = 0;
        fixed (double* p = known)
        {
            int code = Native.SummationRemainder(Native.Ptr(p, &dummy), (nuint)known.Length, out double result, out NativeDetail detail);
            return Native.Check(code, in detail, result);
        }
    }

    /// <summary>How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles. Uses single precision.</summary>
    public static float ParallelRectanglesOffset(in RectF32 r1, in RectF32 r2, float z)
    {
        int code = Native.ParallelRectanglesOffsetF32(in r1, in r2, z, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left. Uses single precision.</summary>
    public static unsafe float SummationRemainder(ReadOnlySpan<float> known)
    {
        float dummy = 0;
        fixed (float* p = known)
        {
            int code = Native.SummationRemainderF32(Native.Ptr(p, &dummy), (nuint)known.Length, out float result, out NativeDetail detail);
            return Native.Check(code, in detail, result);
        }
    }

    /// <summary>The view factor from the concave outer side to the convex inner side of equal-length coaxial cylinders.</summary>
    public static double CoaxialCylindersOuterToInner(double rInner, double rOuter, double l)
    {
        int code = Native.CoaxialCylindersOuterToInner(rInner, rOuter, l, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>The view factor from the concave outer side to the convex inner side of equal-length coaxial cylinders. Uses single precision.</summary>
    public static float CoaxialCylindersOuterToInner(float rInner, float rOuter, float l)
    {
        int code = Native.CoaxialCylindersOuterToInnerF32(rInner, rOuter, l, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>The view factor from the convex inner side to the concave outer side of equal-length coaxial cylinders.</summary>
    public static double CoaxialCylindersInnerToOuter(double rInner, double rOuter, double l)
    {
        int code = Native.CoaxialCylindersInnerToOuter(rInner, rOuter, l, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>The view factor from the convex inner side to the concave outer side of equal-length coaxial cylinders. Uses single precision.</summary>
    public static float CoaxialCylindersInnerToOuter(float rInner, float rOuter, float l)
    {
        int code = Native.CoaxialCylindersInnerToOuterF32(rInner, rOuter, l, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>The view factor from the concave outer side to itself of equal-length coaxial cylinders.</summary>
    public static double CoaxialCylindersOuterToSelf(double rInner, double rOuter, double l)
    {
        int code = Native.CoaxialCylindersOuterToSelf(rInner, rOuter, l, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>The view factor from the concave outer side to itself of equal-length coaxial cylinders. Uses single precision.</summary>
    public static float CoaxialCylindersOuterToSelf(float rInner, float rOuter, float l)
    {
        int code = Native.CoaxialCylindersOuterToSelfF32(rInner, rOuter, l, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>The view factor from the concave outer side to one end annulus of equal-length coaxial cylinders.</summary>
    public static double CoaxialCylindersOuterToEnd(double rInner, double rOuter, double l)
    {
        int code = Native.CoaxialCylindersOuterToEnd(rInner, rOuter, l, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>The view factor from the concave outer side to one end annulus of equal-length coaxial cylinders. Uses single precision.</summary>
    public static float CoaxialCylindersOuterToEnd(float rInner, float rOuter, float l)
    {
        int code = Native.CoaxialCylindersOuterToEndF32(rInner, rOuter, l, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor from a coaxial parallel annulus to a disk.</summary>
    public static double AnnulusToCoaxialDisk(double rInner, double rOuter, double r2, double h)
    {
        int code = Native.AnnulusToCoaxialDisk(rInner, rOuter, r2, h, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor from a coaxial parallel annulus to a disk. Uses single precision.</summary>
    public static float AnnulusToCoaxialDisk(float rInner, float rOuter, float r2, float h)
    {
        int code = Native.AnnulusToCoaxialDiskF32(rInner, rOuter, r2, h, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor between coaxial parallel annuli, using disk superposition and reciprocity.</summary>
    public static double AnnulusToCoaxialAnnulus(double r1Inner, double r1Outer, double r2Inner, double r2Outer, double h)
    {
        int code = Native.AnnulusToCoaxialAnnulus(r1Inner, r1Outer, r2Inner, r2Outer, h, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor between coaxial parallel annuli, using disk superposition and reciprocity. Uses single precision.</summary>
    public static float AnnulusToCoaxialAnnulus(float r1Inner, float r1Outer, float r2Inner, float r2Outer, float h)
    {
        int code = Native.AnnulusToCoaxialAnnulusF32(r1Inner, r1Outer, r2Inner, r2Outer, h, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor from the origin, normal +z, to a rectangle in the plane &lt;code&gt;z = c&lt;/code&gt;.</summary>
    public static double ElementToParallelRectangleOffset(double x0, double x1, double y0, double y1, double c)
    {
        int code = Native.ElementToParallelRectangleOffset(x0, x1, y0, y1, c, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor from the origin, normal +z, to a rectangle in the plane &lt;code&gt;z = c&lt;/code&gt;. Uses single precision.</summary>
    public static float ElementToParallelRectangleOffset(float x0, float x1, float y0, float y1, float c)
    {
        int code = Native.ElementToParallelRectangleOffsetF32(x0, x1, y0, y1, c, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor from the origin, normal +z, to a rectangle facing it in &lt;code&gt;x = d &amp;gt; 0&lt;/code&gt;.</summary>
    public static double ElementToPerpendicularRectangleOffset(double d, double y0, double y1, double z0, double z1)
    {
        int code = Native.ElementToPerpendicularRectangleOffset(d, y0, y1, z0, z1, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor from the origin, normal +z, to a rectangle facing it in &lt;code&gt;x = d &amp;gt; 0&lt;/code&gt;. Uses single precision.</summary>
    public static float ElementToPerpendicularRectangleOffset(float d, float y0, float y1, float z0, float z1)
    {
        int code = Native.ElementToPerpendicularRectangleOffsetF32(d, y0, y1, z0, z1, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor to a parallel disk of radius &lt;code&gt;r&lt;/code&gt;, height &lt;code&gt;h&lt;/code&gt;, and axis offset &lt;code&gt;e&lt;/code&gt;.</summary>
    public static double ElementToParallelDiskOffset(double r, double h, double e)
    {
        int code = Native.ElementToParallelDiskOffset(r, h, e, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor to a parallel disk of radius &lt;code&gt;r&lt;/code&gt;, height &lt;code&gt;h&lt;/code&gt;, and axis offset &lt;code&gt;e&lt;/code&gt;. Uses single precision.</summary>
    public static float ElementToParallelDiskOffset(float r, float h, float e)
    {
        int code = Native.ElementToParallelDiskOffsetF32(r, h, e, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor to a parallel annulus with radii &lt;code&gt;r_inner &amp;lt; r_outer&lt;/code&gt; and offset &lt;code&gt;e&lt;/code&gt;.</summary>
    public static double ElementToParallelAnnulusOffset(double rInner, double rOuter, double h, double e)
    {
        int code = Native.ElementToParallelAnnulusOffset(rInner, rOuter, h, e, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor to a parallel annulus with radii &lt;code&gt;r_inner &amp;lt; r_outer&lt;/code&gt; and offset &lt;code&gt;e&lt;/code&gt;. Uses single precision.</summary>
    public static float ElementToParallelAnnulusOffset(float rInner, float rOuter, float h, float e)
    {
        int code = Native.ElementToParallelAnnulusOffsetF32(rInner, rOuter, h, e, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor between perpendicular rectangles with parallel edges.</summary>
    public static double PerpendicularRectanglesOffset(in Rect r1, in Rect r2)
    {
        int code = Native.PerpendicularRectanglesOffset(in r1, in r2, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor between perpendicular rectangles with parallel edges. Uses single precision.</summary>
    public static float PerpendicularRectanglesOffset(in RectF32 r1, in RectF32 r2)
    {
        int code = Native.PerpendicularRectanglesOffsetF32(in r1, in r2, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>Gray diffuse two-surface enclosure exchange factor, normalized to area &lt;code&gt;a1&lt;/code&gt;.</summary>
    public static double TwoSurfaceExchange(double e1, double e2, double a1, double a2, double f12)
    {
        int code = Native.TwoSurfaceExchange(e1, e2, a1, a2, f12, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>Gray diffuse two-surface enclosure exchange factor, normalized to area &lt;code&gt;a1&lt;/code&gt;. Uses single precision.</summary>
    public static float TwoSurfaceExchange(float e1, float e2, float a1, float a2, float f12)
    {
        int code = Native.TwoSurfaceExchangeF32(e1, e2, a1, a2, f12, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>Exchange between two gray diffuse surfaces with a third, adiabatic surface.</summary>
    public static double ReradiatingExchange(double e1, double e2, double a1, double a2, double f12)
    {
        int code = Native.ReradiatingExchange(e1, e2, a1, a2, f12, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>Exchange between two gray diffuse surfaces with a third, adiabatic surface. Uses single precision.</summary>
    public static float ReradiatingExchange(float e1, float e2, float a1, float a2, float f12)
    {
        int code = Native.ReradiatingExchangeF32(e1, e2, a1, a2, f12, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>Sphere at the origin to a rectangle in the plane &lt;code&gt;z = h&lt;/code&gt;.</summary>
    public static double SphereToParallelRectangleOffset(double x0, double x1, double y0, double y1, double h)
    {
        int code = Native.SphereToParallelRectangleOffset(x0, x1, y0, y1, h, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>Sphere at the origin to a rectangle in the plane &lt;code&gt;z = h&lt;/code&gt;. Uses single precision.</summary>
    public static float SphereToParallelRectangleOffset(float x0, float x1, float y0, float y1, float h)
    {
        int code = Native.SphereToParallelRectangleOffsetF32(x0, x1, y0, y1, h, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>Sphere to a coaxial annulus, without subtracting nearly equal disk factors.</summary>
    public static double SphereToCoaxialAnnulus(double rInner, double rOuter, double h)
    {
        int code = Native.SphereToCoaxialAnnulus(rInner, rOuter, h, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>Sphere to a coaxial annulus, without subtracting nearly equal disk factors. Uses single precision.</summary>
    public static float SphereToCoaxialAnnulus(float rInner, float rOuter, float h)
    {
        int code = Native.SphereToCoaxialAnnulusF32(rInner, rOuter, h, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>The view factor from cylinder 1 (radius &lt;code&gt;r1&lt;/code&gt;) to cylinder 2 (radius &lt;code&gt;r2&lt;/code&gt;), two</summary>
    public static double ParallelCylindersUnequal(double r1, double r2, double d)
    {
        int code = Native.ParallelCylindersUnequal(r1, r2, d, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>The view factor from cylinder 1 (radius &lt;code&gt;r1&lt;/code&gt;) to cylinder 2 (radius &lt;code&gt;r2&lt;/code&gt;), two Uses single precision.</summary>
    public static float ParallelCylindersUnequal(float r1, float r2, float d)
    {
        int code = Native.ParallelCylindersUnequalF32(r1, r2, d, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor from the lateral surface of a closed right circular cone to its base disk.</summary>
    public static double ConeLateralToBase(double halfAngle)
    {
        int code = Native.ConeLateralToBase(halfAngle, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor from the lateral surface of a closed right circular cone to its base disk. Uses single precision.</summary>
    public static float ConeLateralToBase(float halfAngle)
    {
        int code = Native.ConeLateralToBaseF32(halfAngle, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor from the lateral surface of a closed right circular cone to itself.</summary>
    public static double ConeLateralToLateral(double halfAngle)
    {
        int code = Native.ConeLateralToLateral(halfAngle, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor from the lateral surface of a closed right circular cone to itself. Uses single precision.</summary>
    public static float ConeLateralToLateral(float halfAngle)
    {
        int code = Native.ConeLateralToLateralF32(halfAngle, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor from an end disk of a conical frustum to its lateral surface.</summary>
    public static double FrustumEndToLateral(double rEnd, double rOther, double h)
    {
        int code = Native.FrustumEndToLateral(rEnd, rOther, h, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor from an end disk of a conical frustum to its lateral surface. Uses single precision.</summary>
    public static float FrustumEndToLateral(float rEnd, float rOther, float h)
    {
        int code = Native.FrustumEndToLateralF32(rEnd, rOther, h, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor from the lateral surface of a conical frustum to one of its end disks.</summary>
    public static double FrustumLateralToEnd(double rEnd, double rOther, double h)
    {
        int code = Native.FrustumLateralToEnd(rEnd, rOther, h, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor from the lateral surface of a conical frustum to one of its end disks. Uses single precision.</summary>
    public static float FrustumLateralToEnd(float rEnd, float rOther, float h)
    {
        int code = Native.FrustumLateralToEndF32(rEnd, rOther, h, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor from the lateral surface of a conical frustum to itself.</summary>
    public static double FrustumLateralToLateral(double r1, double r2, double h)
    {
        int code = Native.FrustumLateralToLateral(r1, r2, h, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>View factor from the lateral surface of a conical frustum to itself. Uses single precision.</summary>
    public static float FrustumLateralToLateral(float r1, float r2, float h)
    {
        int code = Native.FrustumLateralToLateralF32(r1, r2, h, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>Exchange factor for infinite parallel gray plates with &lt;code&gt;shields&lt;/code&gt; identical shields.</summary>
    public static double ShieldedPlatesExchange(double e1, double e2, double eShield, uint shields)
    {
        int code = Native.ShieldedPlatesExchange(e1, e2, eShield, shields, out double result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>Sphere at the origin to a triangle, using its unsigned solid angle and nested hypot norms.</summary>
    public static unsafe double SphereToTriangle(ReadOnlySpan<double> p0, ReadOnlySpan<double> p1, ReadOnlySpan<double> p2)
    {
        Native.Need3(p0, "p0");
        Native.Need3(p1, "p1");
        Native.Need3(p2, "p2");
        fixed (double* a = p0, b = p1, c = p2)
        {
            int code = Native.SphereToTriangle(a, b, c, out double result, out NativeDetail detail);
            return Native.Check(code, in detail, result);
        }
    }

    /// <summary>Net outward heat flows of an n-surface gray diffuse enclosure.</summary>
    public static unsafe double[] GrayEnclosureHeatFlows(int n, ReadOnlySpan<double> f, ReadOnlySpan<double> area, ReadOnlySpan<double> emissivity, ReadOnlySpan<double> eb)
    {
        int count = Math.Max(n, 0);
        long workLength = (long)count * (count + 1L);
        if (workLength > int.MaxValue - 8)
        {
            throw new ArgumentOutOfRangeException(nameof(n), "n is too large");
        }
        double[] work = new double[workLength];
        double[] q = new double[count];
        double dummy = 0;
        fixed (double* pf = f, pa = area, pe = emissivity, pb = eb, pw = work, pq = q)
        {
            int code = Native.GrayEnclosureHeatFlows(
                (nuint)count,
                Native.Ptr(pf, &dummy), (nuint)f.Length,
                Native.Ptr(pa, &dummy), (nuint)area.Length,
                Native.Ptr(pe, &dummy), (nuint)emissivity.Length,
                Native.Ptr(pb, &dummy), (nuint)eb.Length,
                Native.Ptr(pw, &dummy), (nuint)work.Length,
                Native.Ptr(pq, &dummy), (nuint)q.Length,
                out NativeDetail detail);
            Native.Check(code, in detail, 0);
        }
        return q;
    }

    /// <summary>Exchange factor for infinite parallel gray plates with &lt;code&gt;shields&lt;/code&gt; identical shields. Uses single precision.</summary>
    public static float ShieldedPlatesExchange(float e1, float e2, float eShield, uint shields)
    {
        int code = Native.ShieldedPlatesExchangeF32(e1, e2, eShield, shields, out float result, out NativeDetail detail);
        return Native.Check(code, in detail, result);
    }

    /// <summary>Sphere at the origin to a triangle, using its unsigned solid angle and nested hypot norms. Uses single precision.</summary>
    public static unsafe float SphereToTriangle(ReadOnlySpan<float> p0, ReadOnlySpan<float> p1, ReadOnlySpan<float> p2)
    {
        Native.Need3(p0, "p0");
        Native.Need3(p1, "p1");
        Native.Need3(p2, "p2");
        fixed (float* a = p0, b = p1, c = p2)
        {
            int code = Native.SphereToTriangleF32(a, b, c, out float result, out NativeDetail detail);
            return Native.Check(code, in detail, result);
        }
    }

    /// <summary>Net outward heat flows of an n-surface gray diffuse enclosure. Uses single precision.</summary>
    public static unsafe float[] GrayEnclosureHeatFlows(int n, ReadOnlySpan<float> f, ReadOnlySpan<float> area, ReadOnlySpan<float> emissivity, ReadOnlySpan<float> eb)
    {
        int count = Math.Max(n, 0);
        long workLength = (long)count * (count + 1L);
        if (workLength > int.MaxValue - 8)
        {
            throw new ArgumentOutOfRangeException(nameof(n), "n is too large");
        }
        float[] work = new float[workLength];
        float[] q = new float[count];
        float dummy = 0;
        fixed (float* pf = f, pa = area, pe = emissivity, pb = eb, pw = work, pq = q)
        {
            int code = Native.GrayEnclosureHeatFlowsF32(
                (nuint)count,
                Native.Ptr(pf, &dummy), (nuint)f.Length,
                Native.Ptr(pa, &dummy), (nuint)area.Length,
                Native.Ptr(pe, &dummy), (nuint)emissivity.Length,
                Native.Ptr(pb, &dummy), (nuint)eb.Length,
                Native.Ptr(pw, &dummy), (nuint)work.Length,
                Native.Ptr(pq, &dummy), (nuint)q.Length,
                out NativeDetail detail);
            Native.Check(code, in detail, 0);
        }
        return q;
    }
}
