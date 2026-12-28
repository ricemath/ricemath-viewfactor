<?php
// DO NOT EDIT: made by tools/gen_php.py from the C headers.

declare(strict_types=1);

namespace RiceMath\Viewfactor;

use FFI;

/** The functions that take inputs with a standard deviation. */
final class ViewFactorUncertain
{
    /** Call rm_viewfactor_reciprocity_u. */
    public static function reciprocity(Measured $f12, Measured $a1, Measured $a2): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $f12C = Support::measured('rm_measured', $f12);
        $a1C = Support::measured('rm_measured', $a1);
        $a2C = Support::measured('rm_measured', $a2);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_reciprocity_u($f12C, $a1C, $a2C, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_reciprocity_f32_u. */
    public static function reciprocityF32(Measured $f12, Measured $a1, Measured $a2): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $f12C = Support::measured('rm_measured_f32', $f12);
        $a1C = Support::measured('rm_measured_f32', $a1);
        $a2C = Support::measured('rm_measured_f32', $a2);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_reciprocity_f32_u($f12C, $a1C, $a2C, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_parallel_rectangles_u. */
    public static function parallelRectangles(Measured $a, Measured $b, Measured $c): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $aC = Support::measured('rm_measured', $a);
        $bC = Support::measured('rm_measured', $b);
        $cC = Support::measured('rm_measured', $c);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_parallel_rectangles_u($aC, $bC, $cC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_parallel_rectangles_f32_u. */
    public static function parallelRectanglesF32(Measured $a, Measured $b, Measured $c): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $aC = Support::measured('rm_measured_f32', $a);
        $bC = Support::measured('rm_measured_f32', $b);
        $cC = Support::measured('rm_measured_f32', $c);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_parallel_rectangles_f32_u($aC, $bC, $cC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_perpendicular_rectangles_u. */
    public static function perpendicularRectangles(Measured $w, Measured $h, Measured $l): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $wC = Support::measured('rm_measured', $w);
        $hC = Support::measured('rm_measured', $h);
        $lC = Support::measured('rm_measured', $l);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_perpendicular_rectangles_u($wC, $hC, $lC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_perpendicular_rectangles_f32_u. */
    public static function perpendicularRectanglesF32(Measured $w, Measured $h, Measured $l): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $wC = Support::measured('rm_measured_f32', $w);
        $hC = Support::measured('rm_measured_f32', $h);
        $lC = Support::measured('rm_measured_f32', $l);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_perpendicular_rectangles_f32_u($wC, $hC, $lC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_coaxial_disks_u. */
    public static function coaxialDisks(Measured $r1, Measured $r2, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $r1C = Support::measured('rm_measured', $r1);
        $r2C = Support::measured('rm_measured', $r2);
        $hC = Support::measured('rm_measured', $h);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_coaxial_disks_u($r1C, $r2C, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_coaxial_disks_f32_u. */
    public static function coaxialDisksF32(Measured $r1, Measured $r2, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $r1C = Support::measured('rm_measured_f32', $r1);
        $r2C = Support::measured('rm_measured_f32', $r2);
        $hC = Support::measured('rm_measured_f32', $h);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_coaxial_disks_f32_u($r1C, $r2C, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_disk_to_coaxial_annulus_u. */
    public static function diskToCoaxialAnnulus(Measured $r1, Measured $rInner, Measured $rOuter, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $r1C = Support::measured('rm_measured', $r1);
        $rInnerC = Support::measured('rm_measured', $rInner);
        $rOuterC = Support::measured('rm_measured', $rOuter);
        $hC = Support::measured('rm_measured', $h);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_disk_to_coaxial_annulus_u($r1C, $rInnerC, $rOuterC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_disk_to_coaxial_annulus_f32_u. */
    public static function diskToCoaxialAnnulusF32(Measured $r1, Measured $rInner, Measured $rOuter, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $r1C = Support::measured('rm_measured_f32', $r1);
        $rInnerC = Support::measured('rm_measured_f32', $rInner);
        $rOuterC = Support::measured('rm_measured_f32', $rOuter);
        $hC = Support::measured('rm_measured_f32', $h);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_disk_to_coaxial_annulus_f32_u($r1C, $rInnerC, $rOuterC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_cylinder_end_to_end_u. */
    public static function cylinderEndToEnd(Measured $r, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rC = Support::measured('rm_measured', $r);
        $hC = Support::measured('rm_measured', $h);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_cylinder_end_to_end_u($rC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_cylinder_end_to_end_f32_u. */
    public static function cylinderEndToEndF32(Measured $r, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rC = Support::measured('rm_measured_f32', $r);
        $hC = Support::measured('rm_measured_f32', $h);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_cylinder_end_to_end_f32_u($rC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_cylinder_end_to_side_u. */
    public static function cylinderEndToSide(Measured $r, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rC = Support::measured('rm_measured', $r);
        $hC = Support::measured('rm_measured', $h);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_cylinder_end_to_side_u($rC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_cylinder_end_to_side_f32_u. */
    public static function cylinderEndToSideF32(Measured $r, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rC = Support::measured('rm_measured_f32', $r);
        $hC = Support::measured('rm_measured_f32', $h);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_cylinder_end_to_side_f32_u($rC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_cylinder_side_to_end_u. */
    public static function cylinderSideToEnd(Measured $r, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rC = Support::measured('rm_measured', $r);
        $hC = Support::measured('rm_measured', $h);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_cylinder_side_to_end_u($rC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_cylinder_side_to_end_f32_u. */
    public static function cylinderSideToEndF32(Measured $r, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rC = Support::measured('rm_measured_f32', $r);
        $hC = Support::measured('rm_measured_f32', $h);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_cylinder_side_to_end_f32_u($rC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_cylinder_side_to_self_u. */
    public static function cylinderSideToSelf(Measured $r, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rC = Support::measured('rm_measured', $r);
        $hC = Support::measured('rm_measured', $h);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_cylinder_side_to_self_u($rC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_cylinder_side_to_self_f32_u. */
    public static function cylinderSideToSelfF32(Measured $r, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rC = Support::measured('rm_measured_f32', $r);
        $hC = Support::measured('rm_measured_f32', $h);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_cylinder_side_to_self_f32_u($rC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_sphere_to_coaxial_disk_u. */
    public static function sphereToCoaxialDisk(Measured $r, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rC = Support::measured('rm_measured', $r);
        $hC = Support::measured('rm_measured', $h);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_sphere_to_coaxial_disk_u($rC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_sphere_to_coaxial_disk_f32_u. */
    public static function sphereToCoaxialDiskF32(Measured $r, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rC = Support::measured('rm_measured_f32', $r);
        $hC = Support::measured('rm_measured_f32', $h);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_sphere_to_coaxial_disk_f32_u($rC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_sphere_to_rectangle_corner_u. */
    public static function sphereToRectangleCorner(Measured $a, Measured $b, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $aC = Support::measured('rm_measured', $a);
        $bC = Support::measured('rm_measured', $b);
        $hC = Support::measured('rm_measured', $h);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_sphere_to_rectangle_corner_u($aC, $bC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_sphere_to_rectangle_corner_f32_u. */
    public static function sphereToRectangleCornerF32(Measured $a, Measured $b, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $aC = Support::measured('rm_measured_f32', $a);
        $bC = Support::measured('rm_measured_f32', $b);
        $hC = Support::measured('rm_measured_f32', $h);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_sphere_to_rectangle_corner_f32_u($aC, $bC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_concentric_spheres_u. */
    public static function concentricSpheres(Measured $rInner, Measured $rOuter): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rInnerC = Support::measured('rm_measured', $rInner);
        $rOuterC = Support::measured('rm_measured', $rOuter);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_concentric_spheres_u($rInnerC, $rOuterC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_concentric_spheres_f32_u. */
    public static function concentricSpheresF32(Measured $rInner, Measured $rOuter): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rInnerC = Support::measured('rm_measured_f32', $rInner);
        $rOuterC = Support::measured('rm_measured_f32', $rOuter);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_concentric_spheres_f32_u($rInnerC, $rOuterC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_crossed_strings_u. */
    public static function crossedStrings(Measured $crossed, Measured $uncrossed, Measured $w1): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $crossedC = Support::measured('rm_measured', $crossed);
        $uncrossedC = Support::measured('rm_measured', $uncrossed);
        $w1C = Support::measured('rm_measured', $w1);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_crossed_strings_u($crossedC, $uncrossedC, $w1C, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_crossed_strings_f32_u. */
    public static function crossedStringsF32(Measured $crossed, Measured $uncrossed, Measured $w1): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $crossedC = Support::measured('rm_measured_f32', $crossed);
        $uncrossedC = Support::measured('rm_measured_f32', $uncrossed);
        $w1C = Support::measured('rm_measured_f32', $w1);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_crossed_strings_f32_u($crossedC, $uncrossedC, $w1C, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_parallel_strips_u. */
    public static function parallelStrips(Measured $w, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $wC = Support::measured('rm_measured', $w);
        $hC = Support::measured('rm_measured', $h);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_parallel_strips_u($wC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_parallel_strips_f32_u. */
    public static function parallelStripsF32(Measured $w, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $wC = Support::measured('rm_measured_f32', $w);
        $hC = Support::measured('rm_measured_f32', $h);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_parallel_strips_f32_u($wC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_strips_common_edge_u. */
    public static function stripsCommonEdge(Measured $w1, Measured $w2, Measured $angle): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $w1C = Support::measured('rm_measured', $w1);
        $w2C = Support::measured('rm_measured', $w2);
        $angleC = Support::measured('rm_measured', $angle);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_strips_common_edge_u($w1C, $w2C, $angleC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_strips_common_edge_f32_u. */
    public static function stripsCommonEdgeF32(Measured $w1, Measured $w2, Measured $angle): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $w1C = Support::measured('rm_measured_f32', $w1);
        $w2C = Support::measured('rm_measured_f32', $w2);
        $angleC = Support::measured('rm_measured_f32', $angle);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_strips_common_edge_f32_u($w1C, $w2C, $angleC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_parallel_strips_offset_u. */
    public static function parallelStripsOffset(Measured $w1, Measured $w2, Measured $s, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $w1C = Support::measured('rm_measured', $w1);
        $w2C = Support::measured('rm_measured', $w2);
        $sC = Support::measured('rm_measured', $s);
        $hC = Support::measured('rm_measured', $h);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_parallel_strips_offset_u($w1C, $w2C, $sC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_parallel_strips_offset_f32_u. */
    public static function parallelStripsOffsetF32(Measured $w1, Measured $w2, Measured $s, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $w1C = Support::measured('rm_measured_f32', $w1);
        $w2C = Support::measured('rm_measured_f32', $w2);
        $sC = Support::measured('rm_measured_f32', $s);
        $hC = Support::measured('rm_measured_f32', $h);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_parallel_strips_offset_f32_u($w1C, $w2C, $sC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_parallel_cylinders_u. */
    public static function parallelCylinders(Measured $r, Measured $d): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rC = Support::measured('rm_measured', $r);
        $dC = Support::measured('rm_measured', $d);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_parallel_cylinders_u($rC, $dC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_parallel_cylinders_f32_u. */
    public static function parallelCylindersF32(Measured $r, Measured $d): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rC = Support::measured('rm_measured_f32', $r);
        $dC = Support::measured('rm_measured_f32', $d);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_parallel_cylinders_f32_u($rC, $dC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_concentric_cylinders_u. */
    public static function concentricCylinders(Measured $rInner, Measured $rOuter): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rInnerC = Support::measured('rm_measured', $rInner);
        $rOuterC = Support::measured('rm_measured', $rOuter);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_concentric_cylinders_u($rInnerC, $rOuterC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_concentric_cylinders_f32_u. */
    public static function concentricCylindersF32(Measured $rInner, Measured $rOuter): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rInnerC = Support::measured('rm_measured_f32', $rInner);
        $rOuterC = Support::measured('rm_measured_f32', $rOuter);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_concentric_cylinders_f32_u($rInnerC, $rOuterC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_plane_to_tube_row_u. */
    public static function planeToTubeRow(Measured $d, Measured $s): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $dC = Support::measured('rm_measured', $d);
        $sC = Support::measured('rm_measured', $s);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_plane_to_tube_row_u($dC, $sC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_plane_to_tube_row_f32_u. */
    public static function planeToTubeRowF32(Measured $d, Measured $s): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $dC = Support::measured('rm_measured_f32', $d);
        $sC = Support::measured('rm_measured_f32', $s);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_plane_to_tube_row_f32_u($dC, $sC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_strip_to_cylinder_u. */
    public static function stripToCylinder(Measured $r, Measured $b1, Measured $b2, Measured $c): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rC = Support::measured('rm_measured', $r);
        $b1C = Support::measured('rm_measured', $b1);
        $b2C = Support::measured('rm_measured', $b2);
        $cC = Support::measured('rm_measured', $c);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_strip_to_cylinder_u($rC, $b1C, $b2C, $cC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_strip_to_cylinder_f32_u. */
    public static function stripToCylinderF32(Measured $r, Measured $b1, Measured $b2, Measured $c): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rC = Support::measured('rm_measured_f32', $r);
        $b1C = Support::measured('rm_measured_f32', $b1);
        $b2C = Support::measured('rm_measured_f32', $b2);
        $cC = Support::measured('rm_measured_f32', $c);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_strip_to_cylinder_f32_u($rC, $b1C, $b2C, $cC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_element_to_parallel_rectangle_u. */
    public static function elementToParallelRectangle(Measured $a, Measured $b, Measured $c): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $aC = Support::measured('rm_measured', $a);
        $bC = Support::measured('rm_measured', $b);
        $cC = Support::measured('rm_measured', $c);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_element_to_parallel_rectangle_u($aC, $bC, $cC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_element_to_parallel_rectangle_f32_u. */
    public static function elementToParallelRectangleF32(Measured $a, Measured $b, Measured $c): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $aC = Support::measured('rm_measured_f32', $a);
        $bC = Support::measured('rm_measured_f32', $b);
        $cC = Support::measured('rm_measured_f32', $c);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_element_to_parallel_rectangle_f32_u($aC, $bC, $cC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_element_to_perpendicular_rectangle_u. */
    public static function elementToPerpendicularRectangle(Measured $a, Measured $b, Measured $c): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $aC = Support::measured('rm_measured', $a);
        $bC = Support::measured('rm_measured', $b);
        $cC = Support::measured('rm_measured', $c);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_element_to_perpendicular_rectangle_u($aC, $bC, $cC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_element_to_perpendicular_rectangle_f32_u. */
    public static function elementToPerpendicularRectangleF32(Measured $a, Measured $b, Measured $c): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $aC = Support::measured('rm_measured_f32', $a);
        $bC = Support::measured('rm_measured_f32', $b);
        $cC = Support::measured('rm_measured_f32', $c);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_element_to_perpendicular_rectangle_f32_u($aC, $bC, $cC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_element_to_coaxial_disk_u. */
    public static function elementToCoaxialDisk(Measured $r, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rC = Support::measured('rm_measured', $r);
        $hC = Support::measured('rm_measured', $h);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_element_to_coaxial_disk_u($rC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_element_to_coaxial_disk_f32_u. */
    public static function elementToCoaxialDiskF32(Measured $r, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rC = Support::measured('rm_measured_f32', $r);
        $hC = Support::measured('rm_measured_f32', $h);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_element_to_coaxial_disk_f32_u($rC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_element_to_sphere_u. */
    public static function elementToSphere(Measured $r, Measured $d): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rC = Support::measured('rm_measured', $r);
        $dC = Support::measured('rm_measured', $d);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_element_to_sphere_u($rC, $dC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_element_to_sphere_f32_u. */
    public static function elementToSphereF32(Measured $r, Measured $d): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rC = Support::measured('rm_measured_f32', $r);
        $dC = Support::measured('rm_measured_f32', $d);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_element_to_sphere_f32_u($rC, $dC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_coaxial_cylinders_outer_to_inner_u. */
    public static function coaxialCylindersOuterToInner(Measured $rInner, Measured $rOuter, Measured $l): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rInnerC = Support::measured('rm_measured', $rInner);
        $rOuterC = Support::measured('rm_measured', $rOuter);
        $lC = Support::measured('rm_measured', $l);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_outer_to_inner_u($rInnerC, $rOuterC, $lC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_coaxial_cylinders_outer_to_inner_f32_u. */
    public static function coaxialCylindersOuterToInnerF32(Measured $rInner, Measured $rOuter, Measured $l): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rInnerC = Support::measured('rm_measured_f32', $rInner);
        $rOuterC = Support::measured('rm_measured_f32', $rOuter);
        $lC = Support::measured('rm_measured_f32', $l);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_outer_to_inner_f32_u($rInnerC, $rOuterC, $lC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_coaxial_cylinders_inner_to_outer_u. */
    public static function coaxialCylindersInnerToOuter(Measured $rInner, Measured $rOuter, Measured $l): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rInnerC = Support::measured('rm_measured', $rInner);
        $rOuterC = Support::measured('rm_measured', $rOuter);
        $lC = Support::measured('rm_measured', $l);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_inner_to_outer_u($rInnerC, $rOuterC, $lC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_coaxial_cylinders_inner_to_outer_f32_u. */
    public static function coaxialCylindersInnerToOuterF32(Measured $rInner, Measured $rOuter, Measured $l): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rInnerC = Support::measured('rm_measured_f32', $rInner);
        $rOuterC = Support::measured('rm_measured_f32', $rOuter);
        $lC = Support::measured('rm_measured_f32', $l);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_inner_to_outer_f32_u($rInnerC, $rOuterC, $lC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_coaxial_cylinders_outer_to_self_u. */
    public static function coaxialCylindersOuterToSelf(Measured $rInner, Measured $rOuter, Measured $l): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rInnerC = Support::measured('rm_measured', $rInner);
        $rOuterC = Support::measured('rm_measured', $rOuter);
        $lC = Support::measured('rm_measured', $l);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_outer_to_self_u($rInnerC, $rOuterC, $lC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_coaxial_cylinders_outer_to_self_f32_u. */
    public static function coaxialCylindersOuterToSelfF32(Measured $rInner, Measured $rOuter, Measured $l): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rInnerC = Support::measured('rm_measured_f32', $rInner);
        $rOuterC = Support::measured('rm_measured_f32', $rOuter);
        $lC = Support::measured('rm_measured_f32', $l);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_outer_to_self_f32_u($rInnerC, $rOuterC, $lC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_coaxial_cylinders_outer_to_end_u. */
    public static function coaxialCylindersOuterToEnd(Measured $rInner, Measured $rOuter, Measured $l): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rInnerC = Support::measured('rm_measured', $rInner);
        $rOuterC = Support::measured('rm_measured', $rOuter);
        $lC = Support::measured('rm_measured', $l);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_outer_to_end_u($rInnerC, $rOuterC, $lC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_coaxial_cylinders_outer_to_end_f32_u. */
    public static function coaxialCylindersOuterToEndF32(Measured $rInner, Measured $rOuter, Measured $l): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rInnerC = Support::measured('rm_measured_f32', $rInner);
        $rOuterC = Support::measured('rm_measured_f32', $rOuter);
        $lC = Support::measured('rm_measured_f32', $l);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_outer_to_end_f32_u($rInnerC, $rOuterC, $lC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_annulus_to_coaxial_disk_u. */
    public static function annulusToCoaxialDisk(Measured $rInner, Measured $rOuter, Measured $r2, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rInnerC = Support::measured('rm_measured', $rInner);
        $rOuterC = Support::measured('rm_measured', $rOuter);
        $r2C = Support::measured('rm_measured', $r2);
        $hC = Support::measured('rm_measured', $h);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_annulus_to_coaxial_disk_u($rInnerC, $rOuterC, $r2C, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_annulus_to_coaxial_disk_f32_u. */
    public static function annulusToCoaxialDiskF32(Measured $rInner, Measured $rOuter, Measured $r2, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rInnerC = Support::measured('rm_measured_f32', $rInner);
        $rOuterC = Support::measured('rm_measured_f32', $rOuter);
        $r2C = Support::measured('rm_measured_f32', $r2);
        $hC = Support::measured('rm_measured_f32', $h);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_annulus_to_coaxial_disk_f32_u($rInnerC, $rOuterC, $r2C, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_annulus_to_coaxial_annulus_u. */
    public static function annulusToCoaxialAnnulus(Measured $r1Inner, Measured $r1Outer, Measured $r2Inner, Measured $r2Outer, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $r1InnerC = Support::measured('rm_measured', $r1Inner);
        $r1OuterC = Support::measured('rm_measured', $r1Outer);
        $r2InnerC = Support::measured('rm_measured', $r2Inner);
        $r2OuterC = Support::measured('rm_measured', $r2Outer);
        $hC = Support::measured('rm_measured', $h);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_annulus_to_coaxial_annulus_u($r1InnerC, $r1OuterC, $r2InnerC, $r2OuterC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_annulus_to_coaxial_annulus_f32_u. */
    public static function annulusToCoaxialAnnulusF32(Measured $r1Inner, Measured $r1Outer, Measured $r2Inner, Measured $r2Outer, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $r1InnerC = Support::measured('rm_measured_f32', $r1Inner);
        $r1OuterC = Support::measured('rm_measured_f32', $r1Outer);
        $r2InnerC = Support::measured('rm_measured_f32', $r2Inner);
        $r2OuterC = Support::measured('rm_measured_f32', $r2Outer);
        $hC = Support::measured('rm_measured_f32', $h);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_annulus_to_coaxial_annulus_f32_u($r1InnerC, $r1OuterC, $r2InnerC, $r2OuterC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_element_to_parallel_rectangle_offset_u. */
    public static function elementToParallelRectangleOffset(Measured $x0, Measured $x1, Measured $y0, Measured $y1, Measured $c): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $x0C = Support::measured('rm_measured', $x0);
        $x1C = Support::measured('rm_measured', $x1);
        $y0C = Support::measured('rm_measured', $y0);
        $y1C = Support::measured('rm_measured', $y1);
        $cC = Support::measured('rm_measured', $c);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_element_to_parallel_rectangle_offset_u($x0C, $x1C, $y0C, $y1C, $cC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_element_to_parallel_rectangle_offset_f32_u. */
    public static function elementToParallelRectangleOffsetF32(Measured $x0, Measured $x1, Measured $y0, Measured $y1, Measured $c): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $x0C = Support::measured('rm_measured_f32', $x0);
        $x1C = Support::measured('rm_measured_f32', $x1);
        $y0C = Support::measured('rm_measured_f32', $y0);
        $y1C = Support::measured('rm_measured_f32', $y1);
        $cC = Support::measured('rm_measured_f32', $c);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_element_to_parallel_rectangle_offset_f32_u($x0C, $x1C, $y0C, $y1C, $cC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_element_to_perpendicular_rectangle_offset_u. */
    public static function elementToPerpendicularRectangleOffset(Measured $d, Measured $y0, Measured $y1, Measured $z0, Measured $z1): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $dC = Support::measured('rm_measured', $d);
        $y0C = Support::measured('rm_measured', $y0);
        $y1C = Support::measured('rm_measured', $y1);
        $z0C = Support::measured('rm_measured', $z0);
        $z1C = Support::measured('rm_measured', $z1);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_element_to_perpendicular_rectangle_offset_u($dC, $y0C, $y1C, $z0C, $z1C, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_element_to_perpendicular_rectangle_offset_f32_u. */
    public static function elementToPerpendicularRectangleOffsetF32(Measured $d, Measured $y0, Measured $y1, Measured $z0, Measured $z1): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $dC = Support::measured('rm_measured_f32', $d);
        $y0C = Support::measured('rm_measured_f32', $y0);
        $y1C = Support::measured('rm_measured_f32', $y1);
        $z0C = Support::measured('rm_measured_f32', $z0);
        $z1C = Support::measured('rm_measured_f32', $z1);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_element_to_perpendicular_rectangle_offset_f32_u($dC, $y0C, $y1C, $z0C, $z1C, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_element_to_parallel_disk_offset_u. */
    public static function elementToParallelDiskOffset(Measured $r, Measured $h, Measured $e): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rC = Support::measured('rm_measured', $r);
        $hC = Support::measured('rm_measured', $h);
        $eC = Support::measured('rm_measured', $e);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_element_to_parallel_disk_offset_u($rC, $hC, $eC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_element_to_parallel_disk_offset_f32_u. */
    public static function elementToParallelDiskOffsetF32(Measured $r, Measured $h, Measured $e): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rC = Support::measured('rm_measured_f32', $r);
        $hC = Support::measured('rm_measured_f32', $h);
        $eC = Support::measured('rm_measured_f32', $e);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_element_to_parallel_disk_offset_f32_u($rC, $hC, $eC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_element_to_parallel_annulus_offset_u. */
    public static function elementToParallelAnnulusOffset(Measured $rInner, Measured $rOuter, Measured $h, Measured $e): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rInnerC = Support::measured('rm_measured', $rInner);
        $rOuterC = Support::measured('rm_measured', $rOuter);
        $hC = Support::measured('rm_measured', $h);
        $eC = Support::measured('rm_measured', $e);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_element_to_parallel_annulus_offset_u($rInnerC, $rOuterC, $hC, $eC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_element_to_parallel_annulus_offset_f32_u. */
    public static function elementToParallelAnnulusOffsetF32(Measured $rInner, Measured $rOuter, Measured $h, Measured $e): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rInnerC = Support::measured('rm_measured_f32', $rInner);
        $rOuterC = Support::measured('rm_measured_f32', $rOuter);
        $hC = Support::measured('rm_measured_f32', $h);
        $eC = Support::measured('rm_measured_f32', $e);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_element_to_parallel_annulus_offset_f32_u($rInnerC, $rOuterC, $hC, $eC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_two_surface_exchange_u. */
    public static function twoSurfaceExchange(Measured $e1, Measured $e2, Measured $a1, Measured $a2, Measured $f12): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $e1C = Support::measured('rm_measured', $e1);
        $e2C = Support::measured('rm_measured', $e2);
        $a1C = Support::measured('rm_measured', $a1);
        $a2C = Support::measured('rm_measured', $a2);
        $f12C = Support::measured('rm_measured', $f12);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_two_surface_exchange_u($e1C, $e2C, $a1C, $a2C, $f12C, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_two_surface_exchange_f32_u. */
    public static function twoSurfaceExchangeF32(Measured $e1, Measured $e2, Measured $a1, Measured $a2, Measured $f12): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $e1C = Support::measured('rm_measured_f32', $e1);
        $e2C = Support::measured('rm_measured_f32', $e2);
        $a1C = Support::measured('rm_measured_f32', $a1);
        $a2C = Support::measured('rm_measured_f32', $a2);
        $f12C = Support::measured('rm_measured_f32', $f12);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_two_surface_exchange_f32_u($e1C, $e2C, $a1C, $a2C, $f12C, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_reradiating_exchange_u. */
    public static function reradiatingExchange(Measured $e1, Measured $e2, Measured $a1, Measured $a2, Measured $f12): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $e1C = Support::measured('rm_measured', $e1);
        $e2C = Support::measured('rm_measured', $e2);
        $a1C = Support::measured('rm_measured', $a1);
        $a2C = Support::measured('rm_measured', $a2);
        $f12C = Support::measured('rm_measured', $f12);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_reradiating_exchange_u($e1C, $e2C, $a1C, $a2C, $f12C, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_reradiating_exchange_f32_u. */
    public static function reradiatingExchangeF32(Measured $e1, Measured $e2, Measured $a1, Measured $a2, Measured $f12): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $e1C = Support::measured('rm_measured_f32', $e1);
        $e2C = Support::measured('rm_measured_f32', $e2);
        $a1C = Support::measured('rm_measured_f32', $a1);
        $a2C = Support::measured('rm_measured_f32', $a2);
        $f12C = Support::measured('rm_measured_f32', $f12);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_reradiating_exchange_f32_u($e1C, $e2C, $a1C, $a2C, $f12C, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_sphere_to_parallel_rectangle_offset_u. */
    public static function sphereToParallelRectangleOffset(Measured $x0, Measured $x1, Measured $y0, Measured $y1, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $x0C = Support::measured('rm_measured', $x0);
        $x1C = Support::measured('rm_measured', $x1);
        $y0C = Support::measured('rm_measured', $y0);
        $y1C = Support::measured('rm_measured', $y1);
        $hC = Support::measured('rm_measured', $h);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_sphere_to_parallel_rectangle_offset_u($x0C, $x1C, $y0C, $y1C, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_sphere_to_parallel_rectangle_offset_f32_u. */
    public static function sphereToParallelRectangleOffsetF32(Measured $x0, Measured $x1, Measured $y0, Measured $y1, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $x0C = Support::measured('rm_measured_f32', $x0);
        $x1C = Support::measured('rm_measured_f32', $x1);
        $y0C = Support::measured('rm_measured_f32', $y0);
        $y1C = Support::measured('rm_measured_f32', $y1);
        $hC = Support::measured('rm_measured_f32', $h);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_sphere_to_parallel_rectangle_offset_f32_u($x0C, $x1C, $y0C, $y1C, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_sphere_to_coaxial_annulus_u. */
    public static function sphereToCoaxialAnnulus(Measured $rInner, Measured $rOuter, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rInnerC = Support::measured('rm_measured', $rInner);
        $rOuterC = Support::measured('rm_measured', $rOuter);
        $hC = Support::measured('rm_measured', $h);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_sphere_to_coaxial_annulus_u($rInnerC, $rOuterC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_sphere_to_coaxial_annulus_f32_u. */
    public static function sphereToCoaxialAnnulusF32(Measured $rInner, Measured $rOuter, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rInnerC = Support::measured('rm_measured_f32', $rInner);
        $rOuterC = Support::measured('rm_measured_f32', $rOuter);
        $hC = Support::measured('rm_measured_f32', $h);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_sphere_to_coaxial_annulus_f32_u($rInnerC, $rOuterC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_parallel_cylinders_unequal_u. */
    public static function parallelCylindersUnequal(Measured $r1, Measured $r2, Measured $d): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $r1C = Support::measured('rm_measured', $r1);
        $r2C = Support::measured('rm_measured', $r2);
        $dC = Support::measured('rm_measured', $d);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_parallel_cylinders_unequal_u($r1C, $r2C, $dC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_parallel_cylinders_unequal_f32_u. */
    public static function parallelCylindersUnequalF32(Measured $r1, Measured $r2, Measured $d): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $r1C = Support::measured('rm_measured_f32', $r1);
        $r2C = Support::measured('rm_measured_f32', $r2);
        $dC = Support::measured('rm_measured_f32', $d);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_parallel_cylinders_unequal_f32_u($r1C, $r2C, $dC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_cone_lateral_to_base_u. */
    public static function coneLateralToBase(Measured $halfAngle): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $halfAngleC = Support::measured('rm_measured', $halfAngle);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_cone_lateral_to_base_u($halfAngleC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_cone_lateral_to_base_f32_u. */
    public static function coneLateralToBaseF32(Measured $halfAngle): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $halfAngleC = Support::measured('rm_measured_f32', $halfAngle);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_cone_lateral_to_base_f32_u($halfAngleC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_cone_lateral_to_lateral_u. */
    public static function coneLateralToLateral(Measured $halfAngle): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $halfAngleC = Support::measured('rm_measured', $halfAngle);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_cone_lateral_to_lateral_u($halfAngleC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_cone_lateral_to_lateral_f32_u. */
    public static function coneLateralToLateralF32(Measured $halfAngle): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $halfAngleC = Support::measured('rm_measured_f32', $halfAngle);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_cone_lateral_to_lateral_f32_u($halfAngleC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_frustum_end_to_lateral_u. */
    public static function frustumEndToLateral(Measured $rEnd, Measured $rOther, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rEndC = Support::measured('rm_measured', $rEnd);
        $rOtherC = Support::measured('rm_measured', $rOther);
        $hC = Support::measured('rm_measured', $h);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_frustum_end_to_lateral_u($rEndC, $rOtherC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_frustum_end_to_lateral_f32_u. */
    public static function frustumEndToLateralF32(Measured $rEnd, Measured $rOther, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rEndC = Support::measured('rm_measured_f32', $rEnd);
        $rOtherC = Support::measured('rm_measured_f32', $rOther);
        $hC = Support::measured('rm_measured_f32', $h);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_frustum_end_to_lateral_f32_u($rEndC, $rOtherC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_frustum_lateral_to_end_u. */
    public static function frustumLateralToEnd(Measured $rEnd, Measured $rOther, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rEndC = Support::measured('rm_measured', $rEnd);
        $rOtherC = Support::measured('rm_measured', $rOther);
        $hC = Support::measured('rm_measured', $h);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_frustum_lateral_to_end_u($rEndC, $rOtherC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_frustum_lateral_to_end_f32_u. */
    public static function frustumLateralToEndF32(Measured $rEnd, Measured $rOther, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $rEndC = Support::measured('rm_measured_f32', $rEnd);
        $rOtherC = Support::measured('rm_measured_f32', $rOther);
        $hC = Support::measured('rm_measured_f32', $h);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_frustum_lateral_to_end_f32_u($rEndC, $rOtherC, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_frustum_lateral_to_lateral_u. */
    public static function frustumLateralToLateral(Measured $r1, Measured $r2, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $r1C = Support::measured('rm_measured', $r1);
        $r2C = Support::measured('rm_measured', $r2);
        $hC = Support::measured('rm_measured', $h);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_frustum_lateral_to_lateral_u($r1C, $r2C, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_frustum_lateral_to_lateral_f32_u. */
    public static function frustumLateralToLateralF32(Measured $r1, Measured $r2, Measured $h): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $r1C = Support::measured('rm_measured_f32', $r1);
        $r2C = Support::measured('rm_measured_f32', $r2);
        $hC = Support::measured('rm_measured_f32', $h);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_frustum_lateral_to_lateral_f32_u($r1C, $r2C, $hC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_parallel_rectangles_offset_u. */
    public static function parallelRectanglesOffset(array $r1, array $r2, Measured $z): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $r1C = Support::rectMeasured('rm_viewfactor_rect_measured', $r1);
        $r2C = Support::rectMeasured('rm_viewfactor_rect_measured', $r2);
        $zC = Support::measured('rm_measured', $z);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_parallel_rectangles_offset_u(FFI::addr($r1C), FFI::addr($r2C), $zC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_parallel_rectangles_offset_f32_u. */
    public static function parallelRectanglesOffsetF32(array $r1, array $r2, Measured $z): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $r1C = Support::rectMeasured('rm_viewfactor_rect_measured_f32', $r1);
        $r2C = Support::rectMeasured('rm_viewfactor_rect_measured_f32', $r2);
        $zC = Support::measured('rm_measured_f32', $z);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_parallel_rectangles_offset_f32_u(FFI::addr($r1C), FFI::addr($r2C), $zC, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_perpendicular_rectangles_offset_u. */
    public static function perpendicularRectanglesOffset(array $r1, array $r2): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $r1C = Support::rectMeasured('rm_viewfactor_rect_measured', $r1);
        $r2C = Support::rectMeasured('rm_viewfactor_rect_measured', $r2);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_perpendicular_rectangles_offset_u(FFI::addr($r1C), FFI::addr($r2C), FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_perpendicular_rectangles_offset_f32_u. */
    public static function perpendicularRectanglesOffsetF32(array $r1, array $r2): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $r1C = Support::rectMeasured('rm_viewfactor_rect_measured_f32', $r1);
        $r2C = Support::rectMeasured('rm_viewfactor_rect_measured_f32', $r2);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_perpendicular_rectangles_offset_f32_u(FFI::addr($r1C), FFI::addr($r2C), FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_shielded_plates_exchange_u. */
    public static function shieldedPlatesExchange(Measured $e1, Measured $e2, Measured $eShield, int $shields): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $e1C = Support::measured('rm_measured', $e1);
        $e2C = Support::measured('rm_measured', $e2);
        $eShieldC = Support::measured('rm_measured', $eShield);
        $out = $ffi->new('rm_measured_out');
        $code = $ffi->rm_viewfactor_shielded_plates_exchange_u($e1C, $e2C, $eShieldC, $shields, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_shielded_plates_exchange_f32_u. */
    public static function shieldedPlatesExchangeF32(Measured $e1, Measured $e2, Measured $eShield, int $shields): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $e1C = Support::measured('rm_measured_f32', $e1);
        $e2C = Support::measured('rm_measured_f32', $e2);
        $eShieldC = Support::measured('rm_measured_f32', $eShield);
        $out = $ffi->new('rm_measured_out_f32');
        $code = $ffi->rm_viewfactor_shielded_plates_exchange_f32_u($e1C, $e2C, $eShieldC, $shields, FFI::addr($out), FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::measuredResult($out);
    }

    /** Call rm_viewfactor_reciprocity_propagate. */
    public static function reciprocityPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_reciprocity_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_reciprocity_propagate_f32. */
    public static function reciprocityPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_reciprocity_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_parallel_rectangles_propagate. */
    public static function parallelRectanglesPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_parallel_rectangles_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_parallel_rectangles_propagate_f32. */
    public static function parallelRectanglesPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_parallel_rectangles_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_perpendicular_rectangles_propagate. */
    public static function perpendicularRectanglesPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_perpendicular_rectangles_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_perpendicular_rectangles_propagate_f32. */
    public static function perpendicularRectanglesPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_perpendicular_rectangles_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_coaxial_disks_propagate. */
    public static function coaxialDisksPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_coaxial_disks_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_coaxial_disks_propagate_f32. */
    public static function coaxialDisksPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_coaxial_disks_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_disk_to_coaxial_annulus_propagate. */
    public static function diskToCoaxialAnnulusPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_disk_to_coaxial_annulus_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_disk_to_coaxial_annulus_propagate_f32. */
    public static function diskToCoaxialAnnulusPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_disk_to_coaxial_annulus_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_cylinder_end_to_end_propagate. */
    public static function cylinderEndToEndPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_cylinder_end_to_end_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_cylinder_end_to_end_propagate_f32. */
    public static function cylinderEndToEndPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_cylinder_end_to_end_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_cylinder_end_to_side_propagate. */
    public static function cylinderEndToSidePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_cylinder_end_to_side_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_cylinder_end_to_side_propagate_f32. */
    public static function cylinderEndToSidePropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_cylinder_end_to_side_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_cylinder_side_to_end_propagate. */
    public static function cylinderSideToEndPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_cylinder_side_to_end_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_cylinder_side_to_end_propagate_f32. */
    public static function cylinderSideToEndPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_cylinder_side_to_end_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_cylinder_side_to_self_propagate. */
    public static function cylinderSideToSelfPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_cylinder_side_to_self_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_cylinder_side_to_self_propagate_f32. */
    public static function cylinderSideToSelfPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_cylinder_side_to_self_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_sphere_to_coaxial_disk_propagate. */
    public static function sphereToCoaxialDiskPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_sphere_to_coaxial_disk_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_sphere_to_coaxial_disk_propagate_f32. */
    public static function sphereToCoaxialDiskPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_sphere_to_coaxial_disk_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_sphere_to_rectangle_corner_propagate. */
    public static function sphereToRectangleCornerPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_sphere_to_rectangle_corner_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_sphere_to_rectangle_corner_propagate_f32. */
    public static function sphereToRectangleCornerPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_sphere_to_rectangle_corner_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_concentric_spheres_propagate. */
    public static function concentricSpheresPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_concentric_spheres_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_concentric_spheres_propagate_f32. */
    public static function concentricSpheresPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_concentric_spheres_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_crossed_strings_propagate. */
    public static function crossedStringsPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_crossed_strings_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_crossed_strings_propagate_f32. */
    public static function crossedStringsPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_crossed_strings_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_parallel_strips_propagate. */
    public static function parallelStripsPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_parallel_strips_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_parallel_strips_propagate_f32. */
    public static function parallelStripsPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_parallel_strips_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_strips_common_edge_propagate. */
    public static function stripsCommonEdgePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_strips_common_edge_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_strips_common_edge_propagate_f32. */
    public static function stripsCommonEdgePropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_strips_common_edge_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_parallel_strips_offset_propagate. */
    public static function parallelStripsOffsetPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_parallel_strips_offset_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_parallel_strips_offset_propagate_f32. */
    public static function parallelStripsOffsetPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_parallel_strips_offset_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_parallel_cylinders_propagate. */
    public static function parallelCylindersPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_parallel_cylinders_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_parallel_cylinders_propagate_f32. */
    public static function parallelCylindersPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_parallel_cylinders_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_concentric_cylinders_propagate. */
    public static function concentricCylindersPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_concentric_cylinders_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_concentric_cylinders_propagate_f32. */
    public static function concentricCylindersPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_concentric_cylinders_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_plane_to_tube_row_propagate. */
    public static function planeToTubeRowPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_plane_to_tube_row_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_plane_to_tube_row_propagate_f32. */
    public static function planeToTubeRowPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_plane_to_tube_row_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_strip_to_cylinder_propagate. */
    public static function stripToCylinderPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_strip_to_cylinder_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_strip_to_cylinder_propagate_f32. */
    public static function stripToCylinderPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_strip_to_cylinder_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_element_to_parallel_rectangle_propagate. */
    public static function elementToParallelRectanglePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_element_to_parallel_rectangle_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_element_to_parallel_rectangle_propagate_f32. */
    public static function elementToParallelRectanglePropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_element_to_parallel_rectangle_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_element_to_perpendicular_rectangle_propagate. */
    public static function elementToPerpendicularRectanglePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_element_to_perpendicular_rectangle_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_element_to_perpendicular_rectangle_propagate_f32. */
    public static function elementToPerpendicularRectanglePropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_element_to_perpendicular_rectangle_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_element_to_coaxial_disk_propagate. */
    public static function elementToCoaxialDiskPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_element_to_coaxial_disk_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_element_to_coaxial_disk_propagate_f32. */
    public static function elementToCoaxialDiskPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_element_to_coaxial_disk_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_element_to_sphere_propagate. */
    public static function elementToSpherePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_element_to_sphere_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_element_to_sphere_propagate_f32. */
    public static function elementToSpherePropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_element_to_sphere_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_coaxial_cylinders_outer_to_inner_propagate. */
    public static function coaxialCylindersOuterToInnerPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_outer_to_inner_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_coaxial_cylinders_outer_to_inner_propagate_f32. */
    public static function coaxialCylindersOuterToInnerPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_outer_to_inner_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_coaxial_cylinders_inner_to_outer_propagate. */
    public static function coaxialCylindersInnerToOuterPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_inner_to_outer_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_coaxial_cylinders_inner_to_outer_propagate_f32. */
    public static function coaxialCylindersInnerToOuterPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_inner_to_outer_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_coaxial_cylinders_outer_to_self_propagate. */
    public static function coaxialCylindersOuterToSelfPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_outer_to_self_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_coaxial_cylinders_outer_to_self_propagate_f32. */
    public static function coaxialCylindersOuterToSelfPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_outer_to_self_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_coaxial_cylinders_outer_to_end_propagate. */
    public static function coaxialCylindersOuterToEndPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_outer_to_end_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_coaxial_cylinders_outer_to_end_propagate_f32. */
    public static function coaxialCylindersOuterToEndPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_coaxial_cylinders_outer_to_end_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_annulus_to_coaxial_disk_propagate. */
    public static function annulusToCoaxialDiskPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_annulus_to_coaxial_disk_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_annulus_to_coaxial_disk_propagate_f32. */
    public static function annulusToCoaxialDiskPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_annulus_to_coaxial_disk_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_annulus_to_coaxial_annulus_propagate. */
    public static function annulusToCoaxialAnnulusPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_annulus_to_coaxial_annulus_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_annulus_to_coaxial_annulus_propagate_f32. */
    public static function annulusToCoaxialAnnulusPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_annulus_to_coaxial_annulus_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_element_to_parallel_rectangle_offset_propagate. */
    public static function elementToParallelRectangleOffsetPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_element_to_parallel_rectangle_offset_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_element_to_parallel_rectangle_offset_propagate_f32. */
    public static function elementToParallelRectangleOffsetPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_element_to_parallel_rectangle_offset_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_element_to_perpendicular_rectangle_offset_propagate. */
    public static function elementToPerpendicularRectangleOffsetPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_element_to_perpendicular_rectangle_offset_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_element_to_perpendicular_rectangle_offset_propagate_f32. */
    public static function elementToPerpendicularRectangleOffsetPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_element_to_perpendicular_rectangle_offset_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_element_to_parallel_disk_offset_propagate. */
    public static function elementToParallelDiskOffsetPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_element_to_parallel_disk_offset_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_element_to_parallel_disk_offset_propagate_f32. */
    public static function elementToParallelDiskOffsetPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_element_to_parallel_disk_offset_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_element_to_parallel_annulus_offset_propagate. */
    public static function elementToParallelAnnulusOffsetPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_element_to_parallel_annulus_offset_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_element_to_parallel_annulus_offset_propagate_f32. */
    public static function elementToParallelAnnulusOffsetPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_element_to_parallel_annulus_offset_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_two_surface_exchange_propagate. */
    public static function twoSurfaceExchangePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_two_surface_exchange_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_two_surface_exchange_propagate_f32. */
    public static function twoSurfaceExchangePropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_two_surface_exchange_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_reradiating_exchange_propagate. */
    public static function reradiatingExchangePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_reradiating_exchange_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_reradiating_exchange_propagate_f32. */
    public static function reradiatingExchangePropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_reradiating_exchange_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_sphere_to_parallel_rectangle_offset_propagate. */
    public static function sphereToParallelRectangleOffsetPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_sphere_to_parallel_rectangle_offset_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_sphere_to_parallel_rectangle_offset_propagate_f32. */
    public static function sphereToParallelRectangleOffsetPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_sphere_to_parallel_rectangle_offset_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_sphere_to_coaxial_annulus_propagate. */
    public static function sphereToCoaxialAnnulusPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_sphere_to_coaxial_annulus_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_sphere_to_coaxial_annulus_propagate_f32. */
    public static function sphereToCoaxialAnnulusPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_sphere_to_coaxial_annulus_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_parallel_cylinders_unequal_propagate. */
    public static function parallelCylindersUnequalPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_parallel_cylinders_unequal_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_parallel_cylinders_unequal_propagate_f32. */
    public static function parallelCylindersUnequalPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_parallel_cylinders_unequal_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_cone_lateral_to_base_propagate. */
    public static function coneLateralToBasePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_cone_lateral_to_base_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_cone_lateral_to_base_propagate_f32. */
    public static function coneLateralToBasePropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_cone_lateral_to_base_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_cone_lateral_to_lateral_propagate. */
    public static function coneLateralToLateralPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_cone_lateral_to_lateral_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_cone_lateral_to_lateral_propagate_f32. */
    public static function coneLateralToLateralPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_cone_lateral_to_lateral_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_frustum_end_to_lateral_propagate. */
    public static function frustumEndToLateralPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_frustum_end_to_lateral_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_frustum_end_to_lateral_propagate_f32. */
    public static function frustumEndToLateralPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_frustum_end_to_lateral_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_frustum_lateral_to_end_propagate. */
    public static function frustumLateralToEndPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_frustum_lateral_to_end_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_frustum_lateral_to_end_propagate_f32. */
    public static function frustumLateralToEndPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_frustum_lateral_to_end_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_frustum_lateral_to_lateral_propagate. */
    public static function frustumLateralToLateralPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_frustum_lateral_to_lateral_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_frustum_lateral_to_lateral_propagate_f32. */
    public static function frustumLateralToLateralPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_frustum_lateral_to_lateral_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_parallel_rectangles_offset_propagate. */
    public static function parallelRectanglesOffsetPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_parallel_rectangles_offset_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_parallel_rectangles_offset_propagate_f32. */
    public static function parallelRectanglesOffsetPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_parallel_rectangles_offset_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_perpendicular_rectangles_offset_propagate. */
    public static function perpendicularRectanglesOffsetPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_perpendicular_rectangles_offset_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_perpendicular_rectangles_offset_propagate_f32. */
    public static function perpendicularRectanglesOffsetPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_perpendicular_rectangles_offset_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_shielded_plates_exchange_propagate. */
    public static function shieldedPlatesExchangePropagate(array $values, array $stdDevs, int $shields, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('double');
        $outStd = $ffi->new('double');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('double', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_shielded_plates_exchange_propagate(Support::array('double', $values), Support::array('double', $stdDevs),
            $corr === null ? null : Support::array('double', $corr), $shields, FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }

    /** Call rm_viewfactor_shielded_plates_exchange_propagate_f32. */
    public static function shieldedPlatesExchangePropagateF32(array $values, array $stdDevs, int $shields, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('float');
        $outStd = $ffi->new('float');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('float', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->rm_viewfactor_shielded_plates_exchange_propagate_f32(Support::array('float', $values), Support::array('float', $stdDevs),
            $corr === null ? null : Support::array('float', $corr), $shields, FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
    }
}
