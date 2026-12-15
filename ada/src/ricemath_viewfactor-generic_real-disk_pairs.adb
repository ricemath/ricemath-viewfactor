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
   type Direction is (Disk_Disk, Disk_Ring, Ring_Disk, Ring_Ring);
   function View (A, B, C, D, E : Real; Kind : Direction) return Result;
   function View (A, B, C, D, E : Real; Kind : Direction) return Result is
      Checks : constant Result :=
        (case Kind is
           when Disk_Disk =>
             Check_Positive ("r1", A)
             and Check_Positive ("r2", B)
             and Check_Positive ("h", C),
           when Disk_Ring =>
             Check_Positive ("r1", A)
             and Check_Non_Negative ("r_inner", B)
             and Check_Positive ("r_outer", C)
             and Require (C > B, "r_outer", "must be greater than r_inner")
             and Check_Positive ("h", D),
           when Ring_Disk =>
             Check_Non_Negative ("r_inner", A)
             and Check_Positive ("r_outer", B)
             and Require (B > A, "r_outer", "must be greater than r_inner")
             and Check_Positive ("r2", C)
             and Check_Positive ("h", D),
           when Ring_Ring =>
             Check_Non_Negative ("r1_inner", A)
             and Check_Positive ("r1_outer", B)
             and Require (B > A, "r1_outer", "must be greater than r1_inner")
             and Check_Non_Negative ("r2_inner", C)
             and Check_Positive ("r2_outer", D)
             and Require (D > C, "r2_outer", "must be greater than r2_inner")
             and Check_Positive ("h", E));
      Inner  : Real := Zero;
   begin
      if Checks.Kind /= Success then
         return Checks;
      end if;
      case Kind is
         when Disk_Disk =>
            return Finite_Value (Disk (A, B, C));

         when Disk_Ring =>
            if B > Zero then
               Inner := Disk (A, B, D);
            end if;
            return Finite_Value (Disk (A, C, D) - Inner);

         when Ring_Disk =>
            if A > Zero then
               Inner := A * A * Disk (A, C, D);
            end if;
            return
              Finite_Value
                ((B * B * Disk (B, C, D) - Inner) / ((B - A) * (B + A)));

         when Ring_Ring =>
            declare
               I : constant Result :=
                 (if A > Zero
                  then Disk_To_Coaxial_Annulus (A, C, D, E)
                  else Ok (Zero));
            begin
               if I.Kind /= Success then
                  return I;
               end if;
               if A > Zero then
                  Inner := A * A * I.Value;
               end if;
               declare
                  O : constant Result := Disk_To_Coaxial_Annulus (B, C, D, E);
               begin
                  return
                    (if O.Kind /= Success
                     then O
                     else
                       Finite_Value
                         ((B * B * O.Value - Inner) / ((B - A) * (B + A))));
               end;
            end;
      end case;
   end View;
   function Coaxial_Disks (R1, R2, H : Real) return Result
   is (View (R1, R2, H, Zero, Zero, Disk_Disk));
   function Disk_To_Coaxial_Annulus
     (R1, R_Inner, R_Outer, H : Real) return Result
   is (View (R1, R_Inner, R_Outer, H, Zero, Disk_Ring));
   function Annulus_To_Coaxial_Disk
     (R_Inner, R_Outer, R2, H : Real) return Result
   is (View (R_Inner, R_Outer, R2, H, Zero, Ring_Disk));
   function Annulus_To_Coaxial_Annulus
     (R1_Inner, R1_Outer, R2_Inner, R2_Outer, H : Real) return Result
   is (View (R1_Inner, R1_Outer, R2_Inner, R2_Outer, H, Ring_Ring));
end Ricemath_Viewfactor.Generic_Real.Disk_Pairs;
