--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use IEEE floating-point arithmetic.

generic
package Ricemath_Viewfactor.Generic_Real.Tubes_2D with SPARK_Mode => Off is
   --  Lengths use one unit; results are dimensionless.
   --  Invalid_Input names the first failed check below, in argument order.
   --  No_Value means nonfinite arithmetic or coincident scaled endpoints.
   --  F=(atan2(1,q)-1/(x+q))/pi, x=d/(2*r), q=sqrt((x-1)*(x+1)).
   --  Check finite positive r,d, then d>=2*r. Touching is valid.
   function Parallel_Cylinders (R, D : Real) return Result;
   --  F=r_inner/r_outer. Check finite positive radii, then outer>inner.
   function Concentric_Cylinders (R_Inner, R_Outer : Real) return Result;
   --  F=x*x/(1+q)+x*atan2(q,x), x=d/s, q=sqrt((1-x)*(1+x)).
   --  Check finite positive diameter d,pitch s, then s>=d.
   function Plane_To_Tube_Row (D, S : Real) return Result;
   --  F=(r/c)*atan2(dp,1+p1*p2)/dp; pi=bi/c, dp=p2-p1.
   --  Check finite r>0,b1,b2, then b2>b1, finite c>0, then c>r.
   function Strip_To_Cylinder (R, B1, B2, C : Real) return Result;
   --  F=(lc-lo)/(4*pi*r1); s=r1+r2,w=r2-r1,ds=sqrt((d-s)*(d+s)),
   --  dw=sqrt((d-w)*(d+w)),phi=atan2(w,dw),
   --  lc=2*ds+s*(pi+2*atan2(s,ds)),
   --  lo=(2*dw+r1*(pi-2*phi))+r2*(pi+2*phi).
   --  Check finite positive r1,r2,d, then d>=r1+r2. Touching is valid.
   function Parallel_Cylinders_Unequal (R1, R2, D : Real) return Result;

   --  Uncertain forms: one Measured for each input, in the plain order.
   --  Value has the bits of the plain result. Gradient is in input order.
   function Parallel_Cylinders (R, D : Measured) return Uncertain_Result;
   function Concentric_Cylinders
     (R_Inner, R_Outer : Measured) return Uncertain_Result;
   function Plane_To_Tube_Row (D, S : Measured) return Uncertain_Result;
   function Strip_To_Cylinder
     (R, B1, B2, C : Measured) return Uncertain_Result;
   function Parallel_Cylinders_Unequal
     (R1, R2, D : Measured) return Uncertain_Result;
end Ricemath_Viewfactor.Generic_Real.Tubes_2D;
