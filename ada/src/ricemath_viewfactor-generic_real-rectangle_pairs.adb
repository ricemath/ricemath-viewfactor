--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use floating-point arithmetic.
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Viewfactor.Generic_Real.Stable_Math;

package body Ricemath_Viewfactor.Generic_Real.Rectangle_Pairs
  with SPARK_Mode => Off
is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Stable is new Stable_Math;
   use Stable;
   Quarter_64 : constant Long_Float := 0.25;
   Quarter    : constant Real := Real (Quarter_64);
   function D_Term (X, P, Q : Real) return Real;
   function D_Term (X, P, Q : Real) return Real is
      Lq, Pw, Sign, Total, S, U, W, Z, At_Ratio : Real;
   begin
      if X < Quarter then
         Lq := Log_1p (Q);
         Pw := X * P;
         Sign := One;
         Total := Zero;
         for K in 1 .. 24 loop
            Total :=
              Total
              + Sign * (Pw / Real (2 * K + 1)) * (-Exp_M1 (-Real (K) * Lq));
            Pw := Pw * P;
            Sign := -Sign;
         end loop;
         return Total;
      end if;
      S := Fn.Sqrt (One + Q);
      U := Q / (One + S);
      W := X / (S + P);
      Z := U * W;
      At_Ratio := (if Z > Zero then Fn.Arctan (Z) / Z else One);
      return U * (Fn.Arctan (X / S) - W * At_Ratio);
   end D_Term;
   function Log_Part (U, V, R, R2 : Real) return Real;
   function Log_Part (U, V, R, R2 : Real) return Real is
      X : constant Real := -(V * V) / ((One + U * U) * R2);
   begin
      if X >= -Half then
         return Log_1p (X);
      end if;
      return Two * Fn.Log (U / R) + Log_1p (V * V / (One + U * U));
   end Log_Part;
   function Parallel_Rectangles (A, B, C : Real) return Result is
      Checks                 : constant Result :=
        Check_Positive ("a", A)
        and Check_Positive ("b", B)
        and Check_Positive ("c", C);
      X, Y, P, Q, T1, T2, T3 : Real;
   begin
      if Checks.Kind /= Success then
         return Checks;
      end if;
      X := A / C;
      Y := B / C;
      P := X * X;
      Q := Y * Y;
      T1 := Half * Log_1p ((P / ((One + P) + Q)) * Q);
      T2 := X * D_Term (X, P, Q);
      T3 := Y * D_Term (Y, Q, P);
      return Finite_Value (((T1 + T2) + T3) / (X * Y) * (Two / Pi));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Finite_Value (Nan);
   end Parallel_Rectangles;
   function Perpendicular_Rectangles (W, H, L : Real) return Result is
      Checks                                       : constant Result :=
        Check_Positive ("w", W)
        and Check_Positive ("h", H)
        and Check_Positive ("l", L);
      X, Y, Xx, Yy, R, R2, Big, Small, Dr, J, Lsum : Real;
   begin
      if Checks.Kind /= Success then
         return Checks;
      end if;
      X := W / L;
      Y := H / L;
      Xx := X * X;
      Yy := Y * Y;
      R := Hypot (X, Y);
      R2 := Xx + Yy;
      Big := Real'Max (X, Y);
      Small := Real'Min (X, Y);
      if Small >= One then
         J :=
           (X * Fn.Arctan (One / X) + Y * Fn.Arctan (One / Y))
           - R * Fn.Arctan (One / R);
      else
         Dr := Small * Small / (Big + R);
         J :=
           ((Pi
             * Big
             * Small
             / ((Big + Small) + R)
             - Small * Fn.Arctan (Small))
            + Dr * Fn.Arctan (R))
           + Big * Fn.Arctan (Dr / (One + R * Big));
      end if;
      Lsum :=
        (Log_1p ((Xx / ((One + Xx) + Yy)) * Yy) + Xx * Log_Part (X, Y, R, R2))
        + Yy * Log_Part (Y, X, R, R2);
      return Finite_Value ((J + Quarter * Lsum) / (Pi * X));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Finite_Value (Nan);
   end Perpendicular_Rectangles;
end Ricemath_Viewfactor.Generic_Real.Rectangle_Pairs;
