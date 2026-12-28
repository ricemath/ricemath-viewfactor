<?php
// DO NOT EDIT: made by tools/gen_php.py from the C headers.

declare(strict_types=1);

namespace RiceMath\Viewfactor;

use FFI;

/** The view factor functions: double, and float with the suffix F32. */
final class ViewFactor
{
    /** Call rm_viewfactor_version. */
    public static function version(): string
    {
        return FFI::string(Library::ffi()->rm_viewfactor_version());
    }

    /** Call rm_viewfactor_reciprocity. */
    public static function reciprocity(float $f12, float $a1, float $a2): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_reciprocity($f12, $a1, $a2, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_reciprocity_f32. */
    public static function reciprocityF32(float $f12, float $a1, float $a2): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_reciprocity_f32($f12, $a1, $a2, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_parallel_rectangles. */
    public static function parallelRectangles(float $a, float $b, float $c): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_parallel_rectangles($a, $b, $c, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_parallel_rectangles_f32. */
    public static function parallelRectanglesF32(float $a, float $b, float $c): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_parallel_rectangles_f32($a, $b, $c, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_perpendicular_rectangles. */
    public static function perpendicularRectangles(float $w, float $h, float $l): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_perpendicular_rectangles($w, $h, $l, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_perpendicular_rectangles_f32. */
    public static function perpendicularRectanglesF32(float $w, float $h, float $l): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_perpendicular_rectangles_f32($w, $h, $l, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_coaxial_disks. */
    public static function coaxialDisks(float $r1, float $r2, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_coaxial_disks($r1, $r2, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_coaxial_disks_f32. */
    public static function coaxialDisksF32(float $r1, float $r2, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_coaxial_disks_f32($r1, $r2, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_disk_to_coaxial_annulus. */
    public static function diskToCoaxialAnnulus(float $r1, float $rInner, float $rOuter, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_disk_to_coaxial_annulus($r1, $rInner, $rOuter, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_disk_to_coaxial_annulus_f32. */
    public static function diskToCoaxialAnnulusF32(float $r1, float $rInner, float $rOuter, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_disk_to_coaxial_annulus_f32($r1, $rInner, $rOuter, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_cylinder_end_to_end. */
    public static function cylinderEndToEnd(float $r, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_cylinder_end_to_end($r, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_cylinder_end_to_end_f32. */
    public static function cylinderEndToEndF32(float $r, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_cylinder_end_to_end_f32($r, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_cylinder_end_to_side. */
    public static function cylinderEndToSide(float $r, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_cylinder_end_to_side($r, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_cylinder_end_to_side_f32. */
    public static function cylinderEndToSideF32(float $r, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_cylinder_end_to_side_f32($r, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_cylinder_side_to_end. */
    public static function cylinderSideToEnd(float $r, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_cylinder_side_to_end($r, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_cylinder_side_to_end_f32. */
    public static function cylinderSideToEndF32(float $r, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_cylinder_side_to_end_f32($r, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_cylinder_side_to_self. */
    public static function cylinderSideToSelf(float $r, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_cylinder_side_to_self($r, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_cylinder_side_to_self_f32. */
    public static function cylinderSideToSelfF32(float $r, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_cylinder_side_to_self_f32($r, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_sphere_to_coaxial_disk. */
    public static function sphereToCoaxialDisk(float $r, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_sphere_to_coaxial_disk($r, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_sphere_to_coaxial_disk_f32. */
    public static function sphereToCoaxialDiskF32(float $r, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_sphere_to_coaxial_disk_f32($r, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_sphere_to_rectangle_corner. */
    public static function sphereToRectangleCorner(float $a, float $b, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_sphere_to_rectangle_corner($a, $b, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_sphere_to_rectangle_corner_f32. */
    public static function sphereToRectangleCornerF32(float $a, float $b, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_sphere_to_rectangle_corner_f32($a, $b, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_concentric_spheres. */
    public static function concentricSpheres(float $rInner, float $rOuter): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_concentric_spheres($rInner, $rOuter, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_concentric_spheres_f32. */
    public static function concentricSpheresF32(float $rInner, float $rOuter): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_concentric_spheres_f32($rInner, $rOuter, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_crossed_strings. */
    public static function crossedStrings(float $crossed, float $uncrossed, float $w1): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_crossed_strings($crossed, $uncrossed, $w1, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_crossed_strings_f32. */
    public static function crossedStringsF32(float $crossed, float $uncrossed, float $w1): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_crossed_strings_f32($crossed, $uncrossed, $w1, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_parallel_strips. */
    public static function parallelStrips(float $w, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_parallel_strips($w, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_parallel_strips_f32. */
    public static function parallelStripsF32(float $w, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_parallel_strips_f32($w, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_strips_common_edge. */
    public static function stripsCommonEdge(float $w1, float $w2, float $angle): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_strips_common_edge($w1, $w2, $angle, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_strips_common_edge_f32. */
    public static function stripsCommonEdgeF32(float $w1, float $w2, float $angle): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_strips_common_edge_f32($w1, $w2, $angle, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_parallel_strips_offset. */
    public static function parallelStripsOffset(float $w1, float $w2, float $s, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_parallel_strips_offset($w1, $w2, $s, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_parallel_strips_offset_f32. */
    public static function parallelStripsOffsetF32(float $w1, float $w2, float $s, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_parallel_strips_offset_f32($w1, $w2, $s, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_parallel_cylinders. */
    public static function parallelCylinders(float $r, float $d): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_parallel_cylinders($r, $d, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_parallel_cylinders_f32. */
    public static function parallelCylindersF32(float $r, float $d): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_parallel_cylinders_f32($r, $d, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_concentric_cylinders. */
    public static function concentricCylinders(float $rInner, float $rOuter): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_concentric_cylinders($rInner, $rOuter, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_concentric_cylinders_f32. */
    public static function concentricCylindersF32(float $rInner, float $rOuter): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_concentric_cylinders_f32($rInner, $rOuter, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_plane_to_tube_row. */
    public static function planeToTubeRow(float $d, float $s): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_plane_to_tube_row($d, $s, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_plane_to_tube_row_f32. */
    public static function planeToTubeRowF32(float $d, float $s): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_plane_to_tube_row_f32($d, $s, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_strip_to_cylinder. */
    public static function stripToCylinder(float $r, float $b1, float $b2, float $c): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_strip_to_cylinder($r, $b1, $b2, $c, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_strip_to_cylinder_f32. */
    public static function stripToCylinderF32(float $r, float $b1, float $b2, float $c): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_strip_to_cylinder_f32($r, $b1, $b2, $c, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_element_to_parallel_rectangle. */
    public static function elementToParallelRectangle(float $a, float $b, float $c): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_element_to_parallel_rectangle($a, $b, $c, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_element_to_parallel_rectangle_f32. */
    public static function elementToParallelRectangleF32(float $a, float $b, float $c): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_element_to_parallel_rectangle_f32($a, $b, $c, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_element_to_perpendicular_rectangle. */
    public static function elementToPerpendicularRectangle(float $a, float $b, float $c): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_element_to_perpendicular_rectangle($a, $b, $c, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_element_to_perpendicular_rectangle_f32. */
    public static function elementToPerpendicularRectangleF32(float $a, float $b, float $c): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_element_to_perpendicular_rectangle_f32($a, $b, $c, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_element_to_coaxial_disk. */
    public static function elementToCoaxialDisk(float $r, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_element_to_coaxial_disk($r, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_element_to_coaxial_disk_f32. */
    public static function elementToCoaxialDiskF32(float $r, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_element_to_coaxial_disk_f32($r, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_element_to_sphere. */
    public static function elementToSphere(float $r, float $d): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_element_to_sphere($r, $d, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_element_to_sphere_f32. */
    public static function elementToSphereF32(float $r, float $d): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_element_to_sphere_f32($r, $d, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_parallel_rectangles_offset. */
    public static function parallelRectanglesOffset(array $r1, array $r2, float $z): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $r1C = Support::rect('rm_viewfactor_rect', $r1);
        $r2C = Support::rect('rm_viewfactor_rect', $r2);
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_parallel_rectangles_offset(FFI::addr($r1C), FFI::addr($r2C), $z, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_summation_remainder. */
    public static function summationRemainder(array $known): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_summation_remainder(Support::array('double', $known), count($known), FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_parallel_rectangles_offset_f32. */
    public static function parallelRectanglesOffsetF32(array $r1, array $r2, float $z): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $r1C = Support::rect('rm_viewfactor_rect_f32', $r1);
        $r2C = Support::rect('rm_viewfactor_rect_f32', $r2);
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_parallel_rectangles_offset_f32(FFI::addr($r1C), FFI::addr($r2C), $z, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_summation_remainder_f32. */
    public static function summationRemainderF32(array $known): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_summation_remainder_f32(Support::array('float', $known), count($known), FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_coaxial_cylinders_outer_to_inner. */
    public static function coaxialCylindersOuterToInner(float $rInner, float $rOuter, float $l): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_outer_to_inner($rInner, $rOuter, $l, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_coaxial_cylinders_outer_to_inner_f32. */
    public static function coaxialCylindersOuterToInnerF32(float $rInner, float $rOuter, float $l): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_outer_to_inner_f32($rInner, $rOuter, $l, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_coaxial_cylinders_inner_to_outer. */
    public static function coaxialCylindersInnerToOuter(float $rInner, float $rOuter, float $l): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_inner_to_outer($rInner, $rOuter, $l, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_coaxial_cylinders_inner_to_outer_f32. */
    public static function coaxialCylindersInnerToOuterF32(float $rInner, float $rOuter, float $l): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_inner_to_outer_f32($rInner, $rOuter, $l, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_coaxial_cylinders_outer_to_self. */
    public static function coaxialCylindersOuterToSelf(float $rInner, float $rOuter, float $l): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_outer_to_self($rInner, $rOuter, $l, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_coaxial_cylinders_outer_to_self_f32. */
    public static function coaxialCylindersOuterToSelfF32(float $rInner, float $rOuter, float $l): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_outer_to_self_f32($rInner, $rOuter, $l, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_coaxial_cylinders_outer_to_end. */
    public static function coaxialCylindersOuterToEnd(float $rInner, float $rOuter, float $l): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_outer_to_end($rInner, $rOuter, $l, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_coaxial_cylinders_outer_to_end_f32. */
    public static function coaxialCylindersOuterToEndF32(float $rInner, float $rOuter, float $l): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_outer_to_end_f32($rInner, $rOuter, $l, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_annulus_to_coaxial_disk. */
    public static function annulusToCoaxialDisk(float $rInner, float $rOuter, float $r2, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_annulus_to_coaxial_disk($rInner, $rOuter, $r2, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_annulus_to_coaxial_disk_f32. */
    public static function annulusToCoaxialDiskF32(float $rInner, float $rOuter, float $r2, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_annulus_to_coaxial_disk_f32($rInner, $rOuter, $r2, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_annulus_to_coaxial_annulus. */
    public static function annulusToCoaxialAnnulus(float $r1Inner, float $r1Outer, float $r2Inner, float $r2Outer, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_annulus_to_coaxial_annulus($r1Inner, $r1Outer, $r2Inner, $r2Outer, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_annulus_to_coaxial_annulus_f32. */
    public static function annulusToCoaxialAnnulusF32(float $r1Inner, float $r1Outer, float $r2Inner, float $r2Outer, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_annulus_to_coaxial_annulus_f32($r1Inner, $r1Outer, $r2Inner, $r2Outer, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_element_to_parallel_rectangle_offset. */
    public static function elementToParallelRectangleOffset(float $x0, float $x1, float $y0, float $y1, float $c): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_element_to_parallel_rectangle_offset($x0, $x1, $y0, $y1, $c, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_element_to_parallel_rectangle_offset_f32. */
    public static function elementToParallelRectangleOffsetF32(float $x0, float $x1, float $y0, float $y1, float $c): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_element_to_parallel_rectangle_offset_f32($x0, $x1, $y0, $y1, $c, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_element_to_perpendicular_rectangle_offset. */
    public static function elementToPerpendicularRectangleOffset(float $d, float $y0, float $y1, float $z0, float $z1): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_element_to_perpendicular_rectangle_offset($d, $y0, $y1, $z0, $z1, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_element_to_perpendicular_rectangle_offset_f32. */
    public static function elementToPerpendicularRectangleOffsetF32(float $d, float $y0, float $y1, float $z0, float $z1): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_element_to_perpendicular_rectangle_offset_f32($d, $y0, $y1, $z0, $z1, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_element_to_parallel_disk_offset. */
    public static function elementToParallelDiskOffset(float $r, float $h, float $e): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_element_to_parallel_disk_offset($r, $h, $e, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_element_to_parallel_disk_offset_f32. */
    public static function elementToParallelDiskOffsetF32(float $r, float $h, float $e): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_element_to_parallel_disk_offset_f32($r, $h, $e, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_element_to_parallel_annulus_offset. */
    public static function elementToParallelAnnulusOffset(float $rInner, float $rOuter, float $h, float $e): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_element_to_parallel_annulus_offset($rInner, $rOuter, $h, $e, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_element_to_parallel_annulus_offset_f32. */
    public static function elementToParallelAnnulusOffsetF32(float $rInner, float $rOuter, float $h, float $e): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_element_to_parallel_annulus_offset_f32($rInner, $rOuter, $h, $e, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_perpendicular_rectangles_offset. */
    public static function perpendicularRectanglesOffset(array $r1, array $r2): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $r1C = Support::rect('rm_viewfactor_rect', $r1);
        $r2C = Support::rect('rm_viewfactor_rect', $r2);
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_perpendicular_rectangles_offset(FFI::addr($r1C), FFI::addr($r2C), FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_perpendicular_rectangles_offset_f32. */
    public static function perpendicularRectanglesOffsetF32(array $r1, array $r2): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $r1C = Support::rect('rm_viewfactor_rect_f32', $r1);
        $r2C = Support::rect('rm_viewfactor_rect_f32', $r2);
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_perpendicular_rectangles_offset_f32(FFI::addr($r1C), FFI::addr($r2C), FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_two_surface_exchange. */
    public static function twoSurfaceExchange(float $e1, float $e2, float $a1, float $a2, float $f12): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_two_surface_exchange($e1, $e2, $a1, $a2, $f12, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_two_surface_exchange_f32. */
    public static function twoSurfaceExchangeF32(float $e1, float $e2, float $a1, float $a2, float $f12): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_two_surface_exchange_f32($e1, $e2, $a1, $a2, $f12, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_reradiating_exchange. */
    public static function reradiatingExchange(float $e1, float $e2, float $a1, float $a2, float $f12): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_reradiating_exchange($e1, $e2, $a1, $a2, $f12, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_reradiating_exchange_f32. */
    public static function reradiatingExchangeF32(float $e1, float $e2, float $a1, float $a2, float $f12): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_reradiating_exchange_f32($e1, $e2, $a1, $a2, $f12, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_sphere_to_parallel_rectangle_offset. */
    public static function sphereToParallelRectangleOffset(float $x0, float $x1, float $y0, float $y1, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_sphere_to_parallel_rectangle_offset($x0, $x1, $y0, $y1, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_sphere_to_parallel_rectangle_offset_f32. */
    public static function sphereToParallelRectangleOffsetF32(float $x0, float $x1, float $y0, float $y1, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_sphere_to_parallel_rectangle_offset_f32($x0, $x1, $y0, $y1, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_sphere_to_coaxial_annulus. */
    public static function sphereToCoaxialAnnulus(float $rInner, float $rOuter, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_sphere_to_coaxial_annulus($rInner, $rOuter, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_sphere_to_coaxial_annulus_f32. */
    public static function sphereToCoaxialAnnulusF32(float $rInner, float $rOuter, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_sphere_to_coaxial_annulus_f32($rInner, $rOuter, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_parallel_cylinders_unequal. */
    public static function parallelCylindersUnequal(float $r1, float $r2, float $d): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_parallel_cylinders_unequal($r1, $r2, $d, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_parallel_cylinders_unequal_f32. */
    public static function parallelCylindersUnequalF32(float $r1, float $r2, float $d): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_parallel_cylinders_unequal_f32($r1, $r2, $d, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_cone_lateral_to_base. */
    public static function coneLateralToBase(float $halfAngle): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_cone_lateral_to_base($halfAngle, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_cone_lateral_to_base_f32. */
    public static function coneLateralToBaseF32(float $halfAngle): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_cone_lateral_to_base_f32($halfAngle, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_cone_lateral_to_lateral. */
    public static function coneLateralToLateral(float $halfAngle): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_cone_lateral_to_lateral($halfAngle, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_cone_lateral_to_lateral_f32. */
    public static function coneLateralToLateralF32(float $halfAngle): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_cone_lateral_to_lateral_f32($halfAngle, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_frustum_end_to_lateral. */
    public static function frustumEndToLateral(float $rEnd, float $rOther, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_frustum_end_to_lateral($rEnd, $rOther, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_frustum_end_to_lateral_f32. */
    public static function frustumEndToLateralF32(float $rEnd, float $rOther, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_frustum_end_to_lateral_f32($rEnd, $rOther, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_frustum_lateral_to_end. */
    public static function frustumLateralToEnd(float $rEnd, float $rOther, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_frustum_lateral_to_end($rEnd, $rOther, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_frustum_lateral_to_end_f32. */
    public static function frustumLateralToEndF32(float $rEnd, float $rOther, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_frustum_lateral_to_end_f32($rEnd, $rOther, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_frustum_lateral_to_lateral. */
    public static function frustumLateralToLateral(float $r1, float $r2, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_frustum_lateral_to_lateral($r1, $r2, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_frustum_lateral_to_lateral_f32. */
    public static function frustumLateralToLateralF32(float $r1, float $r2, float $h): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_frustum_lateral_to_lateral_f32($r1, $r2, $h, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_shielded_plates_exchange. */
    public static function shieldedPlatesExchange(float $e1, float $e2, float $eShield, int $shields): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_shielded_plates_exchange($e1, $e2, $eShield, $shields, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_sphere_to_triangle. */
    public static function sphereToTriangle(array $p0, array $p1, array $p2): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_viewfactor_sphere_to_triangle(Support::array('double', $p0), Support::array('double', $p1), Support::array('double', $p2), FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_gray_enclosure_heat_flows. */
    public static function grayEnclosureHeatFlows(int $n, array $f, array $area, array $emissivity, array $eb): array
    {
        $count = max($n, 0);
        $ffi = Library::ffi();
        $out = Support::zeros('double', $count);
        $work = Support::zeros('double', $count * ($count + 1));
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_gray_enclosure_heat_flows($n, Support::array('double', $f), count($f), Support::array('double', $area),
            count($area), Support::array('double', $emissivity), count($emissivity),
            Support::array('double', $eb), count($eb), $work, $count * ($count + 1), $out, $count,
            FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::list($out, $count);
    }

    /** Call rm_viewfactor_shielded_plates_exchange_f32. */
    public static function shieldedPlatesExchangeF32(float $e1, float $e2, float $eShield, int $shields): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_shielded_plates_exchange_f32($e1, $e2, $eShield, $shields, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_sphere_to_triangle_f32. */
    public static function sphereToTriangleF32(array $p0, array $p1, array $p2): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $out = $ffi->new('float');
        $code = $ffi->rm_viewfactor_sphere_to_triangle_f32(Support::array('float', $p0), Support::array('float', $p1), Support::array('float', $p2), FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_viewfactor_gray_enclosure_heat_flows_f32. */
    public static function grayEnclosureHeatFlowsF32(int $n, array $f, array $area, array $emissivity, array $eb): array
    {
        $count = max($n, 0);
        $ffi = Library::ffi();
        $out = Support::zeros('float', $count);
        $work = Support::zeros('float', $count * ($count + 1));
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_gray_enclosure_heat_flows_f32($n, Support::array('float', $f), count($f), Support::array('float', $area),
            count($area), Support::array('float', $emissivity), count($emissivity),
            Support::array('float', $eb), count($eb), $work, $count * ($count + 1), $out, $count,
            FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::list($out, $count);
    }

    /** Call rm_viewfactor_polygon_view_factor. */
    public static function polygonViewFactor(array $a, array $b, float $flatTol, float $relTol, int $maxDepth, int $maxLeaves): array
    {
        $ffi = Library::ffi();
        $workLength = 3 * (intdiv(count($a), 3) + intdiv(count($b), 3)) + 8;
        $work = Support::zeros('double', $workLength);
        $out = Support::zeros('double', 5);
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_polygon_view_factor(Support::array('double', $a), intdiv(count($a), 3),
            Support::array('double', $b), intdiv(count($b), 3), $work, $workLength, $flatTol, $relTol,
            $maxDepth, $maxLeaves, $out, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::list($out, 5);
    }

    /** Call rm_viewfactor_polygon_view_factor_f32. */
    public static function polygonViewFactorF32(array $a, array $b, float $flatTol, float $relTol, int $maxDepth, int $maxLeaves): array
    {
        $ffi = Library::ffi();
        $workLength = 3 * (intdiv(count($a), 3) + intdiv(count($b), 3)) + 8;
        $work = Support::zeros('float', $workLength);
        $out = Support::zeros('float', 5);
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_polygon_view_factor_f32(Support::array('float', $a), intdiv(count($a), 3),
            Support::array('float', $b), intdiv(count($b), 3), $work, $workLength, $flatTol, $relTol,
            $maxDepth, $maxLeaves, $out, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::list($out, 5);
    }
}
