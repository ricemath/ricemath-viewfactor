--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use IEEE floating-point arithmetic.

with Ricemath_Viewfactor.Generic_Real.Duals;

package body Ricemath_Viewfactor.Generic_Real.Strips_2D
  with SPARK_Mode => Off
is
   Half_64 : constant Long_Float := 0.5;
   Four_64 : constant Long_Float := 4.0;
   function Crossed_Strings (Crossed, Uncrossed, W1 : Real) return Result is
      Check : constant Result :=
        Check_Positive ("crossed", Crossed)
        and Check_Positive ("uncrossed", Uncrossed)
        and Check_Positive ("w1", W1);
      F     : Real;
      Text  : constant String :=
        "the crossed-strings result is outside [0, 1]";
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      F := (Crossed - Uncrossed) / (Two * W1);
      if F < Zero or else F > One then
         return (No_Value, 0, Text'Length, (No_Value, 0, Text'Length, Text));
      end if;
      return Finite_Value (F);
   end Crossed_Strings;
   function Parallel_Strips (W, H : Real) return Result is
      Check : constant Result :=
        Check_Positive ("w", W) and Check_Positive ("h", H);
      X     : Real;
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      X := H / W;
      return Finite_Value (One / (Hypot (One, X) + X));
   end Parallel_Strips;
   function Strips_Common_Edge (W1, W2, Angle : Real) return Result is
      Check                : constant Result :=
        Check_Positive ("w1", W1)
        and Check_Positive ("w2", W2)
        and Check_Finite ("angle", Angle)
        and Require
              (Angle > Zero and then Angle < Pi,
               "angle",
               "must be greater than 0 and less than pi");
      V, A, Cs, Sn, Dv, Cc : Real;
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      V := W2 / W1;
      A := Angle * Real (Half_64);
      Cs := Fn.Cos (A);
      Sn := Fn.Sin (A);
      Dv := One - V;
      Cc := Fn.Sqrt (Dv * Dv + (Real (Four_64) * V) * (Sn * Sn));
      return Finite_Value ((Two * V * (Cs * Cs)) / ((One + V) + Cc));
   end Strips_Common_Edge;
   function Parallel_Strips_Offset (W1, W2, S, H : Real) return Result is
      Check          : constant Result :=
        Check_Positive ("w1", W1)
        and Check_Positive ("w2", W2)
        and Check_Finite ("s", S)
        and Check_Positive ("h", H);
      Cross, Uncross : Real;
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      Cross := Hypot (S + W2, H) + Hypot (S - W1, H);
      Uncross := Hypot (S, H) + Hypot ((S + W2) - W1, H);
      return Finite_Value ((Cross - Uncross) / (Two * W1));
   end Parallel_Strips_Offset;

   package Du is new Ricemath_Viewfactor.Generic_Real.Duals;
   use type Du.Dual;

   function Crossed_Strings
     (Crossed, Uncrossed, W1 : Measured) return Uncertain_Result
   is
      M     : constant Du.Measured_Array := [Crossed, Uncrossed, W1];
      Plain : constant Result :=
        Crossed_Strings (Crossed.Value, Uncrossed.Value, W1.Value);
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      return
        Du.Propagate
          (Plain,
           (Du.Var (Crossed.Value, 1) - Du.Var (Uncrossed.Value, 2))
           / (Two * Du.Var (W1.Value, 3)),
           M,
           [1 .. 3 => (Zero, Max)],
           "crossed,uncrossed,w1");
   end Crossed_Strings;

   function Parallel_Strips (W, H : Measured) return Uncertain_Result is
      M     : constant Du.Measured_Array := [W, H];
      Plain : constant Result := Parallel_Strips (W.Value, H.Value);
      X     : Du.Dual;
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      X := Du.Var (H.Value, 2) / Du.Var (W.Value, 1);
      return
        Du.Propagate
          (Plain,
           Du.Const (One) / (Du.Hypot (Du.Const (One), X) + X),
           M,
           [1 .. 2 => (Zero, Max)],
           "w,h");
   end Parallel_Strips;

   function Strips_Common_Edge
     (W1, W2, Angle : Measured) return Uncertain_Result
   is
      M                    : constant Du.Measured_Array := [W1, W2, Angle];
      Plain                : constant Result :=
        Strips_Common_Edge (W1.Value, W2.Value, Angle.Value);
      V, A, Cs, Sn, Dv, Cc : Du.Dual;
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      V := Du.Var (W2.Value, 2) / Du.Var (W1.Value, 1);
      A := Real (Half_64) * Du.Var (Angle.Value, 3);
      Cs := Du.Cos (A);
      Sn := Du.Sin (A);
      Dv := Du.Const (One) - V;
      Cc := Du.Sqrt (Dv * Dv + (Real (Four_64) * V) * (Sn * Sn));
      return
        Du.Propagate
          (Plain,
           (Two * V * (Cs * Cs)) / ((Du.Const (One) + V) + Cc),
           M,
           [(Zero, Max), (Zero, Max), (Zero, Pi)],
           "w1,w2,angle");
   end Strips_Common_Edge;

   function Parallel_Strips_Offset
     (W1, W2, S, H : Measured) return Uncertain_Result
   is
      M                                : constant Du.Measured_Array :=
        [W1, W2, S, H];
      Plain                            : constant Result :=
        Parallel_Strips_Offset (W1.Value, W2.Value, S.Value, H.Value);
      Dw1, Dw2, Ds, Dh, Cross, Uncross : Du.Dual;
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      Dw1 := Du.Var (W1.Value, 1);
      Dw2 := Du.Var (W2.Value, 2);
      Ds := Du.Var (S.Value, 3);
      Dh := Du.Var (H.Value, 4);
      Cross := Du.Hypot (Ds + Dw2, Dh) + Du.Hypot (Ds - Dw1, Dh);
      Uncross := Du.Hypot (Ds, Dh) + Du.Hypot ((Ds + Dw2) - Dw1, Dh);
      return
        Du.Propagate
          (Plain,
           (Cross - Uncross) / (Two * Dw1),
           M,
           [(Zero, Max), (Zero, Max), (-Max, Max), (Zero, Max)],
           "w1,w2,s,h");
   end Parallel_Strips_Offset;
end Ricemath_Viewfactor.Generic_Real.Strips_2D;
