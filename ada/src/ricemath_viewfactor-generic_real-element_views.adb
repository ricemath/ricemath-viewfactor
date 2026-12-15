--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use IEEE floating-point arithmetic.
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Viewfactor.Generic_Real.Element_Views
  with SPARK_Mode => Off
is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Signed_Corner
     (A, B, C : Real; Perpendicular : Boolean) return Result;
   function Signed_Corner
     (A, B, C : Real; Perpendicular : Boolean) return Result is
   begin
      if A = Zero or else B = Zero then
         return Ok (Zero);
      end if;
      declare
         V : constant Result :=
           (if Perpendicular
            then Element_To_Perpendicular_Rectangle (abs A, B, C)
            else Element_To_Parallel_Rectangle (abs A, abs B, C));
      begin
         if V.Kind /= Success then
            return V;
         end if;
         return Ok (V.Value * (A / abs A) * (B / abs B));
      end;
   end Signed_Corner;
   function Corner_Sum (X0, X1, Y0, Y1, C : Real; P : Boolean) return Result;
   function Corner_Sum (X0, X1, Y0, Y1, C : Real; P : Boolean) return Result is
      A : constant Result := Signed_Corner (X1, Y1, C, P);
   begin
      if A.Kind /= Success then
         return A;
      end if;
      declare
         B      : constant Result := Signed_Corner (X0, Y1, C, P);
         D      : constant Result := Signed_Corner (X1, Y0, C, P);
         E      : constant Result := Signed_Corner (X0, Y0, C, P);
         Checks : constant Result := B and D and E;
      begin
         if Checks.Kind /= Success then
            return Checks;
         end if;
         return Finite_Value (A.Value - B.Value - D.Value + E.Value);
      end;
   end Corner_Sum;
   procedure Offset_Parts (R, H, E : Real; Q, A, S : out Real);
   procedure Offset_Parts (R, H, E : Real; Q, A, S : out Real) is
   begin
      Q := H * H + E * E;
      A :=
        (if H > E
         then E * E + (H - R) * (H + R)
         else H * H + (E - R) * (E + R));
      S := Hypot (H, R - E) * Hypot (H, R + E);
   end Offset_Parts;
   function Element_To_Parallel_Rectangle (A, B, C : Real) return Result is
      Checks               : constant Result :=
        Check_Positive ("a", A)
        and Check_Positive ("b", B)
        and Check_Positive ("c", C);
      X, Y, Sx, Sy, Tx, Ty : Real;
   begin
      if Checks.Kind /= Success then
         return Checks;
      end if;
      X := A / C;
      Y := B / C;
      Sx := Hypot (One, X);
      Sy := Hypot (One, Y);
      Tx := (X / Sx) * Fn.Arctan (Y / Sx);
      Ty := (Y / Sy) * Fn.Arctan (X / Sy);
      return Finite_Value ((Tx + Ty) / (Two * Pi));
   end Element_To_Parallel_Rectangle;
   function Element_To_Perpendicular_Rectangle (A, B, C : Real) return Result
   is
      Checks             : constant Result :=
        Check_Positive ("a", A)
        and Check_Positive ("b", B)
        and Check_Positive ("c", C);
      X, Y, S, U, Tx, Ty : Real;
   begin
      if Checks.Kind /= Success then
         return Checks;
      end if;
      X := A / C;
      Y := B / C;
      S := Hypot (One, Y);
      U := (Y * Y) / (One + S);
      Tx := Fn.Arctan ((X * U) / (S + X * X));
      Ty := Fn.Arctan (X / S) * (U / S);
      return Finite_Value ((Tx + Ty) / (Two * Pi));
   end Element_To_Perpendicular_Rectangle;
   function Element_To_Coaxial_Disk (R, H : Real) return Result is
      Checks : constant Result :=
        Check_Positive ("r", R) and Check_Positive ("h", H);
      X, T   : Real;
   begin
      if Checks.Kind /= Success then
         return Checks;
      end if;
      X := R / H;
      T := X * X;
      return Finite_Value (T / (One + T));
   end Element_To_Coaxial_Disk;
   function Element_To_Sphere (R, D : Real) return Result is
      Checks : constant Result :=
        Check_Positive ("r", R)
        and Check_Positive ("d", D)
        and Require (D > R, "d", "must be greater than r");
      T      : Real;
   begin
      if Checks.Kind /= Success then
         return Checks;
      end if;
      T := R / D;
      return Finite_Value (T * T);
   end Element_To_Sphere;
   function Element_To_Parallel_Rectangle_Offset
     (X0, X1, Y0, Y1, C : Real) return Result
   is
      Checks : constant Result :=
        Check_Finite ("x0", X0)
        and Check_Finite ("x1", X1)
        and Require (X1 > X0, "x1", "must be greater than x0")
        and Check_Finite ("y0", Y0)
        and Check_Finite ("y1", Y1)
        and Require (Y1 > Y0, "y1", "must be greater than y0")
        and Check_Positive ("c", C);
   begin
      if Checks.Kind /= Success then
         return Checks;
      end if;
      return Corner_Sum (X0, X1, Y0, Y1, C, False);
   end Element_To_Parallel_Rectangle_Offset;
   function Element_To_Perpendicular_Rectangle_Offset
     (D, Y0, Y1, Z0, Z1 : Real) return Result
   is
      Checks : constant Result :=
        Check_Positive ("d", D)
        and Check_Finite ("y0", Y0)
        and Check_Finite ("y1", Y1)
        and Require (Y1 > Y0, "y1", "must be greater than y0")
        and Check_Non_Negative ("z0", Z0)
        and Check_Finite ("z1", Z1)
        and Require (Z1 > Z0, "z1", "must be greater than z0");
   begin
      if Checks.Kind /= Success then
         return Checks;
      end if;
      return Corner_Sum (Y0, Y1, Z0, Z1, D, True);
   end Element_To_Perpendicular_Rectangle_Offset;
   function Element_To_Parallel_Disk_Offset (R, H, E : Real) return Result is
      Checks                     : constant Result :=
        Check_Positive ("r", R)
        and Check_Positive ("h", H)
        and Check_Non_Negative ("e", E);
      Scale, Rn, Hn, En, Q, A, S : Real;
   begin
      if Checks.Kind /= Success then
         return Checks;
      end if;
      Scale := Real'Max (Real'Max (R, H), E);
      Rn := R / Scale;
      Hn := H / Scale;
      En := E / Scale;
      Offset_Parts (Rn, Hn, En, Q, A, S);
      return
        Finite_Value
          (if A >= Zero
           then Two * Rn * Rn * Hn * Hn / (S * (S + A))
           else (One - A / S) * Half);
   end Element_To_Parallel_Disk_Offset;
   function Element_To_Parallel_Annulus_Offset
     (R_Inner, R_Outer, H, E : Real) return Result
   is
      Checks                                                :
        constant Result :=
          Check_Positive ("r_inner", R_Inner)
          and Check_Positive ("r_outer", R_Outer)
          and Require
                (R_Outer > R_Inner, "r_outer", "must be greater than r_inner")
          and Check_Positive ("h", H)
          and Check_Non_Negative ("e", E);
      Scale, Ri, Ro, Hn, En, Q, Ai, Si, Ao, So, Gap, Unused : Real;
   begin
      if Checks.Kind /= Success then
         return Checks;
      end if;
      Scale := Real'Max (Real'Max (R_Outer, H), E);
      Ri := R_Inner / Scale;
      Ro := R_Outer / Scale;
      Hn := H / Scale;
      En := E / Scale;
      Offset_Parts (Ri, Hn, En, Q, Ai, Si);
      Offset_Parts (Ro, Hn, En, Unused, Ao, So);
      Gap := ((R_Outer - R_Inner) / Scale) * (Ro + Ri);
      return
        Finite_Value
          (if Ai >= Zero and then Ao <= Zero
           then
             Half
             * (Gap / (Si + So))
             * (One
                - (Ai / Si) * (Ao / So)
                + Two * Two * Hn * Hn * (Q / Si) / So)
           else
             Two
             * Hn
             * Hn
             * (Gap / Si)
             * ((Ai * Q + Ri * Ri * Ao) / (Ai * So + Ao * Si))
             / So);
   end Element_To_Parallel_Annulus_Offset;
end Ricemath_Viewfactor.Generic_Real.Element_Views;
