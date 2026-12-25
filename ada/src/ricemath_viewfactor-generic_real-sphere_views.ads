--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use IEEE floating-point arithmetic.

generic
package Ricemath_Viewfactor.Generic_Real.Sphere_Views with SPARK_Mode => Off is
   --  One length unit; dimensionless results. Checks require finite inputs
   --  in order (Invalid_Input); No_Value means nonfinite arithmetic.
   type Point is array (1 .. 3) of Real;
   --  F=x*x/(s*(1+s))/2, x=r/h, s=sqrt(1+x*x). Check finite r,h>0.
   function Sphere_To_Coaxial_Disk (R, H : Real) return Result;
   --  F=atan(x*y/sqrt((1+x*x)+y*y))/(4*pi); x=a/h,y=b/h; a,b,h>0.
   function Sphere_To_Rectangle_Corner (A, B, H : Real) return Result;
   --  F=(r_inner/r_outer)^2. Check finite radii>0, then outer>inner.
   function Concentric_Spheres (R_Inner, R_Outer : Real) return Result;
   --  F=C11-C01-C10+C00, C=atan(x*y/sqrt((1+x*x)+y*y))/(4*pi).
   --  x,y=bounds/h. Check finite ordered x, then y, then finite h>0.
   function Sphere_To_Parallel_Rectangle_Offset
     (X0, X1, Y0, Y1, H : Real) return Result;
   --  F=h*((outer-inner)/scale)*(ro+ri)/(2*si*so*(si+so)).
   --  scale=max(h,outer); ri,ro,h scaled; si=hypot(h,ri), so=hypot(h,ro).
   --  Check finite inner>=0,outer>0,outer>inner,h>0.
   function Sphere_To_Coaxial_Annulus
     (R_Inner, R_Outer, H : Real) return Result;
   --  F=atan2(abs(a dot (b cross c)),D)/(2*pi),
   --  D=((na*nb*nc+ab*nc)+ac*nb)+bc*na; norms use nested hypot.
   --  Scale each vertex by max abs. Check finite p0,p1,p2; zero triple is p0.
   function Sphere_To_Triangle (P0, P1, P2 : Point) return Result;

   --  Uncertain form: one Measured for each input, in the plain order.
   function Concentric_Spheres
     (R_Inner, R_Outer : Measured) return Uncertain_Result;
   function Sphere_To_Coaxial_Disk (R, H : Measured) return Uncertain_Result;
   function Sphere_To_Rectangle_Corner
     (A, B, H : Measured) return Uncertain_Result;
   function Sphere_To_Parallel_Rectangle_Offset
     (X0, X1, Y0, Y1, H : Measured) return Uncertain_Result;
   function Sphere_To_Coaxial_Annulus
     (R_Inner, R_Outer, H : Measured) return Uncertain_Result;
end Ricemath_Viewfactor.Generic_Real.Sphere_Views;
