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

   --  Numbers with an uncertainty. A plain call does not use these types.
   --  The overloads take one Measured for each input, in the plain order.
   Max_Inputs : constant := 8;
   type Gradient_Array is array (1 .. Max_Inputs) of Real;
   type Measured is record
      Value   : Real;
      Std_Dev : Real;
   end record;
   type Note_Kind is (No_Note, Near_Limit, Unavailable);
   --  Note_Text is the input name for Near_Limit, the reason for Unavailable.
   type Uncertain_Result
     (Kind          : Status_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural;
      Note_Length   : Natural)
   is record
      case Kind is
         when Success =>
            Value     : Real;
            Std_Dev   : Real;
            Count     : Natural;
            Gradient  : Gradient_Array;
            Note      : Note_Kind;
            Note_Text : String (1 .. Note_Length);

         when Invalid_Input | No_Value =>
            Failure : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   --  Raised by Value for a failed call or an unavailable output.
   Uncertain_Error : exception;
   function Image (Item : Uncertain_Result) return String;
   function Value (Item : Uncertain_Result) return Real;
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
   function Uncertain_Failure (Item : Result) return Uncertain_Result;
   --  Index of the first bad std_dev (negative, infinite or NaN), or 0.
   function Bad_Std_Dev (U : Gradient_Array; Count : Natural) return Natural;
   function Std_Dev_Failure (Index : Positive) return Uncertain_Result;
   --  True when value +/- 2 std_dev leaves the range. An open end is excluded.
   function Leaves
     (M : Measured; Lo, Hi : Real; Lo_Open, Hi_Open : Boolean) return Boolean;
   function Make_Uncertain
     (Value     : Real;
      Count     : Natural;
      G, U      : Gradient_Array;
      Near_Name : String) return Uncertain_Result;
   function To_Single is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
   function To_Double is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   Nan        : constant Real :=
     (if Real'Machine_Mantissa = 24
      then Real (To_Single (16#7FC0_0000#))
      else Real (To_Double (16#7FF8_0000_0000_0000#)));
end Ricemath_Viewfactor.Generic_Real;
