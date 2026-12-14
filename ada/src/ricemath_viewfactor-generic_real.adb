--  Copyright (c) 2026 Kevin J. Rice
with Ada.Unchecked_Conversion;
with Interfaces;

--  SPARK is off because NaN requires an IEEE representation conversion.
package body Ricemath_Viewfactor.Generic_Real with SPARK_Mode => Off is
   function Quiet_Nan return Real is
      function To_Single is new Ada.Unchecked_Conversion
        (Interfaces.Unsigned_32, Float);
      function To_Double is new Ada.Unchecked_Conversion
        (Interfaces.Unsigned_64, Long_Float);
   begin
      if Real'Machine_Mantissa = 24 then
         return Real (To_Single (16#7FC0_0000#));
      else
         return Real (To_Double (16#7FF8_0000_0000_0000#));
      end if;
   end Quiet_Nan;

   Nan : constant Real := Quiet_Nan;

   function Is_Nan (Value : Real) return Boolean is (Value /= Value);
end Ricemath_Viewfactor.Generic_Real;
