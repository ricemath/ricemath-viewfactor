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

   function Check_Rows (F : Values; N : Natural) return Result;
   function Check_Area (Area : Values) return Result;
   function Check_Emissivities (Emissivity : Values) return Result;
   function Check_Eb (Eb : Values) return Result;
   function Check_Gray_Inputs
     (F, Area, Emissivity, Eb : Values; Q_Length : Natural) return Result;
   procedure Build_System
     (F, Emissivity, Eb : Values; N : Natural; W : out Values);
   function Eliminate (W : in out Values; N : Natural) return Result;
   function Back_Substitute (W : in out Values; N : Natural) return Result;
   function Flows
     (F, Area : Values; W : Values; N : Natural; Q : out Values) return Result;

   function Check_Rows (F : Values; N : Natural) return Result is
   begin
      for I in 0 .. N - 1 loop
         declare
            Sum : Real := Zero;
         begin
            for J in 0 .. N - 1 loop
               declare
                  Check : constant Result :=
                    Fraction ("f", F (F'First + I * N + J));
               begin
                  if Check.Kind /= Success then
                     return Check;
                  end if;
               end;
               Sum := Sum + F (F'First + I * N + J);
            end loop;
            if abs (Sum - One) > One / 1024.0 then
               return Require (False, "f", "row must sum to 1");
            end if;
         end;
      end loop;
      return Ok (Zero);
   end Check_Rows;

   function Check_Area (Area : Values) return Result is
   begin
      for I in Area'Range loop
         declare
            Check : constant Result := Check_Positive ("area", Area (I));
         begin
            if Check.Kind /= Success then
               return Check;
            end if;
         end;
      end loop;
      return Ok (Zero);
   end Check_Area;

   function Check_Emissivities (Emissivity : Values) return Result is
   begin
      for I in Emissivity'Range loop
         declare
            X     : constant Real := Emissivity (I);
            Check : constant Result :=
              Check_Positive ("emissivity", X)
              and Require (X <= One, "emissivity", "must be at most 1");
         begin
            if Check.Kind /= Success then
               return Check;
            end if;
         end;
      end loop;
      return Ok (Zero);
   end Check_Emissivities;

   function Check_Eb (Eb : Values) return Result is
   begin
      for I in Eb'Range loop
         declare
            Check : constant Result := Check_Non_Negative ("eb", Eb (I));
         begin
            if Check.Kind /= Success then
               return Check;
            end if;
         end;
      end loop;
      return Ok (Zero);
   end Check_Eb;

   function Check_Gray_Inputs
     (F, Area, Emissivity, Eb : Values; Q_Length : Natural) return Result
   is
      N     : constant Natural := Area'Length;
      Check : Result := Ok (Zero);
   begin
      if N = 0 then
         return Require (False, "n", "must be at least 1");
      elsif N > 46_340 or else F'Length /= N * N then
         return Require (False, "f", "needs n*n entries");
      end if;
      Check := Check_Rows (F, N);
      if Check.Kind /= Success then
         return Check;
      end if;
      Check := Check_Area (Area);
      if Check.Kind /= Success then
         return Check;
      end if;
      if Emissivity'Length /= N then
         return Require (False, "emissivity", "must have n entries");
      end if;
      Check := Check_Emissivities (Emissivity);
      if Check.Kind /= Success then
         return Check;
      end if;
      if Eb'Length /= N then
         return Require (False, "eb", "must have n entries");
      end if;
      Check := Check_Eb (Eb);
      if Check.Kind /= Success then
         return Check;
      end if;
      return Require (Q_Length = N, "q", "must have n entries");
   end Check_Gray_Inputs;

   procedure Build_System
     (F, Emissivity, Eb : Values; N : Natural; W : out Values)
   is
      Width : constant Positive := N + 1;
   begin
      for I in 0 .. N - 1 loop
         for J in 0 .. N - 1 loop
            W (I * Width + J + 1) :=
              (if I = J then One else Zero)
              - (One - Emissivity (Emissivity'First + I))
                * F (F'First + I * N + J);
         end loop;
         W (I * Width + N + 1) :=
           Emissivity (Emissivity'First + I) * Eb (Eb'First + I);
      end loop;
   end Build_System;

   function Eliminate (W : in out Values; N : Natural) return Result is
      Width          : constant Positive := N + 1;
      Pivot          : Natural;
      Mult, Diagonal : Real;
   begin
      for K in 0 .. N - 1 loop
         Pivot := K;
         for I in K + 1 .. N - 1 loop
            if abs (W (I * Width + K + 1)) > abs (W (Pivot * Width + K + 1))
            then
               Pivot := I;
            end if;
         end loop;
         for J in 0 .. Width - 1 loop
            Mult := W (K * Width + J + 1);
            W (K * Width + J + 1) := W (Pivot * Width + J + 1);
            W (Pivot * Width + J + 1) := Mult;
         end loop;
         Diagonal := W (K * Width + K + 1);
         if Diagonal = Zero then
            return Missing ("zero pivot");
         end if;
         for I in K + 1 .. N - 1 loop
            Mult := W (I * Width + K + 1) / Diagonal;
            W (I * Width + K + 1) := Zero;
            for J in K + 1 .. Width - 1 loop
               W (I * Width + J + 1) :=
                 W (I * Width + J + 1) - Mult * W (K * Width + J + 1);
            end loop;
         end loop;
      end loop;
      return Ok (Zero);
   end Eliminate;

   function Back_Substitute (W : in out Values; N : Natural) return Result is
      Width : constant Positive := N + 1;
      Rhs   : Real;
   begin
      for I in reverse 0 .. N - 1 loop
         Rhs := W (I * Width + N + 1);
         for J in I + 1 .. N - 1 loop
            Rhs := Rhs - W (I * Width + J + 1) * W (J * Width + N + 1);
         end loop;
         declare
            Check : constant Result :=
              Finite_Value (Rhs / W (I * Width + I + 1));
         begin
            if Check.Kind /= Success then
               return Check;
            end if;
            W (I * Width + N + 1) := Check.Value;
         end;
      end loop;
      return Ok (Zero);
   end Back_Substitute;

   function Flows
     (F, Area : Values; W : Values; N : Natural; Q : out Values) return Result
   is
      Width : constant Positive := N + 1;
      Irr   : Real;
   begin
      for I in 0 .. N - 1 loop
         Irr := Zero;
         for J in 0 .. N - 1 loop
            Irr := Irr + F (F'First + I * N + J) * W (J * Width + N + 1);
         end loop;
         declare
            Check : constant Result :=
              Finite_Value
                (Area (Area'First + I) * (W (I * Width + N + 1) - Irr));
         begin
            if Check.Kind /= Success then
               return Check;
            end if;
            Q (Q'First + I) := Check.Value;
         end;
      end loop;
      return Ok (Zero);
   end Flows;

   function Gray_Enclosure_Heat_Flows
     (F, Area, Emissivity, Eb : Values; Q : out Values) return Result
   is
      N     : constant Natural := Area'Length;
      Check : constant Result :=
        Check_Gray_Inputs (F, Area, Emissivity, Eb, Q'Length);
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      declare
         W      : Values (1 .. N * (N + 1));
         Solved : Result := Ok (Zero);
      begin
         Build_System (F, Emissivity, Eb, N, W);
         Solved := Eliminate (W, N);
         if Solved.Kind /= Success then
            return Solved;
         end if;
         Solved := Back_Substitute (W, N);
         if Solved.Kind /= Success then
            return Solved;
         end if;
         Solved := Flows (F, Area, W, N, Q);
         if Solved.Kind /= Success then
            return Solved;
         end if;
      end;
      return Ok (Zero);
   end Gray_Enclosure_Heat_Flows;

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
