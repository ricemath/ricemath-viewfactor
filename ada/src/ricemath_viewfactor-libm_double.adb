--  Copyright (c) 2026 Kevin J. Rice
--  See the .ads for the licence notice of the ported code.

with Ada.Unchecked_Conversion;
with Interfaces;

package body Ricemath_Viewfactor.Libm_Double with SPARK_Mode => Off is
   use Interfaces;

   function To_Bits is new
     Ada.Unchecked_Conversion (Long_Float, Unsigned_64);
   function From_Bits is new
     Ada.Unchecked_Conversion (Unsigned_64, Long_Float);

   Ln2_Hi : constant Long_Float := 6.93147180369123816490e-01;
   Ln2_Lo : constant Long_Float := 1.90821492927058770002e-10;
   Lg1    : constant Long_Float := 6.666666666666735130e-01;
   Lg2    : constant Long_Float := 3.999999999940941908e-01;
   Lg3    : constant Long_Float := 2.857142874366239149e-01;
   Lg4    : constant Long_Float := 2.222219843214978396e-01;
   Lg5    : constant Long_Float := 1.818357216161805012e-01;
   Lg6    : constant Long_Float := 1.531383769920937332e-01;
   Lg7    : constant Long_Float := 1.479819860511658591e-01;

   function Log (X : Long_Float) return Long_Float is
      X1p54 : constant Long_Float := From_Bits (16#4350_0000_0000_0000#);
      Xv    : Long_Float := X;
      Ui    : Unsigned_64 := To_Bits (Xv);
      Hx    : Unsigned_32 := Unsigned_32 (Shift_Right (Ui, 32));
      K     : Integer := 0;
   begin
      if Hx < 16#0010_0000# or else Shift_Right (Hx, 31) /= 0 then
         if Shift_Left (Ui, 1) = 0 then
            return -1.0 / (Xv * Xv);
         end if;
         if Shift_Right (Hx, 31) /= 0 then
            return From_Bits (16#7FF8_0000_0000_0000#);
         end if;
         K := K - 54;
         Xv := Xv * X1p54;
         Ui := To_Bits (Xv);
         Hx := Unsigned_32 (Shift_Right (Ui, 32));
      elsif Hx >= 16#7ff0_0000# then
         return Xv;
      elsif Hx = 16#3ff0_0000# and then Shift_Left (Ui, 32) = 0 then
         return 0.0;
      end if;

      Hx := Hx + (16#3ff0_0000# - 16#3fe6_a09e#);
      K := K + Integer (Shift_Right (Hx, 20)) - 16#3ff#;
      Hx := (Hx and 16#000f_ffff#) + 16#3fe6_a09e#;
      Ui := Shift_Left (Unsigned_64 (Hx), 32) or (Ui and 16#ffff_ffff#);
      Xv := From_Bits (Ui);

      declare
         F  : constant Long_Float := Xv - 1.0;
         Hf : constant Long_Float := 0.5 * F * F;
         S  : constant Long_Float := F / (2.0 + F);
         Z  : constant Long_Float := S * S;
         W  : constant Long_Float := Z * Z;
         T1 : constant Long_Float := W * (Lg2 + W * (Lg4 + W * Lg6));
         T2 : constant Long_Float :=
           Z * (Lg1 + W * (Lg3 + W * (Lg5 + W * Lg7)));
         R  : constant Long_Float := T2 + T1;
         Dk : constant Long_Float := Long_Float (K);
      begin
         return S * (Hf + R) + Dk * Ln2_Lo - Hf + F + Dk * Ln2_Hi;
      end;
   end Log;
end Ricemath_Viewfactor.Libm_Double;
