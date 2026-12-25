--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use IEEE floating-point arithmetic.

generic
package Ricemath_Viewfactor.Generic_Real.Strips_2D with SPARK_Mode => Off is
   --  All lengths use one unit; results are dimensionless.
   --  Invalid_Input names the first failed check below, in argument order.
   --  No_Value means nonfinite arithmetic, or strings outside [0,1].
   --  F=(crossed-uncrossed)/(2*w1). Check finite positive lengths.
   function Crossed_Strings (Crossed, Uncrossed, W1 : Real) return Result;
   --  F=1/(hypot(1,h/w)+h/w). Check finite positive w,h.
   function Parallel_Strips (W, H : Real) return Result;
   --  F=2*v*cos(a/2)^2/((1+v)+sqrt((1-v)^2+4*v*sin(a/2)^2)).
   --  v=w2/w1. Check finite positive widths, then finite 0<angle<pi radians.
   function Strips_Common_Edge (W1, W2, Angle : Real) return Result;
   --  F=(cross-uncross)/(2*w1), cross=hypot(s+w2,h)+hypot(s-w1,h),
   --  uncross=hypot(s,h)+hypot((s+w2)-w1,h). Check finite positive w1,w2,
   --  finite signed offset s, then finite positive h.
   function Parallel_Strips_Offset (W1, W2, S, H : Real) return Result;

   --  Uncertain form: one Measured for each input, in the plain order.
   function Crossed_Strings
     (Crossed, Uncrossed, W1 : Measured) return Uncertain_Result;
   function Parallel_Strips (W, H : Measured) return Uncertain_Result;
   function Strips_Common_Edge
     (W1, W2, Angle : Measured) return Uncertain_Result;
   function Parallel_Strips_Offset
     (W1, W2, S, H : Measured) return Uncertain_Result;
end Ricemath_Viewfactor.Generic_Real.Strips_2D;
