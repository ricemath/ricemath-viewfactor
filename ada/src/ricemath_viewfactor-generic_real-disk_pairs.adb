--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use IEEE floating-point arithmetic.
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Viewfactor.Generic_Real.Duals;

package body Ricemath_Viewfactor.Generic_Real.Disk_Pairs
  with SPARK_Mode => Off
is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Du is new Ricemath_Viewfactor.Generic_Real.Duals;
   use type Du.Dual;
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

   --  Disk to annulus with derivatives. No inner term at r_inner = 0.
   function Annulus_D (R1, Ri, Ro, H : Du.Dual) return Du.Dual;
   function Annulus_D (R1, Ri, Ro, H : Du.Dual) return Du.Dual
   is (if Ri.V > Zero
       then Du.Disk (R1, Ro, H) - Du.Disk (R1, Ri, H)
       else Du.Disk (R1, Ro, H));

   function Coaxial_Disks (R1, R2, H : Measured) return Uncertain_Result is
      M     : constant Du.Measured_Array := [R1, R2, H];
      Plain : constant Result := Coaxial_Disks (R1.Value, R2.Value, H.Value);
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      return
        Du.Propagate
          (Plain,
           Du.Disk
             (Du.Var (R1.Value, 1), Du.Var (R2.Value, 2), Du.Var (H.Value, 3)),
           M,
           [1 .. 3 => (Zero, Max)],
           "r1,r2,h");
   end Coaxial_Disks;

   function Disk_To_Coaxial_Annulus
     (R1, R_Inner, R_Outer, H : Measured) return Uncertain_Result
   is
      M     : constant Du.Measured_Array := [R1, R_Inner, R_Outer, H];
      Plain : constant Result :=
        Disk_To_Coaxial_Annulus
          (R1.Value, R_Inner.Value, R_Outer.Value, H.Value);
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      return
        Du.Propagate
          (Plain,
           Annulus_D
             (Du.Var (R1.Value, 1),
              Du.Var (R_Inner.Value, 2),
              Du.Var (R_Outer.Value, 3),
              Du.Var (H.Value, 4)),
           M,
           [(Zero, Max),
            (Zero, R_Outer.Value),
            (R_Inner.Value, Max),
            (Zero, Max)],
           "r1,r_inner,r_outer,h");
   end Disk_To_Coaxial_Annulus;

   --  (Ro^2 G(Ro) - Ri^2 G(Ri)) / (Ro^2 - Ri^2), no inner term at Ri = 0.
   function Area_Difference
     (Ri, Ro, Inner, Outer : Du.Dual; Has_Inner : Boolean) return Du.Dual;
   function Area_Difference
     (Ri, Ro, Inner, Outer : Du.Dual; Has_Inner : Boolean) return Du.Dual
   is
      Top : constant Du.Dual := Ro * Ro * Outer;
   begin
      return
        (if Has_Inner then Top - Ri * Ri * Inner else Top)
        / ((Ro - Ri) * (Ro + Ri));
   end Area_Difference;

   function Annulus_To_Coaxial_Disk
     (R_Inner, R_Outer, R2, H : Measured) return Uncertain_Result
   is
      M     : constant Du.Measured_Array := [R_Inner, R_Outer, R2, H];
      Plain : constant Result :=
        Annulus_To_Coaxial_Disk
          (R_Inner.Value, R_Outer.Value, R2.Value, H.Value);
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      declare
         Ri : constant Du.Dual := Du.Var (R_Inner.Value, 1);
         Ro : constant Du.Dual := Du.Var (R_Outer.Value, 2);
         T  : constant Du.Dual := Du.Var (R2.Value, 3);
         Hh : constant Du.Dual := Du.Var (H.Value, 4);
      begin
         return
           Du.Propagate
             (Plain,
              Area_Difference
                (Ri,
                 Ro,
                 (if R_Inner.Value > Zero then Du.Disk (Ri, T, Hh) else Ri),
                 Du.Disk (Ro, T, Hh),
                 R_Inner.Value > Zero),
              M,
              [(Zero, R_Outer.Value),
               (R_Inner.Value, Max),
               (Zero, Max),
               (Zero, Max)],
              "r_inner,r_outer,r2,h");
      end;
   end Annulus_To_Coaxial_Disk;

   function Annulus_To_Coaxial_Annulus
     (R1_Inner, R1_Outer, R2_Inner, R2_Outer, H : Measured)
      return Uncertain_Result
   is
      M     : constant Du.Measured_Array :=
        [R1_Inner, R1_Outer, R2_Inner, R2_Outer, H];
      Plain : constant Result :=
        Annulus_To_Coaxial_Annulus
          (R1_Inner.Value,
           R1_Outer.Value,
           R2_Inner.Value,
           R2_Outer.Value,
           H.Value);
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      declare
         Ai : constant Du.Dual := Du.Var (R1_Inner.Value, 1);
         Ao : constant Du.Dual := Du.Var (R1_Outer.Value, 2);
         Bi : constant Du.Dual := Du.Var (R2_Inner.Value, 3);
         Bo : constant Du.Dual := Du.Var (R2_Outer.Value, 4);
         Hh : constant Du.Dual := Du.Var (H.Value, 5);
      begin
         return
           Du.Propagate
             (Plain,
              Area_Difference
                (Ai,
                 Ao,
                 (if R1_Inner.Value > Zero
                  then Annulus_D (Ai, Bi, Bo, Hh)
                  else Ai),
                 Annulus_D (Ao, Bi, Bo, Hh),
                 R1_Inner.Value > Zero),
              M,
              [(Zero, R1_Outer.Value),
               (R1_Inner.Value, Max),
               (Zero, R2_Outer.Value),
               (R2_Inner.Value, Max),
               (Zero, Max)],
              "r1_inner,r1_outer,r2_inner,r2_outer,h");
      end;
   end Annulus_To_Coaxial_Annulus;
end Ricemath_Viewfactor.Generic_Real.Disk_Pairs;
