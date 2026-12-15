--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use IEEE floating-point arithmetic.

package body Ricemath_Viewfactor.Generic_Real.Tubes_2D
  with SPARK_Mode => Off
is
   function Parallel_Cylinders (R, D : Real) return Result is
      Check : constant Result :=
        Check_Positive ("r", R)
        and Check_Positive ("d", D)
        and Require (D >= Two * R, "d", "must be at least 2 r");
      X, Q  : Real;
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      X := D / (Two * R);
      Q := Fn.Sqrt ((X - One) * (X + One));
      return Finite_Value ((Fn.Arctan (One, Q) - One / (X + Q)) / Pi);
   end Parallel_Cylinders;
   function Concentric_Cylinders (R_Inner, R_Outer : Real) return Result is
      Check : constant Result :=
        Check_Annulus (R_Inner, R_Outer, "r_inner", "r_outer", True);
   begin
      return
        (if Check.Kind /= Success
         then Check
         else Finite_Value (R_Inner / R_Outer));
   end Concentric_Cylinders;
   function Plane_To_Tube_Row (D, S : Real) return Result is
      Check : constant Result :=
        Check_Positive ("d", D)
        and Check_Positive ("s", S)
        and Require (S >= D, "s", "must be at least d");
      X, Q  : Real;
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      X := D / S;
      Q := Fn.Sqrt ((One - X) * (One + X));
      return Finite_Value (X * X / (One + Q) + X * Fn.Arctan (Q, X));
   end Plane_To_Tube_Row;
   function Strip_To_Cylinder (R, B1, B2, C : Real) return Result is
      Check           : constant Result :=
        Check_Positive ("r", R)
        and Check_Finite ("b1", B1)
        and Check_Finite ("b2", B2)
        and Require (B2 > B1, "b2", "must be greater than b1")
        and Check_Positive ("c", C)
        and Require (C > R, "c", "must be greater than r");
      Rho, P1, P2, Dp : Real;
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      Rho := R / C;
      P1 := B1 / C;
      P2 := B2 / C;
      Dp := P2 - P1;
      return Finite_Value (Rho * Fn.Arctan (Dp, One + P1 * P2) / Dp);
   end Strip_To_Cylinder;
   function Parallel_Cylinders_Unequal (R1, R2, D : Real) return Result is
      Check                            : constant Result :=
        Check_Positive ("r1", R1)
        and Check_Positive ("r2", R2)
        and Check_Positive ("d", D);
      S, W, Ds, Dw, Phi, Crossed, Open : Real;
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      S := R1 + R2;
      if D < S then
         return Invalid ("d", "must be at least r1 + r2");
      end if;
      W := R2 - R1;
      Ds := (D - S) * (D + S);
      Dw := (D - W) * (D + W);
      --  Nonfinite roots make the belt difference nonfinite in Rust.
      --  Check first because Ada elementary functions have postconditions.
      if not Is_Finite (Ds) or else not Is_Finite (Dw) then
         return Finite_Value (Nan);
      end if;
      Ds := Fn.Sqrt (Ds);
      Dw := Fn.Sqrt (Dw);
      Phi := Fn.Arctan (W, Dw);
      Crossed := Two * Ds + S * (Pi + Two * Fn.Arctan (S, Ds));
      Open := Two * Dw + R1 * (Pi - Two * Phi) + R2 * (Pi + Two * Phi);
      return Finite_Value ((Crossed - Open) / (Two * Two * Pi * R1));
   end Parallel_Cylinders_Unequal;
end Ricemath_Viewfactor.Generic_Real.Tubes_2D;
