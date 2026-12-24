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

   --  Derivatives are written by hand for each closed form.
   function Parallel_Cylinders (R, D : Measured) return Uncertain_Result is
      U        : constant Gradient_Array :=
        [1 => R.Std_Dev, 2 => D.Std_Dev, others => Zero];
      Bad      : constant Natural := Bad_Std_Dev (U, 2);
      Plain    : Result;
      G        : Gradient_Array := [others => Zero];
      X, Q, Dx : Real;
   begin
      if Bad > 0 then
         return Std_Dev_Failure (Bad);
      end if;
      Plain := Parallel_Cylinders (R.Value, D.Value);
      if Plain.Kind /= Success then
         return Uncertain_Failure (Plain);
      end if;
      --  With x=d/(2r): dF/dx = -1/(pi*x*(x+q)).
      X := D.Value / (Two * R.Value);
      Q := Fn.Sqrt ((X - One) * (X + One));
      Dx := -One / (Pi * X * (X + Q));
      G (1) := Dx * (-D.Value / (Two * R.Value * R.Value));
      G (2) := Dx / (Two * R.Value);
      return
        Make_Uncertain
          (Plain.Value,
           2,
           G,
           U,
           (if Leaves (R, Zero, D.Value / Two, True, False)
            then "r"
            elsif Leaves (D, Two * R.Value, Max, False, False)
            then "d"
            else ""));
   end Parallel_Cylinders;

   function Concentric_Cylinders
     (R_Inner, R_Outer : Measured) return Uncertain_Result
   is
      U     : constant Gradient_Array :=
        [1 => R_Inner.Std_Dev, 2 => R_Outer.Std_Dev, others => Zero];
      Bad   : constant Natural := Bad_Std_Dev (U, 2);
      Plain : Result;
      G     : Gradient_Array := [others => Zero];
   begin
      if Bad > 0 then
         return Std_Dev_Failure (Bad);
      end if;
      Plain := Concentric_Cylinders (R_Inner.Value, R_Outer.Value);
      if Plain.Kind /= Success then
         return Uncertain_Failure (Plain);
      end if;
      G (1) := One / R_Outer.Value;
      G (2) := -R_Inner.Value / (R_Outer.Value * R_Outer.Value);
      return
        Make_Uncertain
          (Plain.Value,
           2,
           G,
           U,
           (if Leaves (R_Inner, Zero, R_Outer.Value, True, True)
            then "r_inner"
            elsif Leaves (R_Outer, R_Inner.Value, Max, True, False)
            then "r_outer"
            else ""));
   end Concentric_Cylinders;

   function Plane_To_Tube_Row (D, S : Measured) return Uncertain_Result is
      U        : constant Gradient_Array :=
        [1 => D.Std_Dev, 2 => S.Std_Dev, others => Zero];
      Bad      : constant Natural := Bad_Std_Dev (U, 2);
      Plain    : Result;
      G        : Gradient_Array := [others => Zero];
      X, Q, Dx : Real;
   begin
      if Bad > 0 then
         return Std_Dev_Failure (Bad);
      end if;
      Plain := Plane_To_Tube_Row (D.Value, S.Value);
      if Plain.Kind /= Success then
         return Uncertain_Failure (Plain);
      end if;
      --  With x=d/s the factor is 1-q+x*acos(x), so dF/dx = atan2(q,x).
      X := D.Value / S.Value;
      Q := Fn.Sqrt ((One - X) * (One + X));
      Dx := Fn.Arctan (Q, X);
      G (1) := Dx / S.Value;
      G (2) := -Dx * X / S.Value;
      return
        Make_Uncertain
          (Plain.Value,
           2,
           G,
           U,
           (if Leaves (D, Zero, S.Value, True, False)
            then "d"
            elsif Leaves (S, D.Value, Max, False, False)
            then "s"
            else ""));
   end Plane_To_Tube_Row;

   function Strip_To_Cylinder
     (R, B1, B2, C : Measured) return Uncertain_Result
   is
      U                            : constant Gradient_Array :=
        [1      => R.Std_Dev,
         2      => B1.Std_Dev,
         3      => B2.Std_Dev,
         4      => C.Std_Dev,
         others => Zero];
      Bad                          : constant Natural := Bad_Std_Dev (U, 4);
      Plain                        : Result;
      G                            : Gradient_Array := [others => Zero];
      Rho, P1, P2, Dp, A, Gp1, Gp2 : Real;
   begin
      if Bad > 0 then
         return Std_Dev_Failure (Bad);
      end if;
      Plain := Strip_To_Cylinder (R.Value, B1.Value, B2.Value, C.Value);
      if Plain.Kind /= Success then
         return Uncertain_Failure (Plain);
      end if;
      Rho := R.Value / C.Value;
      P1 := B1.Value / C.Value;
      P2 := B2.Value / C.Value;
      Dp := P2 - P1;
      A := Fn.Arctan (Dp, One + P1 * P2);
      Gp1 := Rho * (-One / (One + P1 * P1) / Dp + A / (Dp * Dp));
      Gp2 := Rho * (One / (One + P2 * P2) / Dp - A / (Dp * Dp));
      G (1) := A / Dp / C.Value;
      G (2) := Gp1 / C.Value;
      G (3) := Gp2 / C.Value;
      --  The factor has degree 0 in (r,b1,b2,c).
      G (4) :=
        -(R.Value * G (1) + B1.Value * G (2) + B2.Value * G (3)) / C.Value;
      return
        Make_Uncertain
          (Plain.Value,
           4,
           G,
           U,
           (if Leaves (R, Zero, C.Value, True, True)
            then "r"
            elsif Leaves (B1, -Max, B2.Value, False, True)
            then "b1"
            elsif Leaves (B2, B1.Value, Max, True, False)
            then "b2"
            elsif Leaves (C, R.Value, Max, True, False)
            then "c"
            else ""));
   end Strip_To_Cylinder;

   function Parallel_Cylinders_Unequal
     (R1, R2, D : Measured) return Uncertain_Result
   is
      U                         : constant Gradient_Array :=
        [1 => R1.Std_Dev, 2 => R2.Std_Dev, 3 => D.Std_Dev, others => Zero];
      Bad                       : constant Natural := Bad_Std_Dev (U, 3);
      Plain                     : Result;
      G                         : Gradient_Array := [others => Zero];
      S, W, Ds, Dw, As, Phi, Dn : Real;
   begin
      if Bad > 0 then
         return Std_Dev_Failure (Bad);
      end if;
      Plain := Parallel_Cylinders_Unequal (R1.Value, R2.Value, D.Value);
      if Plain.Kind /= Success then
         return Uncertain_Failure (Plain);
      end if;
      S := R1.Value + R2.Value;
      W := R2.Value - R1.Value;
      Ds := Fn.Sqrt ((D.Value - S) * (D.Value + S));
      Dw := Fn.Sqrt ((D.Value - W) * (D.Value + W));
      As := Fn.Arctan (S, Ds);
      Phi := Fn.Arctan (W, Dw);
      Dn := Two * Two * Pi * R1.Value;
      G (1) := (Two * As + Two * Phi) / Dn - Plain.Value / R1.Value;
      G (2) := (Two * As - Two * Phi) / Dn;
      G (3) := Two * (Ds - Dw) / D.Value / Dn;
      return
        Make_Uncertain
          (Plain.Value,
           3,
           G,
           U,
           (if Leaves (R1, Zero, D.Value - R2.Value, True, False)
            then "r1"
            elsif Leaves (R2, Zero, D.Value - R1.Value, True, False)
            then "r2"
            elsif Leaves (D, S, Max, False, False)
            then "d"
            else ""));
   end Parallel_Cylinders_Unequal;
end Ricemath_Viewfactor.Generic_Real.Tubes_2D;
