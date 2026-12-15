--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use IEEE floating-point arithmetic.

generic
package Ricemath_Viewfactor.Generic_Real.Sphere_Views with SPARK_Mode => Off is
   type Point is array (1 .. 3) of Real;
   --  F=x*x/(s*(1+s))/2, x=r/h, s=sqrt(1+x*x). One length unit.
   --  Invalid_Input: finite r,h>0 in order; No_Value: nonfinite arithmetic.
   function Sphere_To_Coaxial_Disk (R, H : Real) return Result;
   --  F=atan(x*y/sqrt((1+x*x)+y*y))/(4*pi), x=a/h,y=b/h.
   --  One unit. Invalid_Input: finite a,b,h>0 in order; No_Value: nonfinite.
   function Sphere_To_Rectangle_Corner (A, B, H : Real) return Result;
   --  F=(r_inner/r_outer)^2. Radii share one unit.
   --  Invalid_Input: finite radii>0, then outer>inner. No_Value: nonfinite.
   function Concentric_Spheres (R_Inner, R_Outer : Real) return Result;
   --  F=C11-C01-C10+C00, C=atan(x*y/sqrt((1+x*x)+y*y))/(4*pi).
   --  x,y are bounds/h. One unit. Invalid_Input: finite ordered x, then y,
   --  then finite h>0; No_Value: nonfinite corners or final arithmetic.
   function Sphere_To_Parallel_Rectangle_Offset
     (X0, X1, Y0, Y1, H : Real) return Result;
   --  F=h*((outer-inner)/scale)*(ro+ri)/(2*si*so*(si+so)).
   --  scale=max(h,outer), ri,ro,h scaled; si,so=hypot(h,ri/ro). One unit.
   --  Invalid_Input: finite inner>=0,outer>0,outer>inner,h>0 in order.
   --  No_Value: nonfinite arithmetic.
   function Sphere_To_Coaxial_Annulus
     (R_Inner, R_Outer, H : Real) return Result;
   --  F=atan2(abs(a dot (b cross c)),D)/(2*pi),
   --  D=((na*nb*nc+ab*nc)+ac*nb)+bc*na.
   --  Vertices in one unit, each scaled by max abs; norms use nested hypot.
   --  Invalid_Input: nonfinite p0,p1,p2, or p0 for zero triple product.
   --  No_Value: nonfinite arithmetic. All factors are dimensionless.
   function Sphere_To_Triangle (P0, P1, P2 : Point) return Result;
end Ricemath_Viewfactor.Generic_Real.Sphere_Views;
