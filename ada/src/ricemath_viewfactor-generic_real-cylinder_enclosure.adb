--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because this unit handles IEEE floating-point values.

with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Viewfactor.Generic_Real.Cylinder_Enclosure
  with SPARK_Mode => Off
is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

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
