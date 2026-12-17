--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because this instance uses floating-point arithmetic.
pragma SPARK_Mode (Off);
with Ricemath_Viewfactor.Single;
with Ricemath_Viewfactor.Generic_Real.Element_Views;

package Ricemath_Viewfactor.Single_Element_Views is new
  Ricemath_Viewfactor.Single.Element_Views;
