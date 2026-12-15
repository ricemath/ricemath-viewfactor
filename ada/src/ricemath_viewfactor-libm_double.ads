--  Copyright (c) 2026 Kevin J. Rice
--  Ports of libm 0.2.16 functions (double precision). Origin: FreeBSD
--  msun, Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
--  Permission to use, copy, modify, and distribute this software is freely
--  granted, provided that this notice is preserved.

--  SPARK is off because this unit handles IEEE floating-point values.

package Ricemath_Viewfactor.Libm_Double
  with SPARK_Mode => Off
is
   function Log (X : Long_Float) return Long_Float;
   --  The natural logarithm; the bits of libm::log.
end Ricemath_Viewfactor.Libm_Double;
