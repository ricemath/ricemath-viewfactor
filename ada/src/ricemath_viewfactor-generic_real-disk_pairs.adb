--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use IEEE floating-point arithmetic.
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Viewfactor.Generic_Real.Disk_Pairs
  with SPARK_Mode => Off
is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Disk (R1, R2, H : Real) return Real;
   function Disk (R1, R2, H : Real) return Real is
      X1   : constant Real := R1 / H;
      X2   : constant Real := R2 / H;
      Dm   : constant Real := X1 - X2;
      Sp   : constant Real := X1 + X2;
      Root : constant Real :=
        Fn.Sqrt (One + Dm * Dm) * Fn.Sqrt (One + Sp * Sp);
   begin
      return (Two * X2 * X2) / (((One + X1 * X1) + X2 * X2) + Root);
   end Disk;
   function Coaxial_Disks (R1, R2, H : Real) return Result is
      Checks : constant Result :=
        Check_Positive ("r1", R1)
        and Check_Positive ("r2", R2)
        and Check_Positive ("h", H);
   begin
      if Checks.Kind /= Success then
         return Checks;
      end if;
      return Finite_Value (Disk (R1, R2, H));
   end Coaxial_Disks;
   function Disk_To_Coaxial_Annulus
     (R1, R_Inner, R_Outer, H : Real) return Result
   is
      Checks : constant Result :=
        Check_Positive ("r1", R1)
        and Check_Non_Negative ("r_inner", R_Inner)
        and Check_Positive ("r_outer", R_Outer)
        and Require
              (R_Outer > R_Inner, "r_outer", "must be greater than r_inner")
        and Check_Positive ("h", H);
      Inner  : Real := Zero;
   begin
      if Checks.Kind /= Success then
         return Checks;
      end if;
      if R_Inner > Zero then
         Inner := Disk (R1, R_Inner, H);
      end if;
      return Finite_Value (Disk (R1, R_Outer, H) - Inner);
   end Disk_To_Coaxial_Annulus;
   function Annulus_To_Coaxial_Disk
     (R_Inner, R_Outer, R2, H : Real) return Result
   is
      Checks : constant Result :=
        Check_Non_Negative ("r_inner", R_Inner)
        and Check_Positive ("r_outer", R_Outer)
        and Require
              (R_Outer > R_Inner, "r_outer", "must be greater than r_inner")
        and Check_Positive ("r2", R2)
        and Check_Positive ("h", H);
      Inner  : Real := Zero;
   begin
      if Checks.Kind /= Success then
         return Checks;
      end if;
      if R_Inner > Zero then
         Inner := R_Inner * R_Inner * Disk (R_Inner, R2, H);
      end if;
      return
        Finite_Value
          ((R_Outer * R_Outer * Disk (R_Outer, R2, H) - Inner)
           / ((R_Outer - R_Inner) * (R_Outer + R_Inner)));
   end Annulus_To_Coaxial_Disk;
   function Annulus_To_Coaxial_Annulus
     (R1_Inner, R1_Outer, R2_Inner, R2_Outer, H : Real) return Result
   is
      Checks : constant Result :=
        Check_Non_Negative ("r1_inner", R1_Inner)
        and Check_Positive ("r1_outer", R1_Outer)
        and Require
              (R1_Outer > R1_Inner,
               "r1_outer",
               "must be greater than r1_inner")
        and Check_Non_Negative ("r2_inner", R2_Inner)
        and Check_Positive ("r2_outer", R2_Outer)
        and Require
              (R2_Outer > R2_Inner,
               "r2_outer",
               "must be greater than r2_inner")
        and Check_Positive ("h", H);
      Inner  : Real := Zero;
   begin
      if Checks.Kind /= Success then
         return Checks;
      end if;
      if R1_Inner > Zero then
         declare
            V : constant Result :=
              Disk_To_Coaxial_Annulus (R1_Inner, R2_Inner, R2_Outer, H);
         begin
            if V.Kind /= Success then
               return V;
            end if;
            Inner := R1_Inner * R1_Inner * V.Value;
         end;
      end if;
      declare
         V : constant Result :=
           Disk_To_Coaxial_Annulus (R1_Outer, R2_Inner, R2_Outer, H);
      begin
         if V.Kind /= Success then
            return V;
         end if;
         return
           Finite_Value
             ((R1_Outer * R1_Outer * V.Value - Inner)
              / ((R1_Outer - R1_Inner) * (R1_Outer + R1_Inner)));
      end;
   end Annulus_To_Coaxial_Annulus;
end Ricemath_Viewfactor.Generic_Real.Disk_Pairs;
