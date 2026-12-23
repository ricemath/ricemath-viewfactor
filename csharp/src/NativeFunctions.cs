using System.Runtime.InteropServices;

namespace RiceMath.Viewfactor;

internal static unsafe partial class Native
{
    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_reciprocity")]
    internal static partial int Reciprocity(double f12, double a1, double a2, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_reciprocity_f32")]
    internal static partial int ReciprocityF32(float f12, float a1, float a2, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_parallel_rectangles")]
    internal static partial int ParallelRectangles(double a, double b, double c, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_parallel_rectangles_f32")]
    internal static partial int ParallelRectanglesF32(float a, float b, float c, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_perpendicular_rectangles")]
    internal static partial int PerpendicularRectangles(double w, double h, double l, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_perpendicular_rectangles_f32")]
    internal static partial int PerpendicularRectanglesF32(float w, float h, float l, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_coaxial_disks")]
    internal static partial int CoaxialDisks(double r1, double r2, double h, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_coaxial_disks_f32")]
    internal static partial int CoaxialDisksF32(float r1, float r2, float h, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_disk_to_coaxial_annulus")]
    internal static partial int DiskToCoaxialAnnulus(double r1, double rInner, double rOuter, double h, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_disk_to_coaxial_annulus_f32")]
    internal static partial int DiskToCoaxialAnnulusF32(float r1, float rInner, float rOuter, float h, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_cylinder_end_to_end")]
    internal static partial int CylinderEndToEnd(double r, double h, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_cylinder_end_to_end_f32")]
    internal static partial int CylinderEndToEndF32(float r, float h, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_cylinder_end_to_side")]
    internal static partial int CylinderEndToSide(double r, double h, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_cylinder_end_to_side_f32")]
    internal static partial int CylinderEndToSideF32(float r, float h, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_cylinder_side_to_end")]
    internal static partial int CylinderSideToEnd(double r, double h, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_cylinder_side_to_end_f32")]
    internal static partial int CylinderSideToEndF32(float r, float h, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_cylinder_side_to_self")]
    internal static partial int CylinderSideToSelf(double r, double h, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_cylinder_side_to_self_f32")]
    internal static partial int CylinderSideToSelfF32(float r, float h, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_sphere_to_coaxial_disk")]
    internal static partial int SphereToCoaxialDisk(double r, double h, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_sphere_to_coaxial_disk_f32")]
    internal static partial int SphereToCoaxialDiskF32(float r, float h, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_sphere_to_rectangle_corner")]
    internal static partial int SphereToRectangleCorner(double a, double b, double h, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_sphere_to_rectangle_corner_f32")]
    internal static partial int SphereToRectangleCornerF32(float a, float b, float h, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_concentric_spheres")]
    internal static partial int ConcentricSpheres(double rInner, double rOuter, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_concentric_spheres_f32")]
    internal static partial int ConcentricSpheresF32(float rInner, float rOuter, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_crossed_strings")]
    internal static partial int CrossedStrings(double crossed, double uncrossed, double w1, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_crossed_strings_f32")]
    internal static partial int CrossedStringsF32(float crossed, float uncrossed, float w1, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_parallel_strips")]
    internal static partial int ParallelStrips(double w, double h, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_parallel_strips_f32")]
    internal static partial int ParallelStripsF32(float w, float h, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_strips_common_edge")]
    internal static partial int StripsCommonEdge(double w1, double w2, double angle, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_strips_common_edge_f32")]
    internal static partial int StripsCommonEdgeF32(float w1, float w2, float angle, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_parallel_strips_offset")]
    internal static partial int ParallelStripsOffset(double w1, double w2, double s, double h, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_parallel_strips_offset_f32")]
    internal static partial int ParallelStripsOffsetF32(float w1, float w2, float s, float h, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_parallel_cylinders")]
    internal static partial int ParallelCylinders(double r, double d, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_parallel_cylinders_f32")]
    internal static partial int ParallelCylindersF32(float r, float d, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_concentric_cylinders")]
    internal static partial int ConcentricCylinders(double rInner, double rOuter, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_concentric_cylinders_f32")]
    internal static partial int ConcentricCylindersF32(float rInner, float rOuter, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_plane_to_tube_row")]
    internal static partial int PlaneToTubeRow(double d, double s, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_plane_to_tube_row_f32")]
    internal static partial int PlaneToTubeRowF32(float d, float s, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_strip_to_cylinder")]
    internal static partial int StripToCylinder(double r, double b1, double b2, double c, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_strip_to_cylinder_f32")]
    internal static partial int StripToCylinderF32(float r, float b1, float b2, float c, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_element_to_parallel_rectangle")]
    internal static partial int ElementToParallelRectangle(double a, double b, double c, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_element_to_parallel_rectangle_f32")]
    internal static partial int ElementToParallelRectangleF32(float a, float b, float c, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_element_to_perpendicular_rectangle")]
    internal static partial int ElementToPerpendicularRectangle(double a, double b, double c, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_element_to_perpendicular_rectangle_f32")]
    internal static partial int ElementToPerpendicularRectangleF32(float a, float b, float c, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_element_to_coaxial_disk")]
    internal static partial int ElementToCoaxialDisk(double r, double h, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_element_to_coaxial_disk_f32")]
    internal static partial int ElementToCoaxialDiskF32(float r, float h, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_element_to_sphere")]
    internal static partial int ElementToSphere(double r, double d, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_element_to_sphere_f32")]
    internal static partial int ElementToSphereF32(float r, float d, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_parallel_rectangles_offset")]
    internal static partial int ParallelRectanglesOffset(in Rect r1, in Rect r2, double z, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_summation_remainder")]
    internal static unsafe partial int SummationRemainder(double* known, nuint knownLen, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_parallel_rectangles_offset_f32")]
    internal static partial int ParallelRectanglesOffsetF32(in RectF32 r1, in RectF32 r2, float z, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_summation_remainder_f32")]
    internal static unsafe partial int SummationRemainderF32(float* known, nuint knownLen, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_coaxial_cylinders_outer_to_inner")]
    internal static partial int CoaxialCylindersOuterToInner(double rInner, double rOuter, double l, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_coaxial_cylinders_outer_to_inner_f32")]
    internal static partial int CoaxialCylindersOuterToInnerF32(float rInner, float rOuter, float l, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_coaxial_cylinders_inner_to_outer")]
    internal static partial int CoaxialCylindersInnerToOuter(double rInner, double rOuter, double l, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_coaxial_cylinders_inner_to_outer_f32")]
    internal static partial int CoaxialCylindersInnerToOuterF32(float rInner, float rOuter, float l, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_coaxial_cylinders_outer_to_self")]
    internal static partial int CoaxialCylindersOuterToSelf(double rInner, double rOuter, double l, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_coaxial_cylinders_outer_to_self_f32")]
    internal static partial int CoaxialCylindersOuterToSelfF32(float rInner, float rOuter, float l, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_coaxial_cylinders_outer_to_end")]
    internal static partial int CoaxialCylindersOuterToEnd(double rInner, double rOuter, double l, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_coaxial_cylinders_outer_to_end_f32")]
    internal static partial int CoaxialCylindersOuterToEndF32(float rInner, float rOuter, float l, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_annulus_to_coaxial_disk")]
    internal static partial int AnnulusToCoaxialDisk(double rInner, double rOuter, double r2, double h, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_annulus_to_coaxial_disk_f32")]
    internal static partial int AnnulusToCoaxialDiskF32(float rInner, float rOuter, float r2, float h, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_annulus_to_coaxial_annulus")]
    internal static partial int AnnulusToCoaxialAnnulus(double r1Inner, double r1Outer, double r2Inner, double r2Outer, double h, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_annulus_to_coaxial_annulus_f32")]
    internal static partial int AnnulusToCoaxialAnnulusF32(float r1Inner, float r1Outer, float r2Inner, float r2Outer, float h, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_element_to_parallel_rectangle_offset")]
    internal static partial int ElementToParallelRectangleOffset(double x0, double x1, double y0, double y1, double c, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_element_to_parallel_rectangle_offset_f32")]
    internal static partial int ElementToParallelRectangleOffsetF32(float x0, float x1, float y0, float y1, float c, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_element_to_perpendicular_rectangle_offset")]
    internal static partial int ElementToPerpendicularRectangleOffset(double d, double y0, double y1, double z0, double z1, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_element_to_perpendicular_rectangle_offset_f32")]
    internal static partial int ElementToPerpendicularRectangleOffsetF32(float d, float y0, float y1, float z0, float z1, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_element_to_parallel_disk_offset")]
    internal static partial int ElementToParallelDiskOffset(double r, double h, double e, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_element_to_parallel_disk_offset_f32")]
    internal static partial int ElementToParallelDiskOffsetF32(float r, float h, float e, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_element_to_parallel_annulus_offset")]
    internal static partial int ElementToParallelAnnulusOffset(double rInner, double rOuter, double h, double e, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_element_to_parallel_annulus_offset_f32")]
    internal static partial int ElementToParallelAnnulusOffsetF32(float rInner, float rOuter, float h, float e, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_perpendicular_rectangles_offset")]
    internal static partial int PerpendicularRectanglesOffset(in Rect r1, in Rect r2, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_perpendicular_rectangles_offset_f32")]
    internal static partial int PerpendicularRectanglesOffsetF32(in RectF32 r1, in RectF32 r2, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_two_surface_exchange")]
    internal static partial int TwoSurfaceExchange(double e1, double e2, double a1, double a2, double f12, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_two_surface_exchange_f32")]
    internal static partial int TwoSurfaceExchangeF32(float e1, float e2, float a1, float a2, float f12, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_reradiating_exchange")]
    internal static partial int ReradiatingExchange(double e1, double e2, double a1, double a2, double f12, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_reradiating_exchange_f32")]
    internal static partial int ReradiatingExchangeF32(float e1, float e2, float a1, float a2, float f12, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_sphere_to_parallel_rectangle_offset")]
    internal static partial int SphereToParallelRectangleOffset(double x0, double x1, double y0, double y1, double h, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_sphere_to_parallel_rectangle_offset_f32")]
    internal static partial int SphereToParallelRectangleOffsetF32(float x0, float x1, float y0, float y1, float h, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_sphere_to_coaxial_annulus")]
    internal static partial int SphereToCoaxialAnnulus(double rInner, double rOuter, double h, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_sphere_to_coaxial_annulus_f32")]
    internal static partial int SphereToCoaxialAnnulusF32(float rInner, float rOuter, float h, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_parallel_cylinders_unequal")]
    internal static partial int ParallelCylindersUnequal(double r1, double r2, double d, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_parallel_cylinders_unequal_f32")]
    internal static partial int ParallelCylindersUnequalF32(float r1, float r2, float d, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_cone_lateral_to_base")]
    internal static partial int ConeLateralToBase(double halfAngle, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_cone_lateral_to_base_f32")]
    internal static partial int ConeLateralToBaseF32(float halfAngle, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_cone_lateral_to_lateral")]
    internal static partial int ConeLateralToLateral(double halfAngle, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_cone_lateral_to_lateral_f32")]
    internal static partial int ConeLateralToLateralF32(float halfAngle, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_frustum_end_to_lateral")]
    internal static partial int FrustumEndToLateral(double rEnd, double rOther, double h, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_frustum_end_to_lateral_f32")]
    internal static partial int FrustumEndToLateralF32(float rEnd, float rOther, float h, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_frustum_lateral_to_end")]
    internal static partial int FrustumLateralToEnd(double rEnd, double rOther, double h, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_frustum_lateral_to_end_f32")]
    internal static partial int FrustumLateralToEndF32(float rEnd, float rOther, float h, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_frustum_lateral_to_lateral")]
    internal static partial int FrustumLateralToLateral(double r1, double r2, double h, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_frustum_lateral_to_lateral_f32")]
    internal static partial int FrustumLateralToLateralF32(float r1, float r2, float h, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_shielded_plates_exchange")]
    internal static partial int ShieldedPlatesExchange(double e1, double e2, double eShield, uint shields, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_sphere_to_triangle")]
    internal static unsafe partial int SphereToTriangle(double* p0, double* p1, double* p2, out double result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_gray_enclosure_heat_flows")]
    internal static unsafe partial int GrayEnclosureHeatFlows(nuint n, double* f, nuint fLen, double* area, nuint areaLen, double* emissivity, nuint emissivityLen, double* eb, nuint ebLen, double* work, nuint workLen, double* q, nuint qLen, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_shielded_plates_exchange_f32")]
    internal static partial int ShieldedPlatesExchangeF32(float e1, float e2, float eShield, uint shields, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_sphere_to_triangle_f32")]
    internal static unsafe partial int SphereToTriangleF32(float* p0, float* p1, float* p2, out float result, out NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_gray_enclosure_heat_flows_f32")]
    internal static unsafe partial int GrayEnclosureHeatFlowsF32(nuint n, float* f, nuint fLen, float* area, nuint areaLen, float* emissivity, nuint emissivityLen, float* eb, nuint ebLen, float* work, nuint workLen, float* q, nuint qLen, out NativeDetail detail);
}
