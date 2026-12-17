--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because this instance uses floating-point arithmetic.
pragma SPARK_Mode (Off);
with Ricemath_Viewfactor.Single;
with Ricemath_Viewfactor.Generic_Real.Disk_Pairs;

package Ricemath_Viewfactor.Single_Disk_Pairs is new
  Ricemath_Viewfactor.Single.Disk_Pairs;
