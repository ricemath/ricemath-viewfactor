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
         O   : constant Du.Dual := Du.Const (One);
         X   : constant Du.Dual := Du.Var (R.Value, 1) / Du.Var (H.Value, 2);
         Tr  : constant Du.Dual := Two * X;
         S   : constant Du.Dual := Du.Sqrt (O + Tr * Tr);
         Den : constant Du.Dual := (O + Two * (X * X)) + S;
         Dlt : constant Du.Dual := O / (S + Two * X);
         F   : constant Du.Dual :=
           (case Face is
              when End_End   => Two * (X * X) / Den,
              when End_Side  => (O + S) / Den,
              when Side_End  => (Half * X) * ((O + S) / Den),
              when Side_Self => ((O + X) + Dlt * (O - X)) / Den);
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
   --  Plain coaxial parts: Which 1 = F21, 2 = r * F21, 3 = F22, 4 = end.
   function Coaxial
     (R_Inner, R_Outer, L : Real; Which : Positive) return Result;
   function Coaxial
     (R_Inner, R_Outer, L : Real; Which : Positive) return Result
   is
      Checks                                 : constant Result :=
        Check_Positive ("r_inner", R_Inner)
        and Check_Positive ("r_outer", R_Outer)
        and Check_Positive ("l", L)
        and Require
              (R_Outer > R_Inner, "r_outer", "must be greater than r_inner")
        and Finite_Value (R_Outer / R_Inner)
        and Finite_Value (L / R_Inner);
      R, Ln, Gap, A, B, D, W, F21, H, Q, F22 : Real;
   begin
      if Checks.Kind /= Success then
         return Checks;
      end if;
      R := R_Outer / R_Inner;
      Ln := L / R_Inner;
      Gap := (R - One) * (R + One);
      A := Ln * Ln + Gap;
      B := Ln * Ln - Gap;
      D :=
        Fn.Sqrt
          ((Ln * Ln + (R - One) * (R - One))
           * (Ln * Ln + (R + One) * (R + One)));
      W := Fn.Sqrt (Gap);
      F21 :=
        One
        / R
        - ((Fn.Arctan (Two * Ln * W, B)
            - (D
               * Fn.Arctan (W * D, B)
               + B * Fn.Arcsin (One / R)
               - Pi * A * Half)
              / (Two * Ln))
           / (Pi * R));
      H := Ln / (Two * R);
      Q := Fn.Sqrt (One + H * H);
      F22 :=
        Two
        / Pi
        * (Pi
           * Half
           * (One + H - Q)
           - Fn.Arctan (H * R, W) / R
           - H * Fn.Arcsin (One / R)
           + Q * Fn.Arctan (H, Q * W));
      return
        Finite_Value
          (case Which is
             when 1      => F21,
             when 2      => R * F21,
             when 3      => F22,
             when others => (One - F21 - F22) * Half);
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Finite_Value (Nan);
   end Coaxial;

   function Coaxial_Cylinders_Outer_To_Inner
     (R_Inner, R_Outer, L : Real) return Result
   is (Coaxial (R_Inner, R_Outer, L, 1));
   function Coaxial_Cylinders_Inner_To_Outer
     (R_Inner, R_Outer, L : Real) return Result
   is (Coaxial (R_Inner, R_Outer, L, 2));
   function Coaxial_Cylinders_Outer_To_Self
     (R_Inner, R_Outer, L : Real) return Result
   is (Coaxial (R_Inner, R_Outer, L, 3));
   function Coaxial_Cylinders_Outer_To_End
     (R_Inner, R_Outer, L : Real) return Result
   is (Coaxial (R_Inner, R_Outer, L, 4));

   type Triple is array (1 .. 3) of Du.Dual;

   --  (r, f21, f22) in Dual arithmetic; asin(x) is atan2(x, sqrt(1-x*x)).
   function Coaxial_D (Ri, Ro, L0 : Du.Dual) return Triple;
   function Coaxial_D (Ri, Ro, L0 : Du.Dual) return Triple is
      O   : constant Du.Dual := Du.Const (One);
      R   : constant Du.Dual := Ro / Ri;
      L   : constant Du.Dual := L0 / Ri;
      Gap : constant Du.Dual := (R - O) * (R + O);
      A   : constant Du.Dual := L * L + Gap;
      B   : constant Du.Dual := L * L - Gap;
      D   : constant Du.Dual :=
        Du.Sqrt ((L * L + (R - O) * (R - O)) * (L * L + (R + O) * (R + O)));
      W   : constant Du.Dual := Du.Sqrt (Gap);
      Ir  : constant Du.Dual := O / R;
      As  : constant Du.Dual := Du.Arctan (Ir, Du.Sqrt (O - Ir * Ir));
      F21 : constant Du.Dual :=
        Ir
        - ((Du.Arctan (Two * L * W, B)
            - (D * Du.Arctan (W * D, B) + B * As - Half * (Pi * A))
              / (Two * L))
           / (Pi * R));
      H   : constant Du.Dual := L / (Two * R);
      Q   : constant Du.Dual := Du.Sqrt (O + H * H);
      F22 : constant Du.Dual :=
        (Two / Pi)
        * (Pi
           * Half
           * (O + H - Q)
           - Du.Arctan (H * R, W) / R
           - H * As
           + Q * Du.Arctan (H, Q * W));
   begin
      return [R, F21, F22];
   end Coaxial_D;

   function Coaxial_Uncertain
     (R_Inner, R_Outer, L : Measured; Which : Positive)
      return Uncertain_Result;
   function Coaxial_Uncertain
     (R_Inner, R_Outer, L : Measured; Which : Positive) return Uncertain_Result
   is
      M     : constant Du.Measured_Array := [R_Inner, R_Outer, L];
      Plain : constant Result :=
        Coaxial (R_Inner.Value, R_Outer.Value, L.Value, Which);
      T     : Triple;
      F     : Du.Dual;
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      T :=
        Coaxial_D
          (Du.Var (R_Inner.Value, 1),
           Du.Var (R_Outer.Value, 2),
           Du.Var (L.Value, 3));
      F :=
        (case Which is
           when 1      => T (2),
           when 2      => T (1) * T (2),
           when 3      => T (3),
           when others => (Du.Const (One) - T (2) - T (3)) * Du.Const (Half));
      return
        Du.Propagate
          (Plain,
           F,
           M,
           [(Zero, R_Outer.Value), (R_Inner.Value, Max), (Zero, Max)],
           "r_inner,r_outer,l");
   end Coaxial_Uncertain;

   function Coaxial_Cylinders_Outer_To_Inner
     (R_Inner, R_Outer, L : Measured) return Uncertain_Result
   is (Coaxial_Uncertain (R_Inner, R_Outer, L, 1));
   function Coaxial_Cylinders_Inner_To_Outer
     (R_Inner, R_Outer, L : Measured) return Uncertain_Result
   is (Coaxial_Uncertain (R_Inner, R_Outer, L, 2));
   function Coaxial_Cylinders_Outer_To_Self
     (R_Inner, R_Outer, L : Measured) return Uncertain_Result
   is (Coaxial_Uncertain (R_Inner, R_Outer, L, 3));
   function Coaxial_Cylinders_Outer_To_End
     (R_Inner, R_Outer, L : Measured) return Uncertain_Result
   is (Coaxial_Uncertain (R_Inner, R_Outer, L, 4));
end Ricemath_Viewfactor.Generic_Real.Cylinder_Enclosure;
