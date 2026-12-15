--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these helpers use floating-point arithmetic.
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Viewfactor.Generic_Real.Stable_Math
  with SPARK_Mode => Off
is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Log_1p (X : Real) return Real is
      U : constant Real := One + X;
   begin
      if U = One then
         return X;
      elsif not Is_Finite (X) then
         return X;
      elsif U <= Zero then
         return Nan;
      end if;
      --  Correct the rounding of 1+x before taking the logarithm.
      return Fn.Log (U) * (X / (U - One));
   end Log_1p;
   function Exp_M1 (X : Real) return Real is
      Term, Total : Real := X;
   begin
      if abs X <= Half then
         --  Taylor terms are small here; 24 terms suffice for both types.
         for K in 2 .. 24 loop
            Term := Term * X / Real (K);
            Total := Total + Term;
         end loop;
         return Total;
      elsif X < -Real (Real'Machine_Emax) then
         return -One;
      elsif not Is_Finite (X) then
         return Nan;
      end if;
      return Fn.Exp (X) - One;
   end Exp_M1;
end Ricemath_Viewfactor.Generic_Real.Stable_Math;
