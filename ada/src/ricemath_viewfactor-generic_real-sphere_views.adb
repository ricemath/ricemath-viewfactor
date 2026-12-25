--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use IEEE floating-point arithmetic.

with Ricemath_Viewfactor.Generic_Real.Duals;

package body Ricemath_Viewfactor.Generic_Real.Sphere_Views
  with SPARK_Mode => Off
is
   Four_64 : constant Long_Float := 4.0;
   function Corner (A, B, H : Real) return Result
   is (declare
         X : constant Real := A / H;
         Y : constant Real := B / H;
         S : constant Real := Fn.Sqrt ((One + X * X) + Y * Y);
       begin
         Finite_Value (Fn.Arctan ((X * Y) / S) / (Real (Four_64) * Pi)));
   function Sphere_To_Coaxial_Disk (R, H : Real) return Result is
      Check : constant Result :=
        Check_Positive ("r", R) and Check_Positive ("h", H);
      X, S  : Real;
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      X := R / H;
      S := Fn.Sqrt (One + X * X);
      return Finite_Value (X * X / (S * (One + S)) * Half);
   end Sphere_To_Coaxial_Disk;
   function Sphere_To_Rectangle_Corner (A, B, H : Real) return Result is
      Check : constant Result :=
        Check_Positive ("a", A)
        and Check_Positive ("b", B)
        and Check_Positive ("h", H);
   begin
      return (if Check.Kind /= Success then Check else Corner (A, B, H));
   end Sphere_To_Rectangle_Corner;
   function Concentric_Spheres (R_Inner, R_Outer : Real) return Result is
      Check : constant Result :=
        Check_Annulus (R_Inner, R_Outer, "r_inner", "r_outer", True);
      T     : Real;
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      T := R_Inner / R_Outer;
      return Finite_Value (T * T);
   end Concentric_Spheres;
   function Sphere_To_Parallel_Rectangle_Offset
     (X0, X1, Y0, Y1, H : Real) return Result
   is
      Check  : constant Result :=
        Check_Finite ("x0", X0)
        and Check_Finite ("x1", X1)
        and Require (X0 < X1, "x1", "must be greater than x0")
        and Check_Finite ("y0", Y0)
        and Check_Finite ("y1", Y1)
        and Require (Y0 < Y1, "y1", "must be greater than y0")
        and Check_Positive ("h", H);
      type Bounds is array (1 .. 4) of Point;
      P      : constant Bounds :=
        [[X1, Y1, Zero], [X0, Y1, Zero], [X1, Y0, Zero], [X0, Y0, Zero]];
      type Corners is array (1 .. 4) of Real;
      Values : Corners;
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      for I in P'Range loop
         declare
            C : constant Result := Corner (P (I) (1), P (I) (2), H);
         begin
            if C.Kind /= Success then
               return C;
            end if;
            Values (I) := C.Value;
         end;
      end loop;
      return Finite_Value (Values (1) - Values (2) - Values (3) + Values (4));
   end Sphere_To_Parallel_Rectangle_Offset;
   function Sphere_To_Coaxial_Annulus
     (R_Inner, R_Outer, H : Real) return Result
   is
      Check                              : constant Result :=
        Check_Annulus (R_Inner, R_Outer, "r_inner", "r_outer")
        and Check_Positive ("h", H);
      Scale, Ri, Ro, Hs, Si, So, Delta_R : Real;
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      Scale := Real'Max (H, R_Outer);
      Ri := R_Inner / Scale;
      Ro := R_Outer / Scale;
      Hs := H / Scale;
      Si := Hypot (Hs, Ri);
      So := Hypot (Hs, Ro);
      Delta_R := (R_Outer - R_Inner) / Scale;
      return
        Finite_Value (Hs * Delta_R * (Ro + Ri) / (Two * Si * So * (Si + So)));
   end Sphere_To_Coaxial_Annulus;
   function Dot (A, B : Point) return Real
   is ((A (1) * B (1) + A (2) * B (2)) + A (3) * B (3));
   function Normalize (P : Point) return Point
   is (declare
         Scale : constant Real :=
           Real'Max (abs P (1), Real'Max (abs P (2), abs P (3)));
       begin
         (if Scale = Zero
          then [others => Zero]
          else [P (1) / Scale, P (2) / Scale, P (3) / Scale]));
   function Norm (P : Point) return Real
   is (Hypot (Hypot (P (1), P (2)), P (3)));
   function Sphere_To_Triangle (P0, P1, P2 : Point) return Result is
      type Vertices is array (1 .. 3) of Point;
      P                  : constant Vertices := [P0, P1, P2];
      Names              : constant array (1 .. 3) of String (1 .. 2) :=
        ["p0", "p1", "p2"];
      A, B, C, Cross     : Point;
      Triple, Na, Nb, Nc : Real;
   begin
      for I in P'Range loop
         for V of P (I) loop
            declare
               Check : constant Result := Check_Finite (Names (I), V);
            begin
               if Check.Kind /= Success then
                  return Check;
               end if;
            end;
         end loop;
      end loop;
      A := Normalize (P0);
      B := Normalize (P1);
      C := Normalize (P2);
      Cross :=
        [B (2) * C (3) - B (3) * C (2),
         B (3) * C (1) - B (1) * C (3),
         B (1) * C (2) - B (2) * C (1)];
      Triple := abs Dot (A, Cross);
      if not (Triple > Zero) then
         return Invalid ("p0", "plane passes through center");
      end if;
      Na := Norm (A);
      Nb := Norm (B);
      Nc := Norm (C);
      return
        Finite_Value
          (Fn.Arctan
             (Triple,
              ((Na * Nb * Nc + Dot (A, B) * Nc) + Dot (A, C) * Nb)
              + Dot (B, C) * Na)
           / (Two * Pi));
   end Sphere_To_Triangle;

   package Du is new Ricemath_Viewfactor.Generic_Real.Duals;
   use type Du.Dual;

   function Concentric_Spheres
     (R_Inner, R_Outer : Measured) return Uncertain_Result
   is
      M     : constant Du.Measured_Array := [R_Inner, R_Outer];
      Plain : constant Result :=
        Concentric_Spheres (R_Inner.Value, R_Outer.Value);
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      declare
         T : constant Du.Dual :=
           Du.Var (R_Inner.Value, 1) / Du.Var (R_Outer.Value, 2);
      begin
         return
           Du.Propagate
             (Plain,
              T * T,
              M,
              [(Zero, R_Outer.Value), (R_Inner.Value, Max)],
              "r_inner,r_outer");
      end;
   end Concentric_Spheres;

   function Corner_D (X, Y, H : Du.Dual) return Du.Dual;
   function Corner_D (X, Y, H : Du.Dual) return Du.Dual is
      Xh : constant Du.Dual := X / H;
      Yh : constant Du.Dual := Y / H;
   begin
      return
        (One / (Real (Four_64) * Pi))
        * Du.Arctan
            ((Xh * Yh) / Du.Sqrt ((Du.Const (One) + Xh * Xh) + Yh * Yh));
   end Corner_D;

   function Sphere_To_Coaxial_Disk (R, H : Measured) return Uncertain_Result is
      M     : constant Du.Measured_Array := [R, H];
      Plain : constant Result := Sphere_To_Coaxial_Disk (R.Value, H.Value);
      Q, S  : Du.Dual;
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      Q := Du.Var (R.Value, 1) / Du.Var (H.Value, 2);
      S := Du.Sqrt (Du.Const (One) + Q * Q);
      return
        Du.Propagate
          (Plain,
           Half * ((Q * Q) / (S * (Du.Const (One) + S))),
           M,
           [1 .. 2 => (Zero, Max)],
           "r,h");
   end Sphere_To_Coaxial_Disk;

   function Sphere_To_Rectangle_Corner
     (A, B, H : Measured) return Uncertain_Result
   is
      M     : constant Du.Measured_Array := [A, B, H];
      Plain : constant Result :=
        Sphere_To_Rectangle_Corner (A.Value, B.Value, H.Value);
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      return
        Du.Propagate
          (Plain,
           Corner_D
             (Du.Var (A.Value, 1), Du.Var (B.Value, 2), Du.Var (H.Value, 3)),
           M,
           [1 .. 3 => (Zero, Max)],
           "a,b,h");
   end Sphere_To_Rectangle_Corner;

   function Sphere_To_Parallel_Rectangle_Offset
     (X0, X1, Y0, Y1, H : Measured) return Uncertain_Result
   is
      M                      : constant Du.Measured_Array :=
        [X0, X1, Y0, Y1, H];
      Plain                  : constant Result :=
        Sphere_To_Parallel_Rectangle_Offset
          (X0.Value, X1.Value, Y0.Value, Y1.Value, H.Value);
      Dx0, Dx1, Dy0, Dy1, Dh : Du.Dual;
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      Dx0 := Du.Var (X0.Value, 1);
      Dx1 := Du.Var (X1.Value, 2);
      Dy0 := Du.Var (Y0.Value, 3);
      Dy1 := Du.Var (Y1.Value, 4);
      Dh := Du.Var (H.Value, 5);
      return
        Du.Propagate
          (Plain,
           ((Corner_D (Dx1, Dy1, Dh) - Corner_D (Dx0, Dy1, Dh))
            - Corner_D (Dx1, Dy0, Dh))
           + Corner_D (Dx0, Dy0, Dh),
           M,
           [(-Max, X1.Value),
            (X0.Value, Max),
            (-Max, Y1.Value),
            (Y0.Value, Max),
            (Zero, Max)],
           "x0,x1,y0,y1,h");
   end Sphere_To_Parallel_Rectangle_Offset;

   function Sphere_To_Coaxial_Annulus
     (R_Inner, R_Outer, H : Measured) return Uncertain_Result
   is
      M                  : constant Du.Measured_Array := [R_Inner, R_Outer, H];
      Plain              : constant Result :=
        Sphere_To_Coaxial_Annulus (R_Inner.Value, R_Outer.Value, H.Value);
      Ri, Ro, Dh, Si, So : Du.Dual;
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      Ri := Du.Var (R_Inner.Value, 1);
      Ro := Du.Var (R_Outer.Value, 2);
      Dh := Du.Var (H.Value, 3);
      Si := Du.Hypot (Dh, Ri);
      So := Du.Hypot (Dh, Ro);
      return
        Du.Propagate
          (Plain,
           (Dh * (Ro - Ri) * (Ro + Ri)) / (Two * Si * So * (Si + So)),
           M,
           [(Zero, R_Outer.Value), (R_Inner.Value, Max), (Zero, Max)],
           "r_inner,r_outer,h");
   end Sphere_To_Coaxial_Annulus;
end Ricemath_Viewfactor.Generic_Real.Sphere_Views;
