--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these helpers use floating-point arithmetic.
generic
package Ricemath_Viewfactor.Generic_Real.Stable_Math
  with SPARK_Mode => Off
is
   function Log_1p (X : Real) return Real;
   function Exp_M1 (X : Real) return Real;
end Ricemath_Viewfactor.Generic_Real.Stable_Math;
