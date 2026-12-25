--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use floating-point arithmetic.

with Ricemath_Viewfactor.Generic_Real.Duals;

package body Ricemath_Viewfactor.Generic_Real.Offset_Rectangles
  with SPARK_Mode => Off
is
   use Fn;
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
        (X * Hy * Arctan (X / Hy) + Y * Hx * Arctan (Y / Hx))
        - Half * Log_1p (X * X + Y * Y);
   end Corner;
   function Perp_Corner (X, Z, D : Real) return Real;
   function Perp_Corner (X, Z, D : Real) return Real is
      R     : constant Real := Hypot (X, Z);
      Q     : constant Real := R * R + D * D;
      Value : Real;
   begin
      if Q = Zero then
         return Zero;
      end if;
      Value := (if R = Zero then Zero else R * D * Arctan (D / R));
      return Quarter * (D * D - R * R) * Log (Q) + Value;
   end Perp_Corner;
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
      --  Decode corners in i/j/k/m order.
      for N in 0 .. 15 loop
         Term :=
           (if P
            then
              Perp_Corner
                (X (N / 8) / Scale,
                 U ((N / 2) mod 2) / Scale,
                 (V (N mod 2) - Y ((N / 4) mod 2)) / Scale)
            else
              Corner
                ((U ((N / 2) mod 2) - X (N / 8)) / Scale,
                 (V (N mod 2) - Y ((N / 4) mod 2)) / Scale));
         Total :=
           (if (N / 8 + N / 4 + N / 2 + N) mod 2 = 0
            then Total + Term
            else Total - Term);
      end loop;
      return Total;
   end Corner_Sum;
   function View (R1, R2 : Rect; Z : Real; P : Boolean) return Result;
   function View (R1, R2 : Rect; Z : Real; P : Boolean) return Result is
      Checks      : constant Result :=
        Check_Rect ("r1", R1)
        and Check_Rect ("r2", R2)
        and (if P
             then
               Require (R1.X0 >= Zero, "r1", "x0 must be at least 0")
               and Require (R2.X0 >= Zero, "r2", "x0 must be at least 0")
             else Check_Positive ("z", Z));
      Scale       : Real := Z;
      Total, Area : Real;
   begin
      if Checks.Kind /= Success then
         return Checks;
      end if;
      if P then
         Scale := Real'Max (R1.X1, R2.X1);
         Scale := Real'Max (Scale, R1.Y1 - R1.Y0);
         Scale := Real'Max (Scale, R2.Y1 - R2.Y0);
         Scale := Real'Max (Scale, abs (R2.Y1 - R1.Y0));
         Scale := Real'Max (Scale, abs (R2.Y0 - R1.Y1));
      end if;
      Total := Corner_Sum (R1, R2, Scale, P);
      Area := ((R1.X1 - R1.X0) / Scale) * ((R1.Y1 - R1.Y0) / Scale);
      return Finite_Value (Total / ((Two * Pi) * Area));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Finite_Value (Nan);
   end View;
   function Parallel_Rectangles_Offset (R1, R2 : Rect; Z : Real) return Result
   is (View (R1, R2, Z, False));
   function Perpendicular_Rectangles_Offset (R1, R2 : Rect) return Result
   is (View (R1, R2, One, True));

   package Du is new Ricemath_Viewfactor.Generic_Real.Duals;
   use type Du.Dual;

   function Corner_D (X, Y : Du.Dual) return Du.Dual;
   function Corner_D (X, Y : Du.Dual) return Du.Dual is
      O  : constant Du.Dual := Du.Const (One);
      Hy : constant Du.Dual := Du.Sqrt (Y * Y + O);
      Hx : constant Du.Dual := Du.Sqrt (X * X + O);
   begin
      return
        (X * Hy * Du.Arctan (X / Hy) + Y * Hx * Du.Arctan (Y / Hx))
        - Half * Du.Log ((O + X * X) + Y * Y);
   end Corner_D;

   function Parallel_Rectangles_Offset
     (R1, R2 : Measured_Rect; Z : Measured) return Uncertain_Result
   is
      M     : constant Du.Measured_Array :=
        [R1.X0, R1.X1, R1.Y0, R1.Y1, R2.X0, R2.X1, R2.Y0, R2.Y1, Z];
      Plain : constant Result :=
        Parallel_Rectangles_Offset
          ((R1.X0.Value, R1.X1.Value, R1.Y0.Value, R1.Y1.Value),
           (R2.X0.Value, R2.X1.Value, R2.Y0.Value, R2.Y1.Value),
           Z.Value);
      Dz    : Du.Dual;
      Total : Du.Dual := Du.Const (Zero);
      Area  : Du.Dual;
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      Dz := Du.Var (Z.Value, 9);
      declare
         type Pair is array (0 .. 1) of Du.Dual;
         Rx1 : constant Pair :=
           [Du.Var (R1.X0.Value, 1), Du.Var (R1.X1.Value, 2)];
         Ry1 : constant Pair :=
           [Du.Var (R1.Y0.Value, 3), Du.Var (R1.Y1.Value, 4)];
         Rx2 : constant Pair :=
           [Du.Var (R2.X0.Value, 5), Du.Var (R2.X1.Value, 6)];
         Ry2 : constant Pair :=
           [Du.Var (R2.Y0.Value, 7), Du.Var (R2.Y1.Value, 8)];
         G   : Du.Dual;
      begin
         for I in Pair'Range loop
            for J in Pair'Range loop
               for K in Pair'Range loop
                  for L in Pair'Range loop
                     G :=
                       Corner_D
                         ((Rx2 (K) - Rx1 (I)) / Dz, (Ry2 (L) - Ry1 (J)) / Dz);
                     if (I + J + K + L) mod 2 = 0 then
                        Total := Total + G;
                     else
                        Total := Total - G;
                     end if;
                  end loop;
               end loop;
            end loop;
         end loop;
         Area := ((Rx1 (1) - Rx1 (0)) / Dz) * ((Ry1 (1) - Ry1 (0)) / Dz);
      end;
      return
        Du.Propagate
          (Plain,
           Total / ((Two * Pi) * Area),
           M,
           [(-Max, R1.X1.Value),
            (R1.X0.Value, Max),
            (-Max, R1.Y1.Value),
            (R1.Y0.Value, Max),
            (-Max, R2.X1.Value),
            (R2.X0.Value, Max),
            (-Max, R2.Y1.Value),
            (R2.Y0.Value, Max),
            (Zero, Max)],
           "r1_x0,r1_x1,r1_y0,r1_y1,r2_x0,r2_x1,r2_y0,r2_y1,z");
   end Parallel_Rectangles_Offset;
   --  Perpendicular corner primitive in Dual arithmetic. The partials are
   --  written out so that r = 0 and q = 0 keep the limits of the Rust core:
   --  both partials are 0 at q = 0, and dr/dx = dr/dz = 1 at r = 0.
   function Perp_Corner_D (X, Z, D : Du.Dual) return Du.Dual;
   function Perp_Corner_D (X, Z, D : Du.Dual) return Du.Dual is
      R   : constant Real := Hypot (X.V, Z.V);
      Q   : constant Real := R * R + D.V * D.V;
      Lq  : Real;
      Atn : Real;
      Hr  : Real;
      Hd  : Real;
      Rx  : Real := One;
      Rz  : Real := One;
      Dr  : Du.Dual;
      Dh  : Du.Dual;
   begin
      if Q = Zero then
         return Du.Const (Zero);
      end if;
      Lq := Log (Q);
      if R = Zero then
         Atn :=
           (if D.V > Zero
            then Pi / Two
            elsif D.V < Zero
            then -Pi / Two
            else Zero);
      else
         Atn := Arctan (D.V / R);
         Rx := X.V / R;
         Rz := Z.V / R;
      end if;
      Hr :=
        -Half * R * Lq
        + Half * (D.V * D.V - R * R) * R / Q
        + D.V * Atn
        - R * D.V * D.V / Q;
      Hd :=
        Half
        * D.V
        * Lq
        + Half * (D.V * D.V - R * R) * D.V / Q
        + R * Atn
        + R * R * D.V / Q;
      Dr := Rx * X + Rz * Z;
      Dh := Hr * Dr + Hd * D;
      return
        Du.Dual'
          (V =>
             Quarter
             * (D.V * D.V - R * R)
             * Lq
             + (if R = Zero then Zero else R * D.V * Atn),
           G => Dh.G);
   end Perp_Corner_D;

   function Perpendicular_Rectangles_Offset
     (R1, R2 : Measured_Rect) return Uncertain_Result
   is
      M     : constant Du.Measured_Array :=
        [R1.X0, R1.X1, R1.Y0, R1.Y1, R2.X0, R2.X1, R2.Y0, R2.Y1];
      Pr1   : constant Rect :=
        (R1.X0.Value, R1.X1.Value, R1.Y0.Value, R1.Y1.Value);
      Pr2   : constant Rect :=
        (R2.X0.Value, R2.X1.Value, R2.Y0.Value, R2.Y1.Value);
      Plain : constant Result := Perpendicular_Rectangles_Offset (Pr1, Pr2);
      Total : Du.Dual := Du.Const (Zero);
      Area  : Du.Dual;
      Scale : Real;
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      Scale := Real'Max (Pr1.X1, Pr2.X1);
      Scale := Real'Max (Scale, Pr1.Y1 - Pr1.Y0);
      Scale := Real'Max (Scale, Pr2.Y1 - Pr2.Y0);
      Scale := Real'Max (Scale, abs (Pr2.Y1 - Pr1.Y0));
      Scale := Real'Max (Scale, abs (Pr2.Y0 - Pr1.Y1));
      declare
         type Pair is array (0 .. 1) of Du.Dual;
         Rx1 : constant Pair :=
           [Du.Var (R1.X0.Value, 1) / Scale, Du.Var (R1.X1.Value, 2) / Scale];
         Ry1 : constant Pair :=
           [Du.Var (R1.Y0.Value, 3) / Scale, Du.Var (R1.Y1.Value, 4) / Scale];
         Rx2 : constant Pair :=
           [Du.Var (R2.X0.Value, 5) / Scale, Du.Var (R2.X1.Value, 6) / Scale];
         Ry2 : constant Pair :=
           [Du.Var (R2.Y0.Value, 7) / Scale, Du.Var (R2.Y1.Value, 8) / Scale];
         G   : Du.Dual;
      begin
         for I in Pair'Range loop
            for J in Pair'Range loop
               for K in Pair'Range loop
                  for L in Pair'Range loop
                     G := Perp_Corner_D (Rx1 (I), Rx2 (K), Ry2 (L) - Ry1 (J));
                     if (I + J + K + L) mod 2 = 0 then
                        Total := Total + G;
                     else
                        Total := Total - G;
                     end if;
                  end loop;
               end loop;
            end loop;
         end loop;
         Area := (Rx1 (1) - Rx1 (0)) * (Ry1 (1) - Ry1 (0));
      end;
      return
        Du.Propagate
          (Plain,
           Total / ((Two * Pi) * Area),
           M,
           [(Zero, Pr1.X1),
            (Pr1.X0, Max),
            (-Max, Pr1.Y1),
            (Pr1.Y0, Max),
            (Zero, Pr2.X1),
            (Pr2.X0, Max),
            (-Max, Pr2.Y1),
            (Pr2.Y0, Max)],
           "r1_x0,r1_x1,r1_y0,r1_y1,r2_x0,r2_x1,r2_y0,r2_y1");
   end Perpendicular_Rectangles_Offset;
end Ricemath_Viewfactor.Generic_Real.Offset_Rectangles;
