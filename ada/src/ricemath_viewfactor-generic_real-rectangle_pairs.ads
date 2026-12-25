--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off for floating-point arithmetic.

generic
package Ricemath_Viewfactor.Generic_Real.Rectangle_Pairs with SPARK_Mode => Off
is
   --  F=2/(pi*X*Y)*(log1p(X*X*Y*Y/(1+X*X+Y*Y))/2+X*dX+Y*dY),
   --  X=a/c, Y=b/c, dX=sqrt(1+Y*Y)*atan(X/sqrt(1+Y*Y))-atan(X).
   --  One unit; dimensionless F. Invalid_Input: finite a,b,c>0, in order.
   --  No_Value: nonfinite arithmetic.
   function Parallel_Rectangles (A, B, C : Real) return Result;
   --  F=(J+L/4)/(pi*X), X=w/l, Y=h/l, R=hypot(X,Y),
   --  J=X*atan(1/X)+Y*atan(1/Y)-R*atan(1/R),
   --  L=log((1+X*X)*(1+Y*Y)/(1+X*X+Y*Y))
   --  +X*X*log(X*X*(1+X*X+Y*Y)/((1+X*X)*R*R)) + swapped term.
   --  One unit; dimensionless F. Invalid_Input: finite w,h,l>0, in order.
   --  No_Value: nonfinite arithmetic.
   function Perpendicular_Rectangles (W, H, L : Real) return Result;

   --  Uncertain forms: one Measured for each input, in the plain order.
   function Parallel_Rectangles (A, B, C : Measured) return Uncertain_Result;
   function Perpendicular_Rectangles
     (W, H, L : Measured) return Uncertain_Result;
end Ricemath_Viewfactor.Generic_Real.Rectangle_Pairs;
