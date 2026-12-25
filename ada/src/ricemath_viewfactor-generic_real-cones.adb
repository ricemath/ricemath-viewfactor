--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use IEEE floating-point arithmetic.
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Viewfactor.Generic_Real.Disk_Pairs;
with Ricemath_Viewfactor.Generic_Real.Duals;

package body Ricemath_Viewfactor.Generic_Real.Cones
  with SPARK_Mode => Off
is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Disks is new Ricemath_Viewfactor.Generic_Real.Disk_Pairs;
   package Du is new Ricemath_Viewfactor.Generic_Real.Duals;
   use type Du.Dual;
   Half_Pi_Limit : constant Du.Limit_Array :=
     [1 => (Lo => Zero, Hi => Pi / Two)];
   Length_Limits : constant Du.Limit_Array := [1 .. 3 => (Zero, Max)];

   function Check_Half_Angle (Alpha : Real) return Result;
   function Check_Half_Angle (Alpha : Real) return Result
   is (Check_Positive ("half_angle", Alpha)
       and Require
             (Alpha < Pi / Two,
              "half_angle",
              "must be less than pi/2 radians"));

   function Cone_Lateral_To_Base (Half_Angle : Real) return Result is
      Checks : constant Result := Check_Half_Angle (Half_Angle);
   begin
      if Checks.Kind /= Success then
         return Checks;
      end if;
      return Finite_Value (Fn.Sin (Half_Angle));
   end Cone_Lateral_To_Base;

   function Cone_Lateral_To_Lateral (Half_Angle : Real) return Result is
      Checks : constant Result := Check_Half_Angle (Half_Angle);
   begin
      if Checks.Kind /= Success then
         return Checks;
      end if;
      return Finite_Value (One - Fn.Sin (Half_Angle));
   end Cone_Lateral_To_Lateral;

   --  F(end to lateral); the other end is checked by Coaxial_Disks.
   function Frustum_End_To_Lateral (R_End, R_Other, H : Real) return Result is
      Checks : constant Result :=
        Check_Positive ("r_end", R_End)
        and Check_Positive ("r_other", R_Other)
        and Check_Positive ("h", H);
   begin
      if Checks.Kind /= Success then
         return Checks;
      end if;
      declare
         To_Other : constant Result := Disks.Coaxial_Disks (R_End, R_Other, H);
      begin
         if To_Other.Kind /= Success then
            return To_Other;
         end if;
         return Finite_Value (One - To_Other.Value);
      end;
   end Frustum_End_To_Lateral;

   function Lateral_Sum (R1, R2, H : Real) return Real;
   function Lateral_Sum (R1, R2, H : Real) return Real
   is ((R1 + R2) * Hypot (H, R1 - R2));

   function Frustum_Lateral_To_End (R_End, R_Other, H : Real) return Result is
      E : constant Result := Frustum_End_To_Lateral (R_End, R_Other, H);
   begin
      if E.Kind /= Success then
         return E;
      end if;
      return
        Finite_Value
          (R_End * R_End * E.Value / Lateral_Sum (R_End, R_Other, H));
   end Frustum_Lateral_To_End;

   function Frustum_Lateral_To_Lateral (R1, R2, H : Real) return Result is
      E1 : constant Result := Frustum_End_To_Lateral (R1, R2, H);
   begin
      if E1.Kind /= Success then
         return E1;
      end if;
      declare
         E2 : constant Result := Frustum_End_To_Lateral (R2, R1, H);
      begin
         if E2.Kind /= Success then
            return E2;
         end if;
         return
           Finite_Value
             (One
              - (R1 * R1 * E1.Value + R2 * R2 * E2.Value)
                / Lateral_Sum (R1, R2, H));
      end;
   end Frustum_Lateral_To_Lateral;

   --  Derivatives come from Dual arithmetic on the closed forms.
   function Cone_Lateral_To_Base
     (Half_Angle : Measured) return Uncertain_Result
   is
      X     : constant Du.Measured_Array := [1 => Half_Angle];
      Plain : constant Result := Cone_Lateral_To_Base (Half_Angle.Value);
   begin
      if not Du.Can_Propagate (X, Plain) then
         return Du.Early_Failure (X, Plain);
      end if;
      return
        Du.Propagate
          (Plain,
           Du.Sin (Du.Var (Half_Angle.Value, 1)),
           X,
           Half_Pi_Limit,
           "half_angle");
   end Cone_Lateral_To_Base;

   function Cone_Lateral_To_Lateral
     (Half_Angle : Measured) return Uncertain_Result
   is
      X     : constant Du.Measured_Array := [1 => Half_Angle];
      Plain : constant Result := Cone_Lateral_To_Lateral (Half_Angle.Value);
   begin
      if not Du.Can_Propagate (X, Plain) then
         return Du.Early_Failure (X, Plain);
      end if;
      return
        Du.Propagate
          (Plain,
           One - Du.Sin (Du.Var (Half_Angle.Value, 1)),
           X,
           Half_Pi_Limit,
           "half_angle");
   end Cone_Lateral_To_Lateral;

   --  (F(end to lateral), (r_end + r_other) * slant) with derivatives.
   procedure Parts (E, Lateral : out Du.Dual; R_End, R_Other, H : Du.Dual);
   procedure Parts (E, Lateral : out Du.Dual; R_End, R_Other, H : Du.Dual) is
      Dr : constant Du.Dual := R_End - R_Other;
   begin
      E := Du.Const (One) - Du.Disk (R_End, R_Other, H);
      Lateral := (R_End + R_Other) * Du.Sqrt (H * H + Dr * Dr);
   end Parts;

   function Frustum_End_To_Lateral
     (R_End, R_Other, H : Measured) return Uncertain_Result
   is
      X     : constant Du.Measured_Array := [R_End, R_Other, H];
      Plain : constant Result :=
        Frustum_End_To_Lateral (R_End.Value, R_Other.Value, H.Value);
      E, L  : Du.Dual;
   begin
      if not Du.Can_Propagate (X, Plain) then
         return Du.Early_Failure (X, Plain);
      end if;
      Parts
        (E,
         L,
         Du.Var (R_End.Value, 1),
         Du.Var (R_Other.Value, 2),
         Du.Var (H.Value, 3));
      return Du.Propagate (Plain, E, X, Length_Limits, "r_end,r_other,h");
   end Frustum_End_To_Lateral;

   function Frustum_Lateral_To_End
     (R_End, R_Other, H : Measured) return Uncertain_Result
   is
      X     : constant Du.Measured_Array := [R_End, R_Other, H];
      Plain : constant Result :=
        Frustum_Lateral_To_End (R_End.Value, R_Other.Value, H.Value);
      E, L  : Du.Dual;
      Re    : constant Du.Dual := Du.Var (R_End.Value, 1);
   begin
      if not Du.Can_Propagate (X, Plain) then
         return Du.Early_Failure (X, Plain);
      end if;
      Parts (E, L, Re, Du.Var (R_Other.Value, 2), Du.Var (H.Value, 3));
      return
        Du.Propagate
          (Plain, Re * Re * E / L, X, Length_Limits, "r_end,r_other,h");
   end Frustum_Lateral_To_End;

   function Frustum_Lateral_To_Lateral
     (R1, R2, H : Measured) return Uncertain_Result
   is
      X         : constant Du.Measured_Array := [R1, R2, H];
      Plain     : constant Result :=
        Frustum_Lateral_To_Lateral (R1.Value, R2.Value, H.Value);
      E1, E2, L : Du.Dual;
      A         : constant Du.Dual := Du.Var (R1.Value, 1);
      B         : constant Du.Dual := Du.Var (R2.Value, 2);
      Hh        : constant Du.Dual := Du.Var (H.Value, 3);
      Unused    : Du.Dual;
   begin
      if not Du.Can_Propagate (X, Plain) then
         return Du.Early_Failure (X, Plain);
      end if;
      Parts (E1, L, A, B, Hh);
      Parts (E2, Unused, B, A, Hh);
      return
        Du.Propagate
          (Plain,
           Du.Const (One) - (A * A * E1 + B * B * E2) / L,
           X,
           Length_Limits,
           "r1,r2,h");
   end Frustum_Lateral_To_Lateral;
end Ricemath_Viewfactor.Generic_Real.Cones;
