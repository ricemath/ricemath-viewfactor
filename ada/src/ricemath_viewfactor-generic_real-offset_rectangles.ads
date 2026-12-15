--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use floating-point arithmetic.

generic
package Ricemath_Viewfactor.Generic_Real.Offset_Rectangles with
    SPARK_Mode => Off
is
   --  F=sum((-1)^(i+j+k+m)*g(u_k-x_i,v_m-y_j))/(2*pi*A1),
   --  after division by z. g=x*hy*atan(x/hy)+y*hx*atan(y/hx)
   --  -log1p(x^2+y^2)/2, hy=hypot(y,1), hx=hypot(x,1).
   --  One length unit; dimensionless result. Invalid_Input: r1 then r2
   --  (finite coordinates, ordered bounds), then finite z>0.
   --  No_Value: nonfinite arithmetic. The 16 terms can cancel.
   function Parallel_Rectangles_Offset (R1, R2 : Rect; Z : Real) return Result;
   --  F=sum((-1)^(i+j+k+m)*H(x_i,z_k,v_m-y_j))/(2*pi*A1),
   --  H=(d^2-r^2)*log(r^2+d^2)/4+r*d*atan(d/r), r=hypot(x,z).
   --  H(0,0,0)=0; the angle term is zero at r=0. Scale by largest extent.
   --  r1 lies in z=0; r2 lies in x=0, with its X fields denoting z.
   --  One length unit; dimensionless result. Invalid_Input: r1 then r2
   --  (finite coordinates, ordered bounds), then r1.X0>=0, r2.X0>=0.
   --  No_Value: nonfinite arithmetic, including area underflow.
   function Perpendicular_Rectangles_Offset (R1, R2 : Rect) return Result;
end Ricemath_Viewfactor.Generic_Real.Offset_Rectangles;
