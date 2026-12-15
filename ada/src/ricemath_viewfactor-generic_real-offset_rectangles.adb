--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use floating-point arithmetic.
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Viewfactor.Generic_Real.Stable_Math;

package body Ricemath_Viewfactor.Generic_Real.Offset_Rectangles
  with SPARK_Mode => Off
is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Stable is new Stable_Math;
   Quarter_64 : constant Long_Float := 0.25;
   function Check_Rect (Name : String; R : Rect) return Result;
   function Check_Rect (Name : String; R : Rect) return Result
   is (Check_Finite (Name, R.X0)
       and Check_Finite (Name, R.X1)
       and Check_Finite (Name, R.Y0)
       and Check_Finite (Name, R.Y1)
       and Require
             (R.X0 < R.X1 and R.Y0 < R.Y1,
              Name,
              "x0 must be less than x1 and y0 less than y1"));
   function Corner (X, Y : Real) return Real;
   function Corner (X, Y : Real) return Real is
      Hy : constant Real := Hypot (Y, One);
      Hx : constant Real := Hypot (X, One);
   begin
      return
        (X * Hy * Fn.Arctan (X / Hy) + Y * Hx * Fn.Arctan (Y / Hx))
        - Half * Stable.Log_1p (X * X + Y * Y);
   end Corner;
   function Perpendicular_Corner (X, Z, D : Real) return Real;
   function Perpendicular_Corner (X, Z, D : Real) return Real is
      R     : constant Real := Hypot (X, Z);
      Q     : constant Real := R * R + D * D;
      Angle : Real := Zero;
   begin
      if Q = Zero then
         return Zero;
      end if;
      if R /= Zero then
         Angle := R * D * Fn.Arctan (D / R);
      end if;
      return Real (Quarter_64) * (D * D - R * R) * Fn.Log (Q) + Angle;
   end Perpendicular_Corner;
   function Corner_Sum (R1, R2 : Rect; Scale : Real; P : Boolean) return Real;
   function Corner_Sum (R1, R2 : Rect; Scale : Real; P : Boolean) return Real
   is
      type Ends is array (0 .. 1) of Real;
      X           : constant Ends := [R1.X0, R1.X1];
      Y           : constant Ends := [R1.Y0, R1.Y1];
      U           : constant Ends := [R2.X0, R2.X1];
      V           : constant Ends := [R2.Y0, R2.Y1];
      Total, Term : Real := Zero;
   begin
      for I in X'Range loop
         for J in Y'Range loop
            for K in U'Range loop
               for M in V'Range loop
                  Term :=
                    (if P
                     then
                       Perpendicular_Corner
                         (X (I) / Scale,
                          U (K) / Scale,
                          (V (M) - Y (J)) / Scale)
                     else
                       Corner
                         ((U (K) - X (I)) / Scale, (V (M) - Y (J)) / Scale));
                  Total :=
                    (if (I + J + K + M) mod 2 = 0
                     then Total + Term
                     else Total - Term);
               end loop;
            end loop;
         end loop;
      end loop;
      return Total;
   end Corner_Sum;
   function Parallel_Rectangles_Offset (R1, R2 : Rect; Z : Real) return Result
   is
      Checks      : constant Result :=
        Check_Rect ("r1", R1)
        and Check_Rect ("r2", R2)
        and Check_Positive ("z", Z);
      Total, Area : Real;
   begin
      if Checks.Kind /= Success then
         return Checks;
      end if;
      Total := Corner_Sum (R1, R2, Z, False);
      Area := ((R1.X1 - R1.X0) / Z) * ((R1.Y1 - R1.Y0) / Z);
      return Finite_Value (Total / ((Two * Pi) * Area));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Finite_Value (Nan);
   end Parallel_Rectangles_Offset;
   function Perpendicular_Rectangles_Offset (R1, R2 : Rect) return Result is
      Checks             : constant Result :=
        Check_Rect ("r1", R1)
        and Check_Rect ("r2", R2)
        and Require (R1.X0 >= Zero, "r1", "x0 must be at least 0")
        and Require (R2.X0 >= Zero, "r2", "x0 must be at least 0");
      type Extents is array (1 .. 4) of Real;
      Lengths            : Extents;
      Scale, Total, Area : Real;
   begin
      if Checks.Kind /= Success then
         return Checks;
      end if;
      Lengths :=
        [R1.Y1 - R1.Y0,
         R2.Y1 - R2.Y0,
         abs (R2.Y1 - R1.Y0),
         abs (R2.Y0 - R1.Y1)];
      Scale := Real'Max (R1.X1, R2.X1);
      for Extent of Lengths loop
         if Extent > Scale then
            Scale := Extent;
         end if;
      end loop;
      Total := Corner_Sum (R1, R2, Scale, True);
      Area := ((R1.X1 - R1.X0) / Scale) * ((R1.Y1 - R1.Y0) / Scale);
      return Finite_Value (Total / ((Two * Pi) * Area));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Finite_Value (Nan);
   end Perpendicular_Rectangles_Offset;
end Ricemath_Viewfactor.Generic_Real.Offset_Rectangles;
