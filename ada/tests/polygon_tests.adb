--  Copyright (c) 2026 Kevin J. Rice
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Viewfactor.Double_Polygons;
with Ricemath_Viewfactor.Single_Polygons;

package body Polygon_Tests is
   use Ricemath_Viewfactor;
   package Rd renames Fixture_Reader;
   package D renames Ricemath_Viewfactor.Double_Polygons;
   package S renames Ricemath_Viewfactor.Single_Polygons;

   function Parse (Text : String) return D.Point_Array;
   --  Reads 3 n numbers separated by one space.
   function Parse (Text : String) return D.Point_Array is
      Values : array (1 .. Text'Length / 2 + 1) of Long_Float;
      N      : Natural := 0;
      First  : Positive := Text'First;
   begin
      for I in Text'First .. Text'Last + 1 loop
         if I > Text'Last or else Text (I) = ' ' then
            N := N + 1;
            Values (N) := Rd.Number (Text (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      return Result : D.Point_Array (1 .. N / 3) do
         for K in Result'Range loop
            Result (K) :=
              [Values (3 * K - 2), Values (3 * K - 1), Values (3 * K)];
         end loop;
      end return;
   end Parse;

   function Run (A, B : D.Point_Array) return D.Polygon_Result;
   function Run (A, B : D.Point_Array) return D.Polygon_Result is
      Work : D.Point_Array (1 .. D.Polygon_Work_Len (A'Length, B'Length));
   begin
      return D.Polygon_View_Factor (A, B, Work, D.Default_Options);
   end Run;

   --  Given the mpmath rows, when each runs, then F_ab is within the tol.
   procedure Fixtures (Object : in out Test) is
      pragma Unreferenced (Object);
      T      : constant Rd.Table :=
        Rd.Read ("tests/fixtures/polygon.tsv");
      Tol_C  : constant Natural := Rd.Col (T, "tol");
      A_C    : constant Natural := Rd.Col (T, "poly_a");
      B_C    : constant Natural := Rd.Col (T, "poly_b");
      Want_C : constant Natural := Rd.Col (T, "f_ab");
   begin
      Assert (Natural (T.Rows.Length) = 22, "22 rows");
      for Row of T.Rows loop
         declare
            R    : constant D.Polygon_Result :=
              Run (Parse (Row (A_C)), Parse (Row (B_C)));
            Want : constant Long_Float := Rd.Number (Row (Want_C));
            Tol  : constant Long_Float := Rd.Number (Row (Tol_C));
         begin
            Assert (R.Kind = Success, Row (2) & ": status");
            Assert (abs (R.F_Ab - Want) <= Tol, Row (2) & ": f_ab");
            Assert
              (abs (R.F_Ba * R.Area_B - R.F_Ab * R.Area_A) <= 1.0E-12,
               Row (2) & ": reciprocity");
            Assert
              (R.Error_Estimate >= 0.0 and then R.Error_Estimate < 1.0E-8,
               Row (2) & ": error estimate");
         end;
      end loop;
   end Fixtures;

   function Name_Of (R : D.Polygon_Result) return String;
   function Name_Of (R : D.Polygon_Result) return String
   is (if R.Kind = Invalid_Input then R.Failure.Name else "");

   --  Given invalid input, when it runs, then Invalid_Input names it.
   procedure Errors (Object : in out Test) is
      pragma Unreferenced (Object);
      A    : constant D.Point_Array :=
        [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
      B    : constant D.Point_Array :=
        [[0.0, 0.0, 1.0], [0.0, 1.0, 1.0], [1.0, 1.0, 1.0], [1.0, 0.0, 1.0]];
      Bent : D.Point_Array := B;
      Work : D.Point_Array (1 .. 9);
      Good : D.Point_Array (1 .. 10);
      Opts : D.Polygon_Options := D.Default_Options;
      Fa   : constant S.Point_Array :=
        [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
      Fb   : constant S.Point_Array :=
        [[0.0, 0.0, 1.0], [0.0, 1.0, 1.0], [1.0, 1.0, 1.0], [1.0, 0.0, 1.0]];
      Fw   : S.Point_Array (1 .. 10);
   begin
      Assert (Name_Of (Run (A (1 .. 2), B)) = "a", "short a");
      Bent (3) (3) := 1.5;
      Assert (Name_Of (Run (A, Bent)) = "b", "bent b");
      Assert (Name_Of (D.Polygon_View_Factor (A, B, Work, Opts)) = "work",
              "work");
      Opts.Max_Depth := 49;
      Assert (Name_Of (D.Polygon_View_Factor (A, B, Good, Opts)) = "options",
              "options");
      Opts := D.Default_Options;
      declare
         R : constant D.Polygon_Result :=
           D.Polygon_View_Factor (A, B, Good, Opts);
      begin
         Assert
           (R.Kind = Success
            and then abs (R.F_Ab - 0.1998248956983874) < 1.0E-9,
            "unit squares");
      end;
      declare
         Fr : constant S.Polygon_Result :=
           S.Polygon_View_Factor (Fa, Fb, Fw, S.Default_Options);
      begin
         Assert
           (Fr.Kind = Success and then abs (Fr.F_Ab - 0.19982489) < 2.0E-4,
            "float");
      end;
   end Errors;
end Polygon_Tests;
