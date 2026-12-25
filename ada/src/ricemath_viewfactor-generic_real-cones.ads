--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use IEEE floating-point arithmetic.

--  Interior views of a closed right circular cone and conical frustum.
--  Lengths are in one unit, angles in radians, results dimensionless.

generic
package Ricemath_Viewfactor.Generic_Real.Cones with SPARK_Mode => Off is
   --  F = sin(a). Invalid_Input: finite 0<a<pi/2.
   function Cone_Lateral_To_Base (Half_Angle : Real) return Result;
   --  F = 1 - sin(a). Invalid_Input: finite 0<a<pi/2.
   function Cone_Lateral_To_Lateral (Half_Angle : Real) return Result;
   --  F = 1 - Disk(r_end,r_other,h).
   --  Invalid_Input: finite r_end,r_other,h>0, in order. No_Value: nonfinite.
   function Frustum_End_To_Lateral (R_End, R_Other, H : Real) return Result;
   --  By reciprocity: r_end^2 F(end to lateral) / ((r_end+r_other) slant).
   --  Errors as for Frustum_End_To_Lateral.
   function Frustum_Lateral_To_End (R_End, R_Other, H : Real) return Result;
   --  By summation: 1 - F(lateral to end 1) - F(lateral to end 2).
   --  Errors as for Frustum_End_To_Lateral, with names r_end and r_other.
   function Frustum_Lateral_To_Lateral (R1, R2, H : Real) return Result;

   --  Uncertain forms: one Measured for each input, in the plain order.
   function Cone_Lateral_To_Base
     (Half_Angle : Measured) return Uncertain_Result;
   function Cone_Lateral_To_Lateral
     (Half_Angle : Measured) return Uncertain_Result;
   function Frustum_End_To_Lateral
     (R_End, R_Other, H : Measured) return Uncertain_Result;
   function Frustum_Lateral_To_End
     (R_End, R_Other, H : Measured) return Uncertain_Result;
   function Frustum_Lateral_To_Lateral
     (R1, R2, H : Measured) return Uncertain_Result;
end Ricemath_Viewfactor.Generic_Real.Cones;
