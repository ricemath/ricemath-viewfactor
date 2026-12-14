--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Viewfactor.Generic_Real;

--  SPARK is off because this instance handles IEEE floating-point values.

package Ricemath_Viewfactor.Double is new
  Ricemath_Viewfactor.Generic_Real (Long_Float)with SPARK_Mode => Off;
