--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off for floating-point arithmetic.

package body Ricemath_Viewfactor.Generic_Real.Relations
  with SPARK_Mode => Off
is
   Reciprocity_Text : constant String :=
     "the reciprocity result is greater than 1";
   function Missing (Reason : String) return Result
   is (No_Value, 0, Reason'Length, (No_Value, 0, Reason'Length, Reason));
   function Fraction (Name : String; X : Real) return Result
   is (Check_Non_Negative (Name, X)
       and Require (X <= One, Name, "must be a view factor in [0, 1]"));
   function Emissivity (Name : String; X : Real) return Result
   is (Check_Positive (Name, X)
       and Require (X <= One, Name, "must be at most 1"));
   function Reciprocity (F12, A1, A2 : Real) return Result is
      Check : constant Result :=
        Fraction ("f12", F12)
        and Check_Positive ("a1", A1)
        and Check_Positive ("a2", A2);
      R     : Real;
   begin
      if Check.Kind /= Success then
         return Check;
      elsif F12 <= Zero then
         return Ok (Zero);
      end if;
      R := F12 * (A1 / A2);
      return
        (if R <= One
         then Ok (R)
         elsif R <= One + Two * Epsilon
         then Ok (One)
         else Missing (Reciprocity_Text));
   end Reciprocity;
   function Summation_Remainder (Known : Values) return Result is
      Sum, Tol : Real := Zero;
   begin
      for F of Known loop
         declare
            Check : constant Result := Fraction ("known", F);
         begin
            if Check.Kind /= Success then
               return Check;
            end if;
         end;
         Sum := Sum + F;
         Tol := Tol + Epsilon;
      end loop;
      return
        (if One - Sum >= Zero
         then Ok (One - Sum)
         elsif One - Sum >= -Tol
         then Ok (Zero)
         else Missing ("the known view factors sum to more than 1"));
   end Summation_Remainder;
   function Exchange_Inputs (E1, E2, A1, A2, F12 : Real) return Result;
   function Exchange_Inputs (E1, E2, A1, A2, F12 : Real) return Result is
      Check : constant Result :=
        Emissivity ("e1", E1)
        and Emissivity ("e2", E2)
        and Check_Positive ("a1", A1)
        and Check_Positive ("a2", A2)
        and Emissivity ("f12", F12);
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      declare
         Ratio : constant Result := Finite_Value (A1 / A2);
      begin
         if Ratio.Kind /= Success then
            return Ratio;
         elsif F12 * Ratio.Value > One then
            return Missing (Reciprocity_Text);
         end if;
         return Ratio;
      end;
   end Exchange_Inputs;
   function Two_Surface_Exchange (E1, E2, A1, A2, F12 : Real) return Result is
      Ratio : constant Result := Exchange_Inputs (E1, E2, A1, A2, F12);
   begin
      if Ratio.Kind /= Success then
         return Ratio;
      end if;
      return
        Finite_Value
          (One
           / ((One - E1) / E1 + One / F12 + (One - E2) / E2 * Ratio.Value));
   end Two_Surface_Exchange;
   function Reradiating_Exchange (E1, E2, A1, A2, F12 : Real) return Result is
      Ratio              : constant Result :=
        Exchange_Inputs (E1, E2, A1, A2, F12);
      Left, Right, Space : Real;
   begin
      if Ratio.Kind /= Success then
         return Ratio;
      end if;
      Left := One - F12;
      Right := One - F12 * Ratio.Value;
      Space := F12;
      if Left > Zero and then Right > Zero then
         Space := F12 + Left * Right / (Left * Ratio.Value + Right);
      end if;
      return
        Finite_Value
          (One
           / ((One - E1) / E1 + One / Space + (One - E2) / E2 * Ratio.Value));
   end Reradiating_Exchange;
   function Shielded_Plates_Exchange
     (E1, E2, E_Shield : Real; Shields : Shield_Count) return Result
   is
      Check : constant Result :=
        Emissivity ("e1", E1)
        and Emissivity ("e2", E2)
        and Emissivity ("e_shield", E_Shield);
      Extra : Real := Zero;
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      if Shields /= 0 then
         Extra := Real (Long_Float (Shields)) * (Two / E_Shield - One);
      end if;
      return Finite_Value (One / (One / E1 + One / E2 - One + Extra));
   end Shielded_Plates_Exchange;
end Ricemath_Viewfactor.Generic_Real.Relations;
