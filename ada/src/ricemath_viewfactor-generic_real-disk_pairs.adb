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
        and Check_Annulus (R_Inner, R_Outer, "r_inner", "r_outer")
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
   function Source_Annulus
     (Ri, Ro, R2i, R2o, H : Real; Target_Hole : Boolean) return Result;
   function Source_Annulus
     (Ri, Ro, R2i, R2o, H : Real; Target_Hole : Boolean) return Result
   is
      function Target (R : Real) return Result;
      function Target (R : Real) return Result
      is (if Target_Hole
          then Disk_To_Coaxial_Annulus (R, R2i, R2o, H)
          else Ok (Disk (R, R2o, H)));
      Inner  : constant Result :=
        (if Ri > Zero then Target (Ri) else Ok (Zero));
      Outer  : constant Result := Target (Ro);
      Checks : constant Result := Inner and Outer;
   begin
      return
        (if Checks.Kind /= Success
         then Checks
         else
           Finite_Value
             ((Ro * Ro * Outer.Value - Ri * Ri * Inner.Value)
              / ((Ro - Ri) * (Ro + Ri))));
   end Source_Annulus;
   function Annulus_To_Coaxial_Disk
     (R_Inner, R_Outer, R2, H : Real) return Result
   is
      Checks : constant Result :=
        Check_Annulus (R_Inner, R_Outer, "r_inner", "r_outer")
        and Check_Positive ("r2", R2)
        and Check_Positive ("h", H);
   begin
      return
        (if Checks.Kind /= Success
         then Checks
         else Source_Annulus (R_Inner, R_Outer, Zero, R2, H, False));
   end Annulus_To_Coaxial_Disk;
   function Annulus_To_Coaxial_Annulus
     (R1_Inner, R1_Outer, R2_Inner, R2_Outer, H : Real) return Result
   is
      Checks : constant Result :=
        Check_Annulus (R1_Inner, R1_Outer, "r1_inner", "r1_outer")
        and Check_Annulus (R2_Inner, R2_Outer, "r2_inner", "r2_outer")
        and Check_Positive ("h", H);
   begin
      return
        (if Checks.Kind /= Success
         then Checks
         else
           Source_Annulus (R1_Inner, R1_Outer, R2_Inner, R2_Outer, H, True));
   end Annulus_To_Coaxial_Annulus;
end Ricemath_Viewfactor.Generic_Real.Disk_Pairs;
