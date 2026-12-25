--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use floating-point arithmetic.

with Ricemath_Viewfactor.Generic_Real.Duals;

package body Ricemath_Viewfactor.Generic_Real.Rectangle_Pairs
  with SPARK_Mode => Off
is
   use Fn;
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
      S := Sqrt (One + Q);
      U := Q / (One + S);
      W := X / (S + P);
      Z := U * W;
      At_Ratio := (if Z > Zero then Arctan (Z) / Z else One);
      return U * (Arctan (X / S) - W * At_Ratio);
   end D_Term;
   function Log_Part (U, V, R, R2 : Real) return Real;
   function Log_Part (U, V, R, R2 : Real) return Real is
      X : constant Real := -(V * V) / ((One + U * U) * R2);
   begin
      if X >= -Half then
         return Log_1p (X);
      end if;
      return Two * Log (U / R) + Log_1p (V * V / (One + U * U));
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
           (X * Arctan (One / X) + Y * Arctan (One / Y))
           - R * Arctan (One / R);
      else
         Dr := Small * Small / (Big + R);
         J := Pi * Big * Small / ((Big + Small) + R);
         J :=
           ((J - Small * Arctan (Small)) + Dr * Arctan (R))
           + Big * Arctan (Dr / (One + R * Big));
      end if;
      Lsum :=
        (Log_1p ((Xx / ((One + Xx) + Yy)) * Yy) + Xx * Log_Part (X, Y, R, R2))
        + Yy * Log_Part (Y, X, R, R2);
      return Finite_Value ((J + Quarter * Lsum) / (Pi * X));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Finite_Value (Nan);
   end Perpendicular_Rectangles;

   package Du is new Ricemath_Viewfactor.Generic_Real.Duals;
   use type Du.Dual;

   function Parallel_Rectangles (A, B, C : Measured) return Uncertain_Result is
      M                              : constant Du.Measured_Array := [A, B, C];
      Plain                          : constant Result :=
        Parallel_Rectangles (A.Value, B.Value, C.Value);
      One_D                          : constant Du.Dual := Du.Const (One);
      X, Y, P, Q, Sx, Sy, Lg, T2, T3 : Du.Dual;
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      X := Du.Var (A.Value, 1) / Du.Var (C.Value, 3);
      Y := Du.Var (B.Value, 2) / Du.Var (C.Value, 3);
      P := X * X;
      Q := Y * Y;
      Sx := Du.Sqrt (One_D + P);
      Sy := Du.Sqrt (One_D + Q);
      Lg := Half * Du.Log (((One_D + P) * (One_D + Q)) / ((One_D + P) + Q));
      T2 := X * (Sy * Du.Arctan (X / Sy) - Du.Arctan (X));
      T3 := Y * (Sx * Du.Arctan (Y / Sx) - Du.Arctan (Y));
      return
        Du.Propagate
          (Plain,
           (Two / Pi) * ((Lg + T2 + T3) / (X * Y)),
           M,
           [1 .. 3 => (Zero, Max)],
           "a,b,c");
   end Parallel_Rectangles;

   function Perpendicular_Rectangles
     (W, H, L : Measured) return Uncertain_Result
   is
      M                                                 :
        constant Du.Measured_Array := [W, H, L];
      Plain                                             : constant Result :=
        Perpendicular_Rectangles (W.Value, H.Value, L.Value);
      One_D                                             : constant Du.Dual :=
        Du.Const (One);
      X, Y, Xx, Yy, R2, R, J, S, Ln_A, Ln_B, Ln_C, Lsum : Du.Dual;
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      X := Du.Var (W.Value, 1) / Du.Var (L.Value, 3);
      Y := Du.Var (H.Value, 2) / Du.Var (L.Value, 3);
      Xx := X * X;
      Yy := Y * Y;
      R2 := Xx + Yy;
      R := Du.Sqrt (R2);
      J :=
        (X * Du.Arctan (One_D / X) + Y * Du.Arctan (One_D / Y))
        - R * Du.Arctan (One_D / R);
      S := (One_D + Xx) + Yy;
      Ln_A := Du.Log (((One_D + Xx) * (One_D + Yy)) / S);
      Ln_B := Du.Log ((Xx * S) / ((One_D + Xx) * R2));
      Ln_C := Du.Log ((Yy * S) / ((One_D + Yy) * R2));
      Lsum := (Ln_A + Xx * Ln_B) + Yy * Ln_C;
      return
        Du.Propagate
          (Plain,
           (J + Quarter * Lsum) / (Pi * X),
           M,
           [1 .. 3 => (Zero, Max)],
           "w,h,l");
   end Perpendicular_Rectangles;
end Ricemath_Viewfactor.Generic_Real.Rectangle_Pairs;
