--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because this unit handles IEEE floating-point values.

with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Viewfactor.Generic_Real.Duals;

package body Ricemath_Viewfactor.Generic_Real.Cylinder_Enclosure
  with SPARK_Mode => Off
is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   package Du is new Ricemath_Viewfactor.Generic_Real.Duals;
   use type Du.Dual;
   Limits : constant Du.Limit_Array := [1 .. 2 => (Zero, Max)];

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

   --  The closed forms of View in Dual arithmetic.
   function Uncertain_View
     (R, H : Measured; Face : Direction) return Uncertain_Result;
   function Uncertain_View
     (R, H : Measured; Face : Direction) return Uncertain_Result
   is
      M     : constant Du.Measured_Array := [R, H];
      Plain : constant Result := View (R.Value, H.Value, Face);
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      declare
         O     : constant Du.Dual := Du.Const (One);
         X     : constant Du.Dual :=
           Du.Var (R.Value, 1) / Du.Var (H.Value, 2);
         Tr    : constant Du.Dual := Two * X;
         S     : constant Du.Dual := Du.Sqrt (O + Tr * Tr);
         Den   : constant Du.Dual := (O + Two * (X * X)) + S;
         Delta : constant Du.Dual := O / (S + Two * X);
         F     : constant Du.Dual :=
           (case Face is
              when End_End   => Two * (X * X) / Den,
              when End_Side  => (O + S) / Den,
              when Side_End  => (Half * X) * ((O + S) / Den),
              when Side_Self => ((O + X) + Delta * (O - X)) / Den);
      begin
         return Du.Propagate (Plain, F, M, Limits, "r,h");
      end;
   end Uncertain_View;

   function Cylinder_End_To_End (R, H : Measured) return Uncertain_Result
   is (Uncertain_View (R, H, End_End));

   function Cylinder_End_To_Side (R, H : Measured) return Uncertain_Result
   is (Uncertain_View (R, H, End_Side));

   function Cylinder_Side_To_End (R, H : Measured) return Uncertain_Result
   is (Uncertain_View (R, H, Side_End));

   function Cylinder_Side_To_Self (R, H : Measured) return Uncertain_Result
   is (Uncertain_View (R, H, Side_Self));
end Ricemath_Viewfactor.Generic_Real.Cylinder_Enclosure;
