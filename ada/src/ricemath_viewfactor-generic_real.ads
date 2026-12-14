--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because this unit handles IEEE floating-point values.
generic
   type Real is digits <>;
package Ricemath_Viewfactor.Generic_Real with SPARK_Mode => Off is
   Zero : constant Real := 0.0;
   One : constant Real := 1.0;
   Two : constant Real := 2.0;
   Half : constant Real := 0.5;
   Pi_64 : constant Long_Float := 16#1.921FB54442D18#E+0 * 2.0;
   Pi : constant Real := Real (Pi_64);
   Epsilon : constant Real := 2.0 ** (1 - Real'Machine_Mantissa);
   Max : constant Real := Real'Last;
   Min_Positive : constant Real := 2.0 ** (Real'Machine_Emin - 1);
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;

   function Quiet_Nan return Real;
   Nan : constant Real;
   function Is_Nan (Value : Real) return Boolean;

   type Rect is record
      X0, X1, Y0, Y1 : Real;
   end record;

   type Result
     (Kind : Status_Kind := Success;
      Name_Length : Natural := 0;
      Reason_Length : Natural := 0)
   is record
      case Kind is
         when Success =>
            Value : Real;
         when Invalid_Input | No_Value =>
            Failure : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
end Ricemath_Viewfactor.Generic_Real;
