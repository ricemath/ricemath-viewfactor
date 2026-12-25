--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off for floating-point arithmetic.

with Ricemath_Viewfactor.Generic_Real.Duals;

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

   package Du is new Ricemath_Viewfactor.Generic_Real.Duals;
   use type Du.Dual;
   Unit_5 : constant Du.Limit_Array :=
     [1 .. 2 => (Zero, One), 3 .. 4 => (Zero, Max), 5 => (Zero, One)];

   function Reciprocity (F12, A1, A2 : Measured) return Uncertain_Result is
      M     : constant Du.Measured_Array := [F12, A1, A2];
      Plain : constant Result := Reciprocity (F12.Value, A1.Value, A2.Value);
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      return
        Du.Propagate
          (Plain,
           Du.Var (F12.Value, 1)
           * (Du.Var (A1.Value, 2) / Du.Var (A2.Value, 3)),
           M,
           [(Zero, One), (Zero, Max), (Zero, Max)],
           "f12,a1,a2");
   end Reciprocity;

   function Two_Surface_Exchange
     (E1, E2, A1, A2, F12 : Measured) return Uncertain_Result
   is
      M     : constant Du.Measured_Array := [E1, E2, A1, A2, F12];
      Plain : constant Result :=
        Two_Surface_Exchange
          (E1.Value, E2.Value, A1.Value, A2.Value, F12.Value);
      O     : constant Du.Dual := Du.Const (One);
      D1    : constant Du.Dual := Du.Var (E1.Value, 1);
      D2    : constant Du.Dual := Du.Var (E2.Value, 2);
      Ratio : constant Du.Dual := Du.Var (A1.Value, 3) / Du.Var (A2.Value, 4);
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      return
        Du.Propagate
          (Plain,
           O
           / ((O - D1)
              / D1
              + O / Du.Var (F12.Value, 5)
              + (O - D2) / D2 * Ratio),
           M,
           Unit_5,
           "e1,e2,a1,a2,f12");
   end Two_Surface_Exchange;

   function Reradiating_Exchange
     (E1, E2, A1, A2, F12 : Measured) return Uncertain_Result
   is
      M     : constant Du.Measured_Array := [E1, E2, A1, A2, F12];
      Plain : constant Result :=
        Reradiating_Exchange
          (E1.Value, E2.Value, A1.Value, A2.Value, F12.Value);
      O     : constant Du.Dual := Du.Const (One);
      D1    : constant Du.Dual := Du.Var (E1.Value, 1);
      D2    : constant Du.Dual := Du.Var (E2.Value, 2);
      F     : constant Du.Dual := Du.Var (F12.Value, 5);
      Ratio : constant Du.Dual := Du.Var (A1.Value, 3) / Du.Var (A2.Value, 4);
      Left  : constant Du.Dual := O - F;
      Right : constant Du.Dual := O - F * Ratio;
      Space : Du.Dual := F;
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      --  A missing path (Left or Right not positive) leaves Space = F12.
      if Left.V > Zero and then Right.V > Zero then
         Space := F + Left * Right / (Left * Ratio + Right);
      end if;
      return
        Du.Propagate
          (Plain,
           O / ((O - D1) / D1 + O / Space + (O - D2) / D2 * Ratio),
           M,
           Unit_5,
           "e1,e2,a1,a2,f12");
   end Reradiating_Exchange;

   function Shielded_Plates_Exchange
     (E1, E2, E_Shield : Measured; Shields : Shield_Count)
      return Uncertain_Result
   is
      M     : constant Du.Measured_Array := [E1, E2, E_Shield];
      Plain : constant Result :=
        Shielded_Plates_Exchange (E1.Value, E2.Value, E_Shield.Value, Shields);
      O     : constant Du.Dual := Du.Const (One);
      Es    : constant Du.Dual := Du.Var (E_Shield.Value, 3);
      Extra : Du.Dual := Du.Const (Zero);
   begin
      if not Du.Can_Propagate (M, Plain) then
         return Du.Early_Failure (M, Plain);
      end if;
      if Shields /= 0 then
         Extra := Real (Long_Float (Shields)) * (Du.Const (Two) / Es - O);
      end if;
      return
        Du.Propagate
          (Plain,
           O
           / (O / Du.Var (E1.Value, 1) + O / Du.Var (E2.Value, 2) - O + Extra),
           M,
           [1 .. 3 => (Zero, One)],
           "e1,e2,e_shield");
   end Shielded_Plates_Exchange;
end Ricemath_Viewfactor.Generic_Real.Relations;
