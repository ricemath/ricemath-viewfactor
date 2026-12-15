with AUnit.Assertions; use AUnit.Assertions;
with Ada.Numerics.Generic_Elementary_Functions;
with Fixture_Reader, Replay;
with Ricemath_Viewfactor.Single, Ricemath_Viewfactor.Double;
with Ricemath_Viewfactor.Generic_Real.Rectangle_Pairs;
with Ricemath_Viewfactor.Generic_Real.Offset_Rectangles;

package body Rectangle_Tests is
   use Ricemath_Viewfactor;
   package Rd renames Fixture_Reader;
   package D renames Ricemath_Viewfactor.Double;
   package S renames Ricemath_Viewfactor.Single;
   generic
      type Number is digits <>;
      with package V is new Ricemath_Viewfactor.Generic_Real (Number);
   package Checks is
      procedure Check_File (Path : String; Expected, Errors, X_Rows : Natural);
      procedure Pairs;
      procedure Offsets;
      procedure Errors;
   end Checks;
   package body Checks is
      package P is new V.Rectangle_Pairs;
      package O is new V.Offset_Rectangles;
      package Fn is new Ada.Numerics.Generic_Elementary_Functions (Number);
      use P, O;
      type Arguments is array (1 .. 9) of Number;
      function Call (Name : String; A : Arguments) return V.Result;
      function Call (Name : String; A : Arguments) return V.Result is
         R1 : constant V.Rect := (A (1), A (2), A (3), A (4));
         R2 : constant V.Rect := (A (5), A (6), A (7), A (8));
      begin
         if Name = "parallel_rectangles" then
            return P.Parallel_Rectangles (A (1), A (2), A (3));
         elsif Name = "perpendicular_rectangles" then
            return P.Perpendicular_Rectangles (A (1), A (2), A (3));
         elsif Name = "parallel_rectangles_offset" then
            return O.Parallel_Rectangles_Offset (R1, R2, A (9));
         else
            return O.Perpendicular_Rectangles_Offset (R1, R2);
         end if;
      end Call;
      procedure Check_File (Path : String; Expected, Errors, X_Rows : Natural)
      is
         T             : constant Rd.Table := Rd.Read (Path);
         Fc            : constant Positive := Rd.Col (T, "function");
         Ec            : constant Positive := Rd.Col (T, "error");
         Oc            : constant Positive := Rd.Col (T, "o");
         Sc            : constant Positive := Rd.Col (T, "scale");
         Kc            : constant Positive := Rd.Col (T, "k");
         Xc            : constant Positive := Rd.Col (T, "x");
         A1            : constant Positive := Rd.Col (T, "a1");
         Seen, Bad, Xs : Natural := 0;
      begin
         for Row of T.Rows loop
            declare
               Name : constant String := Row (Fc);
               A    : Arguments := [others => 1.0];
            begin
               if Name = "parallel_rectangles"
                 or else Name = "perpendicular_rectangles"
                 or else Name = "parallel_rectangles_offset"
                 or else Name = "perpendicular_rectangles_offset"
               then
                  Seen := Seen + 1;
                  for I in A'Range loop
                     if Row (A1 + I - 1) /= "-" then
                        A (I) := Number (Rd.Number (Row (A1 + I - 1)));
                     end if;
                  end loop;
                  declare
                     R : constant V.Result := Call (Name, A);
                     function N (C : Positive) return Long_Float
                     is (Rd.Number (Row (C)));
                  begin
                     if Row (Ec) /= "-" then
                        Bad := Bad + 1;
                        Assert
                          (Replay.Error_Matches
                             (Row (Ec),
                              R.Kind,
                              (if R.Kind = Invalid_Input
                               then R.Failure.Name
                               else "")),
                           Name & " error");
                     else
                        if not Rd.Is_Absent (Row (Xc)) then
                           Xs := Xs + 1;
                        end if;
                        Assert
                          (R.Kind = Success
                           and then Replay.Within_Bound
                                      (Long_Float (R.Value),
                                       N (Oc),
                                       (if Rd.Is_Absent (Row (Xc))
                                        then 0.0
                                        else N (Xc)),
                                       not Rd.Is_Absent (Row (Xc)),
                                       N (Kc)
                                       * Long_Float (V.Epsilon)
                                       * N (Sc)),
                           Name & " row" & Natural'Image (Seen));
                     end if;
                  end;
               end if;
            end;
         end loop;
         Assert
           (Seen = Expected and Bad = Errors and Xs = X_Rows,
            "rectangle row counts"
            & Natural'Image (Seen)
            & Natural'Image (Bad)
            & Natural'Image (Xs));
      end Check_File;
      subtype Axis is Positive range 1 .. 3;
      type Triples is array (Positive range <>, Axis range <>) of Number;
      type Scales is array (Positive range <>) of Number;
      Sizes : constant Scales := [1.0E-20, 1.0, 3.0E20];
      Boxes : constant Triples (1 .. 3, 1 .. 3) :=
        [[1.0, 2.0, 3.0], [0.01, 5.0, 0.2], [40.0, 0.5, 7.0]];
      Sym   : constant Triples (1 .. 3, 1 .. 3) :=
        [[1.0, 2.0, 0.5], [1.0E-3, 4.0, 2.0], [300.0, 0.7, 1.0]];
      Equal : constant Triples (1 .. 3, 1 .. 3) :=
        [[1.0, 1.0, 1.0], [2.0, 3.0, 1.0], [0.5, 1.5, 2.0]];
      Edges : constant Triples (1 .. 3, 1 .. 3) :=
        [[1.0, 1.0, 1.0], [0.1, 2.0, 3.0], [4.0, 0.2, 1.5]];
      A     : constant V.Rect := (0.0, 1.0, 0.0, 2.0);
      B     : constant V.Rect := (0.5, 2.5, -1.0, 1.0);
      C     : constant V.Rect := (0.25, 2.0, -1.0, 2.0);
      E     : constant V.Rect := (0.5, 1.5, -0.5, 1.0);
      Unit  : constant V.Rect := (0.0, 1.0, 0.0, 1.0);
      Tol   : constant Number := 8.0 * V.Epsilon;
      function Bound (Wide : Long_Float) return Number;
      function Bound (Wide : Long_Float) return Number
      is (if V.Mantissa_Digits = 24 then 256.0 * V.Epsilon else Number (Wide));
      procedure Close (X, Y, Bound : Number; Message : String);
      procedure Close (X, Y, Bound : Number; Message : String) is
      begin
         Assert (abs (X - Y) <= Bound, Message);
      end Close;
      procedure Error_Is (R : V.Result; Name, Reason : String);
      procedure Error_Is (R : V.Result; Name, Reason : String) is
      begin
         Assert
           (R.Kind = Invalid_Input
            and then R.Failure.Name = Name
            and then R.Failure.Reason = Reason,
            "validation order: " & Name);
      end Error_Is;
      procedure Pairs is
      begin
         for Scale of Sizes loop
            Close
              (Parallel_Rectangles (Scale, Scale, Scale).Value
               + 4.0 * Perpendicular_Rectangles (Scale, Scale, Scale).Value,
               1.0,
               Tol,
               "cube");
         end loop;
         for I in Boxes'Range (1) loop
            Close
              (Parallel_Rectangles (Boxes (I, 1), Boxes (I, 2), Boxes (I, 3))
                 .Value
               + 2.0
                 * Perpendicular_Rectangles
                     (Boxes (I, 2), Boxes (I, 3), Boxes (I, 1))
                     .Value
               + 2.0
                 * Perpendicular_Rectangles
                     (Boxes (I, 1), Boxes (I, 3), Boxes (I, 2))
                     .Value,
               1.0,
               2.0 * Tol,
               "box");
            Close
              (Parallel_Rectangles (Sym (I, 1), Sym (I, 2), Sym (I, 3)).Value,
               Parallel_Rectangles (Sym (I, 2), Sym (I, 1), Sym (I, 3)).Value,
               4.0
               * V.Epsilon
               * Parallel_Rectangles (Sym (I, 1), Sym (I, 2), Sym (I, 3))
                   .Value,
               "symmetry");
            Close
              (Sym (I, 1)
               * Perpendicular_Rectangles (Sym (I, 1), Sym (I, 2), Sym (I, 3))
                   .Value,
               Sym (I, 2)
               * Perpendicular_Rectangles (Sym (I, 2), Sym (I, 1), Sym (I, 3))
                   .Value,
               16.0
               * V.Epsilon
               * Sym (I, 2)
               * Perpendicular_Rectangles (Sym (I, 2), Sym (I, 1), Sym (I, 3))
                   .Value,
               "pair reciprocity");
         end loop;
         Close
           (Parallel_Rectangles (1.0E-5, 2.0E-5, 1.0).Value,
            2.0E-10 / V.Pi,
            (if V.Mantissa_Digits = 24 then Tol else 1.0E-9) * 2.0E-10 / V.Pi,
            "far limit");
         Close
           (Perpendicular_Rectangles (1.0, 3.0, 1.0E9).Value,
            (4.0 - Fn.Sqrt (10.0)) / 2.0,
            (if V.Mantissa_Digits = 24 then Tol else 1.0E-7)
            * ((4.0 - Fn.Sqrt (10.0)) / 2.0),
            "long edge");
      end Pairs;
      procedure Offsets is
         F : Number;
      begin
         for I in Equal'Range (1) loop
            Close
              (Parallel_Rectangles_Offset
                 ((0.0, Equal (I, 1), 0.0, Equal (I, 2)),
                  (0.0, Equal (I, 1), 0.0, Equal (I, 2)),
                  Equal (I, 3))
                 .Value,
               Parallel_Rectangles (Equal (I, 1), Equal (I, 2), Equal (I, 3))
                 .Value,
               Bound (1.0E-12),
               "opposed");
            Close
              (Perpendicular_Rectangles_Offset
                 ((0.0, Edges (I, 1), 0.0, Edges (I, 3)),
                  (0.0, Edges (I, 2), 0.0, Edges (I, 3)))
                 .Value,
               Perpendicular_Rectangles
                 (Edges (I, 1), Edges (I, 2), Edges (I, 3))
                 .Value,
               Bound (2.0E-14),
               "edge");
         end loop;
         F := Parallel_Rectangles_Offset (A, B, 1.0).Value;
         Close
           (2.0 * F,
            4.0 * Parallel_Rectangles_Offset (B, A, 1.0).Value,
            Bound (1.0E-13),
            "offset reciprocity");
         Close
           (F,
            Parallel_Rectangles_Offset
              ((3.0, 4.0, -7.0, -5.0), (3.5, 5.5, -8.0, -6.0), 1.0)
              .Value,
            Bound (1.0E-13),
            "translation");
         Close
           (F,
            Parallel_Rectangles_Offset (A, (0.5, 2.5, -1.0, 0.0), 1.0).Value
            + Parallel_Rectangles_Offset (A, (0.5, 2.5, 0.0, 1.0), 1.0).Value,
            Bound (1.0E-13),
            "parallel split");
         F := Perpendicular_Rectangles_Offset (C, E).Value;
         Close
           (5.25 * F,
            1.5 * Perpendicular_Rectangles_Offset (E, C).Value,
            Bound (1.0E-14),
            "perp reciprocity");
         Close
           (F,
            Perpendicular_Rectangles_Offset (C, (0.5, 1.0, -0.5, 1.0)).Value
            + Perpendicular_Rectangles_Offset (C, (1.0, 1.5, -0.5, 1.0)).Value,
            Bound (1.0E-14),
            "x split");
         Close
           (F,
            Perpendicular_Rectangles_Offset (C, (0.5, 1.5, -0.5, 0.0)).Value
            + Perpendicular_Rectangles_Offset (C, (0.5, 1.5, 0.0, 1.0)).Value,
            Bound (1.0E-14),
            "y split");
      end Offsets;
      procedure Errors is
      begin
         Error_Is
           (Parallel_Rectangles (-1.0, V.Nan, 0.0), "a", "must be at least 0");
         Error_Is
           (Parallel_Rectangles (1.0, V.Nan, 0.0), "b", "must be finite");
         Error_Is
           (Perpendicular_Rectangles (1.0, 1.0, 0.0),
            "l",
            "must be greater than 0");
         Error_Is
           (Parallel_Rectangles_Offset
              ((1.0, 0.0, 0.0, 1.0), (V.Nan, 1.0, 0.0, 1.0), 0.0),
            "r1",
            "x0 must be less than x1 and y0 less than y1");
         Error_Is
           (Parallel_Rectangles_Offset (Unit, (V.Nan, 1.0, 0.0, 1.0), 0.0),
            "r2",
            "must be finite");
         Error_Is
           (Parallel_Rectangles_Offset (Unit, Unit, 0.0),
            "z",
            "must be greater than 0");
         Error_Is
           (Perpendicular_Rectangles_Offset
              ((-1.0, 1.0, 0.0, 1.0), (V.Nan, 1.0, 0.0, 1.0)),
            "r2",
            "must be finite");
         Error_Is
           (Perpendicular_Rectangles_Offset ((-1.0, 1.0, 0.0, 1.0), Unit),
            "r1",
            "x0 must be at least 0");
         Error_Is
           (Perpendicular_Rectangles_Offset (Unit, (-1.0, 1.0, 0.0, 1.0)),
            "r2",
            "x0 must be at least 0");
         Assert
           (Parallel_Rectangles (0.25, V.Max, 1.0).Kind = No_Value,
            "series threshold overflow");
      end Errors;
   end Checks;
   package DC is new Checks (Long_Float, D);
   package SC is new Checks (Float, S);
   procedure Fixtures (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      DC.Check_File ("tests/fixtures/values.tsv", 182, 31, 8);
      SC.Check_File ("tests/fixtures/values_f32.tsv", 182, 31, 0);
      DC.Check_File ("tests/data/perp_offset.tsv", 26, 9, 8);
      SC.Check_File ("tests/data/perp_offset_f32.tsv", 26, 10, 0);
   end Fixtures;
   procedure Precision;
   procedure Precision is
      package DP is new D.Rectangle_Pairs;
      package SP is new S.Rectangle_Pairs;
      package DOF is new D.Offset_Rectangles;
      package SOF is new S.Offset_Rectangles;
      type Triple is array (1 .. 3) of Float;
      type Grid is array (1 .. 3) of Triple;
      Points : constant Grid :=
        [[0.3, 2.0, 1.0], [1.0E-4, 7.0, 0.5], [50.0, 50.0, 1.0]];
      procedure Compare
        (Narrow : S.Result; Wide : D.Result; Bound : Long_Float);
      procedure Compare
        (Narrow : S.Result; Wide : D.Result; Bound : Long_Float) is
      begin
         Assert
           (Narrow.Kind = Success
            and then Wide.Kind = Success
            and then abs (Long_Float (Narrow.Value) - Wide.Value) <= Bound,
            "f32 agrees with f64");
      end Compare;
   begin
      for Point of Points loop
         declare
            A : constant Long_Float := Long_Float (Point (1));
            B : constant Long_Float := Long_Float (Point (2));
            C : constant Long_Float := Long_Float (Point (3));
            F : constant D.Result := DP.Parallel_Rectangles (A, B, C);
            G : constant D.Result := DP.Perpendicular_Rectangles (A, B, C);
         begin
            Compare
              (SP.Parallel_Rectangles (Point (1), Point (2), Point (3)),
               F,
               32.0 * Long_Float (S.Epsilon) * F.Value);
            Compare
              (SP.Perpendicular_Rectangles (Point (1), Point (2), Point (3)),
               G,
               32.0 * Long_Float (S.Epsilon) * G.Value);
         end;
      end loop;
      Compare
        (SOF.Parallel_Rectangles_Offset
           ((0.0, 1.0, 0.0, 1.0), (0.0, 1.0, 0.0, 1.0), 1.0),
         DOF.Parallel_Rectangles_Offset
           ((0.0, 1.0, 0.0, 1.0), (0.0, 1.0, 0.0, 1.0), 1.0),
         1.0E-5);
      Compare
        (SOF.Parallel_Rectangles_Offset
           ((0.0, 2.0, 0.0, 1.0), (0.5, 2.5, -1.0, 1.0), 0.5),
         DOF.Parallel_Rectangles_Offset
           ((0.0, 2.0, 0.0, 1.0), (0.5, 2.5, -1.0, 1.0), 0.5),
         1.0E-5);
      Compare
        (SOF.Perpendicular_Rectangles_Offset
           ((0.25, 2.0, -1.0, 2.0), (0.5, 1.5, -0.5, 1.0)),
         DOF.Perpendicular_Rectangles_Offset
           ((0.25, 2.0, -1.0, 2.0), (0.5, 1.5, -0.5, 1.0)),
         1.0E-6);
   end Precision;
   procedure Properties (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      DC.Pairs;
      SC.Pairs;
      DC.Offsets;
      SC.Offsets;
      DC.Errors;
      SC.Errors;
      Precision;
   end Properties;
end Rectangle_Tests;
