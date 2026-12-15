--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use floating-point arithmetic.

generic
package Ricemath_Viewfactor.Generic_Real.Rectangle_Pairs with SPARK_Mode => Off
is
   --  F=2/(pi*X*Y)*(log1p(X^2*Y^2/(1+X^2+Y^2))/2+X*dX+Y*dY),
   --  X=a/c, Y=b/c, dX=sqrt(1+Y^2)*atan(X/sqrt(1+Y^2))-atan(X).
   --  One length unit; dimensionless result. Invalid_Input: finite a,b,c>0,
   --  checked in that order. No_Value: nonfinite arithmetic.
   function Parallel_Rectangles (A, B, C : Real) return Result;
   --  F=(J+L/4)/(pi*X), X=w/l, Y=h/l, R=hypot(X,Y).
   --  J=X*atan(1/X)+Y*atan(1/Y)-R*atan(1/R),
   --  L=log(A)+X^2*log(B)+Y^2*log(C),
   --  A=(1+X^2)*(1+Y^2)/(1+X^2+Y^2),
   --  B=X^2*(1+X^2+Y^2)/((1+X^2)*R^2),
   --  C=Y^2*(1+X^2+Y^2)/((1+Y^2)*R^2).
   --  One length unit; dimensionless result. Invalid_Input: finite w,h,l>0,
   --  checked in that order. No_Value: nonfinite arithmetic.
   function Perpendicular_Rectangles (W, H, L : Real) return Result;
end Ricemath_Viewfactor.Generic_Real.Rectangle_Pairs;
