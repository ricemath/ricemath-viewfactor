--  Copyright (c) 2026 Kevin J. Rice
with Ada.Unchecked_Conversion;
with Interfaces;
with Ada.Numerics.Generic_Elementary_Functions;

--  SPARK is off because this unit handles IEEE floating-point values.

generic
   type Real is digits <>;
package Ricemath_Viewfactor.Generic_Real with SPARK_Mode => Off is
   pragma Elaborate_Body;

   Zero            : constant Real := 0.0;
   One             : constant Real := 1.0;
   Two             : constant Real := 2.0;
   Half            : constant Real := 0.5;
   Pi_64           : constant Long_Float := 16#1.921FB54442D18#E+0 * 2.0;
   Pi              : constant Real := Real (Pi_64);
   Epsilon         : constant Real := 2.0**(1 - Real'Machine_Mantissa);
   Max             : constant Real := Real'Last;
   Min_Positive    : constant Real := 2.0**(Real'Machine_Emin - 1);
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;

   Nan : constant Real;
   function Is_Nan (Value : Real) return Boolean
   is (Value /= Value);

   type Rect is record
      X0, X1, Y0, Y1 : Real;
   end record;

   type Result
     (Kind          : Status_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      case Kind is
         when Success =>
            Value : Real;

         when Invalid_Input | No_Value =>
            Failure : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
private
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   Quarter_64 : constant Long_Float := 0.25;
   Quarter    : constant Real := Real (Quarter_64);
   function Log_1p (X : Real) return Real;
   function Exp_M1 (X : Real) return Real;
   function Is_Finite (Value : Real) return Boolean;
   function Ok (Value : Real) return Result;
   function Invalid (Name, Reason : String) return Result;
   function Finite_Value (Value : Real) return Result;
   function Check_Finite (Name : String; Value : Real) return Result;
   function Check_Non_Negative (Name : String; Value : Real) return Result;
   function Check_Positive (Name : String; Value : Real) return Result;
   function Require (Valid : Boolean; Name, Reason : String) return Result;
   function "and" (Left, Right : Result) return Result;
   function Check_Annulus
     (Inner, Outer           : Real;
      Inner_Name, Outer_Name : String;
      Positive_Inner         : Boolean := False) return Result;
   function Hypot (X, Y : Real) return Real;
   function To_Single is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
   function To_Double is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   Nan        : constant Real :=
     (if Real'Machine_Mantissa = 24
      then Real (To_Single (16#7FC0_0000#))
      else Real (To_Double (16#7FF8_0000_0000_0000#)));
end Ricemath_Viewfactor.Generic_Real;
