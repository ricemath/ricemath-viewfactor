--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because this instance handles IEEE floating-point values.
pragma SPARK_Mode (Off);

with Ricemath_Viewfactor.Generic_Real;

package Ricemath_Viewfactor.Double is new
  Ricemath_Viewfactor.Generic_Real (Long_Float);
