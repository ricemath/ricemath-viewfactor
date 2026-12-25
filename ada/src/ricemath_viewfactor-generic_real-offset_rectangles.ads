--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off for floating-point arithmetic.

generic
package Ricemath_Viewfactor.Generic_Real.Offset_Rectangles with
    SPARK_Mode => Off
is
   --  F=sum((-1)^(i+j+k+m)*g)/(2*pi*A1), after division by z.
   --  g=x*hy*atan(x/hy)+y*hx*atan(y/hx)-log1p(x*x+y*y)/2;
   --  hy=hypot(y,1), hx=hypot(x,1). One length unit; dimensionless F.
   --  Invalid_Input: finite ordered r1,r2, finite z>0; No_Value: nonfinite.
   function Parallel_Rectangles_Offset (R1, R2 : Rect; Z : Real) return Result;
   --  Same sum with H=(d*d-r*r)*log(r*r+d*d)/4+r*d*atan(d/r),
   --  r=hypot(x,z); H(0,0,0)=0, angle=0 at r=0. Scale by max extent.
   --  r1 in z=0; r2 in x=0, X denotes z. One unit; dimensionless F.
   --  Invalid_Input: finite ordered r1,r2, then X0>=0; No_Value: nonfinite.
   function Perpendicular_Rectangles_Offset (R1, R2 : Rect) return Result;

   --  Uncertain form: one Measured for each coordinate of both rectangles,
   --  in the order r1.x0, r1.x1, r1.y0, r1.y1, r2.x0, r2.x1, r2.y0, r2.y1, z.
   type Measured_Rect is record
      X0, X1, Y0, Y1 : Measured;
   end record;
   function Parallel_Rectangles_Offset
     (R1, R2 : Measured_Rect; Z : Measured) return Uncertain_Result;
   --  Eight Measured values: r1.x0, r1.x1, r1.y0, r1.y1, r2.x0, r2.x1, r2.y0,
   --  r2.y1. At a corner with x = z = 0 the derivative is the one-sided one.
   function Perpendicular_Rectangles_Offset
     (R1, R2 : Measured_Rect) return Uncertain_Result;
end Ricemath_Viewfactor.Generic_Real.Offset_Rectangles;
