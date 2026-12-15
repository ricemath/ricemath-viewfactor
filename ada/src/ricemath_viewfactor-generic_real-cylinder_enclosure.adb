--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because this unit handles IEEE floating-point values.

with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Viewfactor.Generic_Real.Cylinder_Enclosure
  with SPARK_Mode => Off
is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Overflow_Text : constant String :=
     "a ratio of the inputs is outside the range of the float type";

   function Is_Finite (Value : Real) return Boolean
   is (Value = Value and then abs Value <= Max);

   function Ok (Value : Real) return Result
   is (Kind => Success, Name_Length => 0, Reason_Length => 0, Value => Value);

   function Invalid (Name, Reason : String) return Result
   is (Kind          => Invalid_Input,
       Name_Length   => Name'Length,
       Reason_Length => Reason'Length,
       Failure       =>
         (Kind          => Invalid_Input,
          Name_Length   => Name'Length,
          Reason_Length => Reason'Length,
          Reason        => Reason,
          Name          => Name));

   function Finite_Value (Value : Real) return Result
   is (if Is_Finite (Value)
       then Ok (Value)
       else
         (Kind          => No_Value,
          Name_Length   => 0,
          Reason_Length => Overflow_Text'Length,
          Failure       =>
            (Kind          => No_Value,
             Name_Length   => 0,
             Reason_Length => Overflow_Text'Length,
             Reason        => Overflow_Text)));

   function Check_Positive (Name : String; Value : Real) return Result
   is (if not Is_Finite (Value)
       then Invalid (Name, "must be finite")
       elsif Value < Zero
       then Invalid (Name, "must be at least 0")
       elsif not (Value > Zero)
       then Invalid (Name, "must be greater than 0")
       else Ok (Zero));
   --  Finite, then at least 0, then greater than 0 (src/error.rs).

   function Validate (R, H : Real) return Result;
   --  Radius first, then height.
   procedure Terms (R, H : Real; X, S, Den : out Real);
   --  x = r / h, s = sqrt (1 + (2 x)^2), den = (1 + 2 x x) + s.

   function Validate (R, H : Real) return Result is
      Bad : constant Result := Check_Positive ("r", R);
   begin
      return (if Bad.Kind = Success then Check_Positive ("h", H) else Bad);
   end Validate;

   procedure Terms (R, H : Real; X, S, Den : out Real) is
      Tr : Real;
   begin
      X := R / H;
      Tr := Two * X;
      S := Fn.Sqrt (One + Tr * Tr);
      Den := (One + Two * X * X) + S;
   end Terms;

   function Cylinder_End_To_End (R, H : Real) return Result is
      Bad       : constant Result := Validate (R, H);
      X, S, Den : Real;
   begin
      if Bad.Kind /= Success then
         return Bad;
      end if;
      Terms (R, H, X, S, Den);
      return Finite_Value (Two * X * X / Den);
   end Cylinder_End_To_End;

   function Cylinder_End_To_Side (R, H : Real) return Result is
      Bad       : constant Result := Validate (R, H);
      X, S, Den : Real;
   begin
      if Bad.Kind /= Success then
         return Bad;
      end if;
      Terms (R, H, X, S, Den);
      return Finite_Value ((One + S) / Den);
   end Cylinder_End_To_Side;

   function Cylinder_Side_To_End (R, H : Real) return Result is
      Bad       : constant Result := Validate (R, H);
      X, S, Den : Real;
   begin
      if Bad.Kind /= Success then
         return Bad;
      end if;
      Terms (R, H, X, S, Den);
      return Finite_Value ((X * Half) * ((One + S) / Den));
   end Cylinder_Side_To_End;

   function Cylinder_Side_To_Self (R, H : Real) return Result is
      Bad       : constant Result := Validate (R, H);
      X, S, Den : Real;
      Delta_V   : Real;
   begin
      if Bad.Kind /= Success then
         return Bad;
      end if;
      Terms (R, H, X, S, Den);
      Delta_V := One / (S + Two * X);
      return Finite_Value (((One + X) + Delta_V * (One - X)) / Den);
   end Cylinder_Side_To_Self;
end Ricemath_Viewfactor.Generic_Real.Cylinder_Enclosure;
