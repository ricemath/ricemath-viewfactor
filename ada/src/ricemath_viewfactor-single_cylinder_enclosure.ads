--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because this unit handles IEEE floating-point values.
pragma SPARK_Mode (Off);

with Ricemath_Viewfactor.Single;
with Ricemath_Viewfactor.Generic_Real.Cylinder_Enclosure;

package Ricemath_Viewfactor.Single_Cylinder_Enclosure is new
  Ricemath_Viewfactor.Single.Cylinder_Enclosure;
