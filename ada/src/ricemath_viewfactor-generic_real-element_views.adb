--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use IEEE floating-point arithmetic.
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Viewfactor.Generic_Real.Duals;

package body Ricemath_Viewfactor.Generic_Real.Element_Views
  with SPARK_Mode => Off
is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Du is new Ricemath_Viewfactor.Generic_Real.Duals;
   use type Du.Dual;
   function Corner (A, B, C : Real; Perpendicular : Boolean) return Real;
   function Corner (A, B, C : Real; Perpendicular : Boolean) return Real is
      X             : constant Real := A / C;
      Y             : constant Real := B / C;
      Sy            : constant Real := Hypot (One, Y);
      Sx, U, Tx, Ty : Real;
   begin
      if Perpendicular then
         U := (Y * Y) / (One + Sy);
         Tx := Fn.Arctan ((X * U) / (Sy + X * X));
         Ty := Fn.Arctan (X / Sy) * (U / Sy);
      else
         Sx := Hypot (One, X);
         Tx := (X / Sx) * Fn.Arctan (Y / Sx);
         Ty := (Y / Sy) * Fn.Arctan (X / Sy);
      end if;
      return (Tx + Ty) / (Two * Pi);
   end Corner;
   function Rectangle (A, B, C : Real; Perpendicular : Boolean) return Result;
   function Rectangle (A, B, C : Real; Perpendicular : Boolean) return Result
   is (declare
         Checks : constant Result :=
           Check_Positive ("a", A)
           and Check_Positive ("b", B)
           and Check_Positive ("c", C);
       begin
         (if Checks.Kind /= Success
          then Checks
          else Finite_Value (Corner (A, B, C, Perpendicular))));
   function Signed_Corner (A, B, C : Real; P : Boolean) return Real;
   function Signed_Corner (A, B, C : Real; P : Boolean) return Real
   is (if A = Zero or else B = Zero
       then Zero
       else Corner (abs A, abs B, C, P) * (A / abs A) * (B / abs B));
   function Corner_Sum (X0, X1, Y0, Y1, C : Real; P : Boolean) return Result;
   function Corner_Sum (X0, X1, Y0, Y1, C : Real; P : Boolean) return Result
   is (Finite_Value
         (Signed_Corner (X1, Y1, C, P)
          - Signed_Corner (X0, Y1, C, P)
          - Signed_Corner (X1, Y0, C, P)
          + Signed_Corner (X0, Y0, C, P)));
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
   function Element_To_Parallel_Rectangle (A, B, C : Real) return Result
   is (Rectangle (A, B, C, False));
   function Element_To_Perpendicular_Rectangle (A, B, C : Real) return Result
   is (Rectangle (A, B, C, True));
   function Element_To_Coaxial_Disk (R, H : Real) return Result
   is (declare
         Checks : constant Result :=
           Check_Positive ("r", R) and Check_Positive ("h", H);
       begin
         (if Checks.Kind /= Success
          then Checks
          else
            (declare
               X : constant Real := R / H;
               T : constant Real := X * X;
             begin
               Finite_Value (T / (One + T)))));
   function Element_To_Sphere (R, D : Real) return Result
   is (declare
         Checks : constant Result :=
           Check_Positive ("r", R)
           and Check_Positive ("d", D)
           and Require (D > R, "d", "must be greater than r");
       begin
         (if Checks.Kind /= Success
          then Checks
          else
            (declare
               T : constant Real := R / D;
             begin
               Finite_Value (T * T))));
   function Element_To_Parallel_Rectangle_Offset
     (X0, X1, Y0, Y1, C : Real) return Result
   is (declare
         Checks : constant Result :=
           Check_Finite ("x0", X0)
           and Check_Finite ("x1", X1)
           and Require (X1 > X0, "x1", "must be greater than x0")
           and Check_Finite ("y0", Y0)
           and Check_Finite ("y1", Y1)
           and Require (Y1 > Y0, "y1", "must be greater than y0")
           and Check_Positive ("c", C);
       begin
         (if Checks.Kind /= Success
          then Checks
          else Corner_Sum (X0, X1, Y0, Y1, C, False)));
   function Element_To_Perpendicular_Rectangle_Offset
     (D, Y0, Y1, Z0, Z1 : Real) return Result
   is (declare
         Checks : constant Result :=
           Check_Positive ("d", D)
           and Check_Finite ("y0", Y0)
           and Check_Finite ("y1", Y1)
           and Require (Y1 > Y0, "y1", "must be greater than y0")
           and Check_Non_Negative ("z0", Z0)
           and Check_Finite ("z1", Z1)
           and Require (Z1 > Z0, "z1", "must be greater than z0");
       begin
         (if Checks.Kind /= Success
          then Checks
          else Corner_Sum (Y0, Y1, Z0, Z1, D, True)));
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
          Check_Annulus (R_Inner, R_Outer, "r_inner", "r_outer", True)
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

   --  Derivatives use the closed forms in Dual arithmetic. A branch that only
   --  picks a stable form of one analytic function changes no derivative.
   Positive_3 : constant Du.Limit_Array := [1 .. 3 => (Zero, Max)];

   function Rect_Parallel (A, B, C : Du.Dual) return Du.Dual;
   function Rect_Parallel (A, B, C : Du.Dual) return Du.Dual is
      O  : constant Du.Dual := Du.Const (One);
      X  : constant Du.Dual := A / C;
      Y  : constant Du.Dual := B / C;
      Sx : constant Du.Dual := Du.Sqrt (O + X * X);
      Sy : constant Du.Dual := Du.Sqrt (O + Y * Y);
   begin
      return
        ((X / Sx) * Du.Arctan (Y / Sx) + (Y / Sy) * Du.Arctan (X / Sy))
        / (Two * Pi);
   end Rect_Parallel;

   function Sign (X : Real) return Real
   is (if X < Zero then -One else One);

   function Signed_Corner_D (A, B, C : Du.Dual) return Du.Dual
   is (Rect_Parallel (Sign (A.V) * A, Sign (B.V) * B, C)
       * Du.Const (Sign (A.V) * Sign (B.V)));

   function Rect_Perpendicular (A, B, C : Du.Dual) return Du.Dual;
   function Rect_Perpendicular (A, B, C : Du.Dual) return Du.Dual is
      O  : constant Du.Dual := Du.Const (One);
      X  : constant Du.Dual := A / C;
      Y  : constant Du.Dual := B / C;
      Sy : constant Du.Dual := Du.Sqrt (O + Y * Y);
      U  : constant Du.Dual := (Y * Y) / (O + Sy);
   begin
      return
        (Du.Arctan ((X * U) / (Sy + X * X)) + Du.Arctan (X / Sy) * (U / Sy))
        / (Two * Pi);
   end Rect_Perpendicular;

   function Signed_Corner_P (A, B, C : Du.Dual) return Du.Dual;
   function Signed_Corner_P (A, B, C : Du.Dual) return Du.Dual
   is (Rect_Perpendicular (Sign (A.V) * A, B, C) * Du.Const (Sign (A.V)));

   function Element_To_Perpendicular_Rectangle
     (A, B, C : Measured) return Uncertain_Result
   is
      M     : constant Du.Measured_Array := [A, B, C];
      Plain : constant Result :=
        Element_To_Perpendicular_Rectangle (A.Value, B.Value, C.Value);
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      return
        Du.Propagate
          (Plain,
           Rect_Perpendicular
             (Du.Var (A.Value, 1), Du.Var (B.Value, 2), Du.Var (C.Value, 3)),
           M,
           Positive_3,
           "a,b,c");
   end Element_To_Perpendicular_Rectangle;

   function Element_To_Sphere (R, D : Measured) return Uncertain_Result is
      M     : constant Du.Measured_Array := [R, D];
      Plain : constant Result := Element_To_Sphere (R.Value, D.Value);
      Q     : Du.Dual;
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      Q := Du.Var (R.Value, 1) / Du.Var (D.Value, 2);
      return
        Du.Propagate
          (Plain,
           Q * Q,
           M,
           [(Zero, D.Value), (R.Value, Max)],
           "r,d");
   end Element_To_Sphere;

   function Element_To_Perpendicular_Rectangle_Offset
     (D, Y0, Y1, Z0, Z1 : Measured) return Uncertain_Result
   is
      M     : constant Du.Measured_Array := [D, Y0, Y1, Z0, Z1];
      Plain : constant Result :=
        Element_To_Perpendicular_Rectangle_Offset
          (D.Value, Y0.Value, Y1.Value, Z0.Value, Z1.Value);
      Dd, Dy0, Dy1, Dz0, Dz1 : Du.Dual;
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      Dd := Du.Var (D.Value, 1);
      Dy0 := Du.Var (Y0.Value, 2);
      Dy1 := Du.Var (Y1.Value, 3);
      Dz0 := Du.Var (Z0.Value, 4);
      Dz1 := Du.Var (Z1.Value, 5);
      return
        Du.Propagate
          (Plain,
           ((Signed_Corner_P (Dy1, Dz1, Dd) - Signed_Corner_P (Dy0, Dz1, Dd))
            - Signed_Corner_P (Dy1, Dz0, Dd))
           + Signed_Corner_P (Dy0, Dz0, Dd),
           M,
           [(Zero, Max),
            (-Max, Y1.Value),
            (Y0.Value, Max),
            (Zero, Z1.Value),
            (Z0.Value, Max)],
           "d,y0,y1,z0,z1");
   end Element_To_Perpendicular_Rectangle_Offset;

   function Element_To_Parallel_Rectangle
     (A, B, C : Measured) return Uncertain_Result
   is
      M     : constant Du.Measured_Array := [A, B, C];
      Plain : constant Result :=
        Element_To_Parallel_Rectangle (A.Value, B.Value, C.Value);
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      return
        Du.Propagate
          (Plain,
           Rect_Parallel
             (Du.Var (A.Value, 1), Du.Var (B.Value, 2), Du.Var (C.Value, 3)),
           M,
           Positive_3,
           "a,b,c");
   end Element_To_Parallel_Rectangle;

   function Element_To_Coaxial_Disk (R, H : Measured) return Uncertain_Result
   is
      M     : constant Du.Measured_Array := [R, H];
      Plain : constant Result := Element_To_Coaxial_Disk (R.Value, H.Value);
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      declare
         Q : constant Du.Dual := Du.Var (R.Value, 1) / Du.Var (H.Value, 2);
         T : constant Du.Dual := Q * Q;
      begin
         return
           Du.Propagate
             (Plain,
              T / (Du.Const (One) + T),
              M,
              [1 .. 2 => (Zero, Max)],
              "r,h");
      end;
   end Element_To_Coaxial_Disk;

   function Element_To_Parallel_Rectangle_Offset
     (X0, X1, Y0, Y1, C : Measured) return Uncertain_Result
   is
      M     : constant Du.Measured_Array := [X0, X1, Y0, Y1, C];
      Plain : constant Result :=
        Element_To_Parallel_Rectangle_Offset
          (X0.Value, X1.Value, Y0.Value, Y1.Value, C.Value);
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      declare
         A0 : constant Du.Dual := Du.Var (X0.Value, 1);
         A1 : constant Du.Dual := Du.Var (X1.Value, 2);
         B0 : constant Du.Dual := Du.Var (Y0.Value, 3);
         B1 : constant Du.Dual := Du.Var (Y1.Value, 4);
         Cc : constant Du.Dual := Du.Var (C.Value, 5);
      begin
         return
           Du.Propagate
             (Plain,
              Signed_Corner_D (A1, B1, Cc)
              - Signed_Corner_D (A0, B1, Cc)
              - Signed_Corner_D (A1, B0, Cc)
              + Signed_Corner_D (A0, B0, Cc),
              M,
              [(-Max, X1.Value),
               (X0.Value, Max),
               (-Max, Y1.Value),
               (Y0.Value, Max),
               (Zero, Max)],
              "x0,x1,y0,y1,c");
      end;
   end Element_To_Parallel_Rectangle_Offset;

   function Disk_Offset_D (R, H, E : Du.Dual) return Du.Dual;
   function Disk_Offset_D (R, H, E : Du.Dual) return Du.Dual is
      Q  : constant Du.Dual := H * H + E * E;
      A  : constant Du.Dual := Q - R * R;
      Dm : constant Du.Dual := R - E;
      Sp : constant Du.Dual := R + E;
      S  : constant Du.Dual :=
        Du.Sqrt (H * H + Dm * Dm) * Du.Sqrt (H * H + Sp * Sp);
   begin
      return
        (if A.V >= Zero
         then (Two * (R * R) * (H * H)) / (S * (S + A))
         else (Du.Const (One) - A / S) * Du.Const (Half));
   end Disk_Offset_D;

   function Element_To_Parallel_Disk_Offset
     (R, H, E : Measured) return Uncertain_Result
   is
      M     : constant Du.Measured_Array := [R, H, E];
      Plain : constant Result :=
        Element_To_Parallel_Disk_Offset (R.Value, H.Value, E.Value);
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      return
        Du.Propagate
          (Plain,
           Disk_Offset_D
             (Du.Var (R.Value, 1), Du.Var (H.Value, 2), Du.Var (E.Value, 3)),
           M,
           Positive_3,
           "r,h,e");
   end Element_To_Parallel_Disk_Offset;

   function Element_To_Parallel_Annulus_Offset
     (R_Inner, R_Outer, H, E : Measured) return Uncertain_Result
   is
      M     : constant Du.Measured_Array := [R_Inner, R_Outer, H, E];
      Plain : constant Result :=
        Element_To_Parallel_Annulus_Offset
          (R_Inner.Value, R_Outer.Value, H.Value, E.Value);
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      declare
         Hh : constant Du.Dual := Du.Var (H.Value, 3);
         Ee : constant Du.Dual := Du.Var (E.Value, 4);
      begin
         return
           Du.Propagate
             (Plain,
              Disk_Offset_D (Du.Var (R_Outer.Value, 2), Hh, Ee)
              - Disk_Offset_D (Du.Var (R_Inner.Value, 1), Hh, Ee),
              M,
              [(Zero, R_Outer.Value),
               (R_Inner.Value, Max),
               (Zero, Max),
               (Zero, Max)],
              "r_inner,r_outer,h,e");
      end;
   end Element_To_Parallel_Annulus_Offset;
end Ricemath_Viewfactor.Generic_Real.Element_Views;
