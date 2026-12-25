--  Copyright (c) 2026 Kevin J. Rice
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader, Replay;
with Ricemath_Viewfactor.Single, Ricemath_Viewfactor.Double;
with Ricemath_Viewfactor.Generic_Real.Relations;

package body Relation_Tests is
   use Ricemath_Viewfactor;
   package Rd renames Fixture_Reader;
   generic
      type Number is digits <>;
      with package V is new Ricemath_Viewfactor.Generic_Real (Number);
   procedure Check_File (Path : String; Expected : Natural);
   procedure Check_File (Path : String; Expected : Natural) is
      package R is new V.Relations;
      T                   : constant Rd.Table := Rd.Read (Path);
      Seen, Errors, Cross : Natural := 0;
   begin
      for Row of T.Rows loop
         declare
            Name  : constant String := Row (1);
            A     : R.Values (1 .. 9) := [others => 0.0];
            Count : Natural := 0;
         begin
            if Name
               in "reciprocity"
                | "summation_remainder"
                | "two_surface_exchange"
                | "reradiating_exchange"
                | "shielded_plates_exchange"
            then
               for I in A'Range loop
                  exit when Row (I + 1) = "-";
                  A (I) := Number (Rd.Number (Row (I + 1)));
                  Count := I;
               end loop;
               declare
                  Got : constant V.Result :=
                    (if Name = "reciprocity"
                     then R.Reciprocity (A (1), A (2), A (3))
                     elsif Name = "summation_remainder"
                     then R.Summation_Remainder (A (1 .. Count))
                     elsif Name = "two_surface_exchange"
                     then
                       R.Two_Surface_Exchange
                         (A (1), A (2), A (3), A (4), A (5))
                     elsif Name = "reradiating_exchange"
                     then
                       R.Reradiating_Exchange
                         (A (1), A (2), A (3), A (4), A (5))
                     else
                       R.Shielded_Plates_Exchange
                         (A (1), A (2), A (3), R.Shield_Count (A (4))));
                  function N (I : Positive) return Long_Float
                  is (Rd.Number (Row (I)));
               begin
                  Seen := Seen + 1;
                  if Row (11) /= "-" then
                     Errors := Errors + 1;
                     Assert
                       (Replay.Error_Matches
                          (Row (11),
                           Got.Kind,
                           (if Got.Kind = Invalid_Input
                            then Got.Failure.Name
                            else "")),
                        Name & " error");
                  else
                     if Row (16) /= "-" then
                        Cross := Cross + 1;
                     end if;
                     Assert
                       (Got.Kind = Success
                        and then Replay.Within_Bound
                                   (Long_Float (Got.Value),
                                    N (12),
                                    (if Row (16) = "-" then 0.0 else N (16)),
                                    Row (16) /= "-",
                                    N (15) * Long_Float (V.Epsilon) * N (14)),
                        Name & " value");
                  end if;
               end;
            end if;
         end;
      end loop;
      Assert (Seen = Expected, Path & " row count");
      Assert (Errors = (if Expected = 97 then 37 else 5), "error count");
      Assert (Cross = (if Expected = 97 then 0 else 45), "route X count");
   end Check_File;
   procedure Double_File is new
     Check_File (Long_Float, Ricemath_Viewfactor.Double);
   procedure Single_File is new Check_File (Float, Ricemath_Viewfactor.Single);
   generic
      type Number is digits <>;
      with package V is new Ricemath_Viewfactor.Generic_Real (Number);
   procedure Check_Gray (Path : String);
   procedure Check_Gray (Path : String) is
      package R is new V.Relations;
      T    : constant Rd.Table := Rd.Read (Path);
      Seen : Natural := 0;
      function Parse (S : String) return R.Values;
      function Parse (S : String) return R.Values is
         Count : Positive := 1;
         Start : Positive := S'First;
         K     : Positive := 1;
      begin
         for C of S loop
            if C = ',' then
               Count := Count + 1;
            end if;
         end loop;
         return A : R.Values (1 .. Count) do
            for I in S'Range loop
               if S (I) = ',' then
                  A (K) := Number (Rd.Number (S (Start .. I - 1)));
                  K := K + 1;
                  Start := I + 1;
               end if;
            end loop;
            A (K) := Number (Rd.Number (S (Start .. S'Last)));
         end return;
      end Parse;
   begin
      for Row of T.Rows loop
         if Row (1) = "gray_enclosure_heat_flows" and then Row (9) = "-" then
            declare
               F     : constant R.Values := Parse (Row (3));
               Area  : constant R.Values := Parse (Row (4));
               E     : constant R.Values := Parse (Row (5));
               Eb    : constant R.Values := Parse (Row (6));
               O     : constant R.Values := Parse (Row (10));
               Bound : constant Long_Float :=
                 Rd.Number (Row (12))
                 * Long_Float (V.Epsilon)
                 * Rd.Number (Row (11));
               Q     : R.Values (1 .. Area'Length);
               Got   : constant V.Result :=
                 R.Gray_Enclosure_Heat_Flows (F, Area, E, Eb, Q);
            begin
               Seen := Seen + 1;
               Assert (Got.Kind = Success, Path & " gray status");
               for I in Q'Range loop
                  Assert
                    (abs (Long_Float (Q (I)) - Long_Float (O (I))) <= Bound,
                     Path & " gray q");
               end loop;
            end;
         end if;
      end loop;
      Assert (Seen > 0, Path & " has gray rows");
   end Check_Gray;

   procedure Gray_Double is new
     Check_Gray (Long_Float, Ricemath_Viewfactor.Double);
   procedure Gray_Single is new Check_Gray (Float, Ricemath_Viewfactor.Single);

   --  Given a gray network, when replayed, then q matches and n=0 is rejected.
   procedure Gray_Heat_Flows (Object : in out Test);
   procedure Gray_Heat_Flows (Object : in out Test) is
      pragma Unreferenced (Object);
      package R is new Ricemath_Viewfactor.Double.Relations;
      E0, E1, E2, E3 : R.Values (1 .. 0);
      Q0             : R.Values (1 .. 0);
      Got            : constant Ricemath_Viewfactor.Double.Result :=
        R.Gray_Enclosure_Heat_Flows (E0, E1, E2, E3, Q0);
   begin
      Gray_Double ("tests/data/gray_network.tsv");
      Gray_Single ("tests/data/gray_network_f32.tsv");
      Assert
        (Got.Kind = Invalid_Input and then Got.Failure.Name = "n",
         "gray n=0 error");
   end Gray_Heat_Flows;

   --  Given generated rows, when replayed, then O/X and errors match.
   procedure Fixtures (Object : in out Test) is
   begin
      Double_File ("tests/fixtures/values.tsv", 97);
      Single_File ("tests/fixtures/values_f32.tsv", 97);
      Double_File ("tests/data/gray_exchange.tsv", 50);
      Single_File ("tests/data/gray_exchange_f32.tsv", 50);
      Gray_Heat_Flows (Object);
   end Fixtures;
   generic
      type Number is digits <>;
      with package V is new Ricemath_Viewfactor.Generic_Real (Number);
   procedure Check_Properties;
   procedure Check_Properties is
      package R is new V.Relations;
      use R;
      type Triples is array (Positive range <>) of Values (1 .. 3);
      Grid     : constant Triples :=
        [[0.3, 2.0, 5.0], [0.01, 1.0E-6, 1.0E-3], [1.0, 1.0, 1.0]];
      Previous : Number := Shielded_Plates_Exchange (0.3, 0.8, 0.2, 0).Value;
   begin
      for A of Grid loop
         Assert
           (abs (Reciprocity
                   (Reciprocity (A (1), A (2), A (3)).Value, A (3), A (2))
                   .Value
                 - A (1))
            <= 4.0 * V.Epsilon * A (1),
            "round trip");
      end loop;
      Assert
        (Reciprocity (0.5, 2.0, 1.0).Value = 1.0
         and then Reciprocity (0.6, 2.0, 1.0).Kind = No_Value,
         "reciprocity limits");
      Assert
        (Reciprocity (0.0, V.Max, V.Min_Positive).Value = 0.0,
         "zero before overflow");
      Assert
        (Summation_Remainder ([]).Value = 1.0
         and then Summation_Remainder ([0.2, 0.2, 0.2, 0.2, 0.2]).Value = 0.0,
         "summation limits");
      Assert
        (Summation_Remainder ([0.5, 0.5, 0.01]).Kind = No_Value
         and then Summation_Remainder ([0.5, V.Nan]).Failure.Name = "known",
         "sum errors");
      Assert
        (Summation_Remainder ([0.5, 0.5, V.Epsilon]).Value = 0.0,
         "sum rounding clamp");
      Assert
        (Reciprocity (1.5, -1.0, 0.0).Failure.Name = "f12"
         and then Reciprocity (0.5, V.Nan, 0.0).Failure.Name = "a1"
         and then Reciprocity (0.5, 1.0, 0.0).Failure.Name = "a2",
         "argument order");
      Assert
        (Two_Surface_Exchange (0.0, 0.0, 0.0, 0.0, 0.0).Failure.Name = "e1",
         "exchange order");
      Assert
        (Display (Shielded_Plates_Exchange (0.5, 0.5, 0.0, 0).Failure)
         = "invalid input e_shield: must be greater than 0",
         "zero shields check");
      for F of Values'[1.0E-6, 0.1, 0.5, 1.0] loop
         Assert
           (Two_Surface_Exchange (1.0, 1.0, 1.0, 2.0, F).Value = F,
            "black surfaces");
         Assert
           (abs (Two_Surface_Exchange (0.3, 0.8, 1.0, 2.0, F).Value
                 - 2.0
                   * Two_Surface_Exchange (0.8, 0.3, 2.0, 1.0, F / 2.0).Value)
            <= 16.0 * V.Epsilon,
            "gray reciprocity");
         Assert
           (abs (Reradiating_Exchange (0.3, 0.8, 1.0, 2.0, F).Value
                 - 2.0
                   * Reradiating_Exchange (0.8, 0.3, 2.0, 1.0, F / 2.0).Value)
            <= 16.0 * V.Epsilon,
            "reradiating reciprocity");
      end loop;
      for N in Shield_Count range 1 .. 100 loop
         declare
            Next : constant Number :=
              Shielded_Plates_Exchange (0.3, 0.8, 0.2, N).Value;
         begin
            Assert (Next < Previous, "shields decrease exchange");
            Previous := Next;
         end;
      end loop;
      Assert
        (Reradiating_Exchange (0.3, 0.8, 1.0, 1.0, 1.0).Value
         = Two_Surface_Exchange (0.3, 0.8, 1.0, 1.0, 1.0).Value,
         "absent third path");
   end Check_Properties;
   procedure Double_Properties is new
     Check_Properties (Long_Float, Ricemath_Viewfactor.Double);
   procedure Single_Properties is new
     Check_Properties (Float, Ricemath_Viewfactor.Single);
   --  Given boundary inputs, when evaluated, then Rust properties hold.
   procedure Properties (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      Double_Properties;
      Single_Properties;
   end Properties;
end Relation_Tests;
