--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use IEEE floating-point arithmetic.

generic
package Ricemath_Viewfactor.Generic_Real.Disk_Pairs with SPARK_Mode => Off is
   --  F = 2*R2^2/(1+R1^2+R2^2+root), Rj=rj/h.
   --  root = sqrt(1+(R1-R2)^2)*sqrt(1+(R1+R2)^2).
   --  Lengths share one unit. Invalid_Input checks r1,r2,h > 0 in order;
   --  all must be finite. No_Value means nonfinite arithmetic.
   function Coaxial_Disks (R1, R2, H : Real) return Result
   is (Check_Positive ("r1", R1));
   --  F = Disk(r1,outer,h) - Disk(r1,inner,h), zero inner omitted.
   --  One length unit. Invalid_Input checks finite r1>0, inner>=0,
   --  outer>inner and >0, h>0 in order. No_Value: nonfinite arithmetic.
   function Disk_To_Coaxial_Annulus
     (R1, R_Inner, R_Outer, H : Real) return Result;
   --  F = (outer^2*Disk(outer)-inner^2*Disk(inner))/(outer^2-inner^2).
   --  One length unit. Invalid_Input checks finite inner>=0, outer>inner
   --  and >0, r2>0, h>0 in order. No_Value: nonfinite arithmetic.
   function Annulus_To_Coaxial_Disk
     (R_Inner, R_Outer, R2, H : Real) return Result;
   --  Same area difference with G(r)=Disk_To_Coaxial_Annulus(r).
   --  One length unit. Invalid_Input checks source then target radii
   --  (finite 0<=inner<outer), then finite h>0. No_Value: nonfinite
   --  arithmetic.
   function Annulus_To_Coaxial_Annulus
     (R1_Inner, R1_Outer, R2_Inner, R2_Outer, H : Real) return Result;
end Ricemath_Viewfactor.Generic_Real.Disk_Pairs;
