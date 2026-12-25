--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use IEEE floating-point arithmetic.

generic
package Ricemath_Viewfactor.Generic_Real.Disk_Pairs with SPARK_Mode => Off is
   --  F = 2*R2^2/(1+R1^2+R2^2+root), Rj=rj/h.
   --  root = sqrt(1+(R1-R2)^2)*sqrt(1+(R1+R2)^2).
   --  One unit. Invalid_Input: finite r1,r2,h>0; No_Value: nonfinite.
   function Coaxial_Disks (R1, R2, H : Real) return Result;
   --  F = Disk(r1,outer,h) - Disk(r1,inner,h), zero inner omitted.
   --  One unit. Invalid_Input: finite r1,h>0, 0<=inner<outer.
   --  Checks follow the arguments. No_Value: nonfinite arithmetic.
   function Disk_To_Coaxial_Annulus
     (R1, R_Inner, R_Outer, H : Real) return Result;
   --  F = (outer^2*Disk(outer)-inner^2*Disk(inner))/(outer^2-inner^2).
   --  One unit. Invalid_Input: finite 0<=inner<outer, r2,h>0, in order.
   --  No_Value: nonfinite arithmetic.
   function Annulus_To_Coaxial_Disk
     (R_Inner, R_Outer, R2, H : Real) return Result;
   --  Same area difference with G(r)=Disk_To_Coaxial_Annulus(r).
   --  One unit. Invalid_Input: finite 0<=inner<outer, then h>0.
   --  Checks follow the arguments. No_Value: nonfinite arithmetic.
   function Annulus_To_Coaxial_Annulus
     (R1_Inner, R1_Outer, R2_Inner, R2_Outer, H : Real) return Result;

   --  Uncertain forms: one Measured for each input, in the plain order.
   function Coaxial_Disks (R1, R2, H : Measured) return Uncertain_Result;
   function Disk_To_Coaxial_Annulus
     (R1, R_Inner, R_Outer, H : Measured) return Uncertain_Result;
   function Annulus_To_Coaxial_Disk
     (R_Inner, R_Outer, R2, H : Measured) return Uncertain_Result;
   function Annulus_To_Coaxial_Annulus
     (R1_Inner, R1_Outer, R2_Inner, R2_Outer, H : Measured)
      return Uncertain_Result;
end Ricemath_Viewfactor.Generic_Real.Disk_Pairs;
