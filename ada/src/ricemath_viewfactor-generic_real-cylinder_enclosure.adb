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

   type Direction is (End_End, End_Side, Side_End, Side_Self);

   function View (R, H : Real; Face : Direction) return Result;
   function View (R, H : Real; Face : Direction) return Result is
      Bad_R         : constant Result := Check_Positive ("r", R);
      X, Tr, S, Den : Real;
   begin
      if Bad_R.Kind /= Success then
         return Bad_R;
      end if;
      declare
         Bad_H : constant Result := Check_Positive ("h", H);
      begin
         if Bad_H.Kind /= Success then
            return Bad_H;
         end if;
      end;
      X := R / H;
      Tr := Two * X;
      S := Fn.Sqrt (One + Tr * Tr);
      Den := (One + Two * X * X) + S;
      return
        Finite_Value
          (case Face is
             when End_End   => Two * X * X / Den,
             when End_Side  => (One + S) / Den,
             when Side_End  => (X * Half) * ((One + S) / Den),
             when Side_Self =>
               ((One + X) + (One / (S + Two * X)) * (One - X)) / Den);
   end View;

   function Cylinder_End_To_End (R, H : Real) return Result
   is (View (R, H, End_End));

   function Cylinder_End_To_Side (R, H : Real) return Result
   is (View (R, H, End_Side));

   function Cylinder_Side_To_End (R, H : Real) return Result
   is (View (R, H, Side_End));

   function Cylinder_Side_To_Self (R, H : Real) return Result
   is (View (R, H, Side_Self));
end Ricemath_Viewfactor.Generic_Real.Cylinder_Enclosure;
