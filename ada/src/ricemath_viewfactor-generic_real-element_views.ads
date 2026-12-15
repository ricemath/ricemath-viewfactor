--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use IEEE floating-point arithmetic.

generic
package Ricemath_Viewfactor.Generic_Real.Element_Views with SPARK_Mode => Off
is
   --  F = (X/sx*atan(Y/sx)+Y/sy*atan(X/sy))/(2*pi).
   --  X=a/c, Y=b/c; sx=hypot(1,X), sy=s=hypot(1,Y), u=Y^2/(1+s).
   --  One length unit. Invalid_Input checks finite a,b,c>0 in order.
   --  No_Value means nonfinite arithmetic.
   function Element_To_Parallel_Rectangle (A, B, C : Real) return Result;
   --  F = (atan(X*u/(s+X^2))+atan(X/s)*(u/s))/(2*pi).
   --  X=a/c, Y=b/c; sx=hypot(1,X), sy=s=hypot(1,Y), u=Y^2/(1+s).
   --  One length unit. Invalid_Input checks finite a,b,c>0 in order.
   --  No_Value means nonfinite arithmetic.
   function Element_To_Perpendicular_Rectangle (A, B, C : Real) return Result;
   --  F = t/(1+t), t=(r/h)^2. Lengths share one unit.
   --  Invalid_Input: finite r,h>0 in order. No_Value: nonfinite arithmetic.
   function Element_To_Coaxial_Disk (R, H : Real) return Result;
   --  F = (r/d)^2. Lengths share one unit. Invalid_Input checks
   --  finite r>0, finite d>0, d>r in order. No_Value: nonfinite arithmetic.
   function Element_To_Sphere (R, D : Real) return Result;
   --  F = C(x1,y1)-C(x0,y1)-C(x1,y0)+C(x0,y0), signed corners.
   --  One length unit. Invalid_Input checks finite arguments in order,
   --  x1>x0, y1>y0, c>0. No_Value: nonfinite corner arithmetic.
   function Element_To_Parallel_Rectangle_Offset
     (X0, X1, Y0, Y1, C : Real) return Result;
   --  F = C(x1,y1)-C(x0,y1)-C(x1,y0)+C(x0,y0), signed corners.
   --  One length unit. Invalid_Input checks finite arguments in order,
   --  d>0, y1>y0, z0>=0, z1>z0. No_Value: nonfinite corner arithmetic.
   function Element_To_Perpendicular_Rectangle_Offset
     (D, Y0, Y1, Z0, Z1 : Real) return Result;
   --  F = (1-a/s)/2, rationalized for a>=0; lengths scaled by max.
   --  a=h^2+e^2-r^2, s=hypot(h,r-e)*hypot(h,r+e). One length unit.
   --  Invalid_Input: finite r>0,h>0,e>=0 in order. No_Value: nonfinite
   --  result.
   function Element_To_Parallel_Disk_Offset (R, H, E : Real) return Result;
   --  F = rationalized difference of offset disks (outer minus inner).
   --  If ai>=0>=ao: gap/(2*(si+so))*(1-ai*ao/(si*so)+4*h^2*q/(si*so));
   --  else 2*h^2*(gap/si)*(ai*q+ri^2*ao)/(ai*so+ao*si)/so.
   --  Normalize lengths by max(outer,h,e); gap=(outer-inner)*(ro+ri)/scale.
   --  One length unit. Invalid_Input checks finite inner>0, outer>inner
   --  and >0, h>0, e>=0 in order. No_Value: nonfinite arithmetic.
   function Element_To_Parallel_Annulus_Offset
     (R_Inner, R_Outer, H, E : Real) return Result;
end Ricemath_Viewfactor.Generic_Real.Element_Views;
