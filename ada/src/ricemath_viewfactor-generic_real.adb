--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because this unit handles IEEE floating-point values.
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Viewfactor.Generic_Real
  with SPARK_Mode => Off
is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   Overflow_Text : constant String :=
     "a ratio of the inputs is outside the range of the float type";
   function Is_Finite (Value : Real) return Boolean
   is (Value = Value and then abs Value <= Max);
   function Ok (Value : Real) return Result
   is (Success, 0, 0, Value);
   function Invalid (Name, Reason : String) return Result
   is (Invalid_Input,
       Name'Length,
       Reason'Length,
       (Invalid_Input, Name'Length, Reason'Length, Reason, Name));
   function Finite_Value (Value : Real) return Result
   is (if Is_Finite (Value)
       then Ok (Value)
       else
         (No_Value,
          0,
          Overflow_Text'Length,
          (No_Value, 0, Overflow_Text'Length, Overflow_Text)));
   function Require (Valid : Boolean; Name, Reason : String) return Result
   is (if Valid then Ok (Zero) else Invalid (Name, Reason));
   function "and" (Left, Right : Result) return Result
   is (if Left.Kind /= Success then Left else Right);
   function Check_Finite (Name : String; Value : Real) return Result
   is (Require (Is_Finite (Value), Name, "must be finite"));
   function Check_Non_Negative (Name : String; Value : Real) return Result
   is (Check_Finite (Name, Value)
       and Require (Value >= Zero, Name, "must be at least 0"));
   function Check_Positive (Name : String; Value : Real) return Result
   is (Check_Non_Negative (Name, Value)
       and Require (Value > Zero, Name, "must be greater than 0"));
   function Check_Annulus
     (Inner, Outer           : Real;
      Inner_Name, Outer_Name : String;
      Positive_Inner         : Boolean := False) return Result
   is ((if Positive_Inner
        then Check_Positive (Inner_Name, Inner)
        else Check_Non_Negative (Inner_Name, Inner))
       and Check_Positive (Outer_Name, Outer)
       and Require
             (Outer > Inner,
              Outer_Name,
              "must be greater than " & Inner_Name));
   function Hypot (X, Y : Real) return Real is
      Hi : constant Real := Real'Max (abs X, abs Y);
      Lo : constant Real := Real'Min (abs X, abs Y);
   begin
      if Hi = Zero then
         return Zero;
      elsif not Is_Finite (Hi) then
         return Hi;
      end if;
      return Hi * Fn.Sqrt (One + (Lo / Hi) * (Lo / Hi));
   end Hypot;
end Ricemath_Viewfactor.Generic_Real;
