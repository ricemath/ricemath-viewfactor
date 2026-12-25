--  Copyright (c) 2026 Kevin J. Rice
--  The closed right circular cylinder: the view factors between its two
--  ends and its side. Port of the first four functions of
--  src/cylinder_enclosure.rs. SPARK is off because this unit handles
--  IEEE floating-point values.

generic
package Ricemath_Viewfactor.Generic_Real.Cylinder_Enclosure is
   pragma SPARK_Mode (Off);

   --  Radius R and height H: finite and greater than 0, checked in that
   --  order (Invalid_Input, names "r" and "h"). Both use one length unit;
   --  only their ratio counts. Each result is a dimensionless view factor.
   --  No_Value when a step is not finite.
   --  With x = r / h and tr = 2 x: s = sqrt (1 + tr * tr) and
   --  den = (1 + 2 x x) + s.

   function Cylinder_End_To_End (R, H : Real) return Result;
   --  F = 2 x x / den.

   function Cylinder_End_To_Side (R, H : Real) return Result;
   --  F = (1 + s) / den.

   function Cylinder_Side_To_End (R, H : Real) return Result;
   --  F = (x * 0.5) * ((1 + s) / den).

   function Cylinder_Side_To_Self (R, H : Real) return Result;
   --  delta = 1 / (s + 2 x); F = ((1 + x) + delta * (1 - x)) / den.

   --  Equal-length coaxial cylinders (r_inner, r_outer, l). Invalid_Input:
   --  finite r_inner, r_outer, l > 0 in order, then r_outer > r_inner.
   --  No_Value: a nonfinite step. With r = r_outer/r_inner, l = l/r_inner,
   --  F21 is the outer-to-inner factor and F22 the outer-to-self factor.
   function Coaxial_Cylinders_Outer_To_Inner
     (R_Inner, R_Outer, L : Real) return Result;
   --  F = r * F21.
   function Coaxial_Cylinders_Inner_To_Outer
     (R_Inner, R_Outer, L : Real) return Result;
   --  F = F22.
   function Coaxial_Cylinders_Outer_To_Self
     (R_Inner, R_Outer, L : Real) return Result;
   --  F = (1 - F21 - F22) / 2.
   function Coaxial_Cylinders_Outer_To_End
     (R_Inner, R_Outer, L : Real) return Result;

   --  Uncertain forms: one Measured for each input, in the plain order.
   function Cylinder_End_To_End (R, H : Measured) return Uncertain_Result;
   function Cylinder_End_To_Side (R, H : Measured) return Uncertain_Result;
   function Cylinder_Side_To_End (R, H : Measured) return Uncertain_Result;
   function Cylinder_Side_To_Self (R, H : Measured) return Uncertain_Result;
   function Coaxial_Cylinders_Outer_To_Inner
     (R_Inner, R_Outer, L : Measured) return Uncertain_Result;
   function Coaxial_Cylinders_Inner_To_Outer
     (R_Inner, R_Outer, L : Measured) return Uncertain_Result;
   function Coaxial_Cylinders_Outer_To_Self
     (R_Inner, R_Outer, L : Measured) return Uncertain_Result;
   function Coaxial_Cylinders_Outer_To_End
     (R_Inner, R_Outer, L : Measured) return Uncertain_Result;
end Ricemath_Viewfactor.Generic_Real.Cylinder_Enclosure;
