with Ada.Numerics.Generic_Elementary_Functions;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Viewfactor.Single, Ricemath_Viewfactor.Double;
with View_Tests, Fixture_Reader, Replay;
with Ricemath_Viewfactor.Generic_Real.Strips_2D;
with Ricemath_Viewfactor.Generic_Real.Tubes_2D;

package body Two_D_Tests is
   use Ricemath_Viewfactor;
   package D renames Ricemath_Viewfactor.Double;
   package S renames Ricemath_Viewfactor.Single;
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   generic
      type Number is digits <>;
      with package V is new Ricemath_Viewfactor.Generic_Real (Number);
   function Call (Name : String; A : View_Tests.Arguments) return V.Result;
   function Call (Name : String; A : View_Tests.Arguments) return V.Result is
      package Strips is new V.Strips_2D;
      package Tubes is new V.Tubes_2D;
      use Strips, Tubes;
      X : constant Number := Number (A (1));
      Y : constant Number := Number (A (2));
      Z : constant Number := Number (A (3));
      W : constant Number := Number (A (4));
   begin
      if Name = "crossed_strings" then
         return Crossed_Strings (X, Y, Z);
      elsif Name = "parallel_strips" then
         return Parallel_Strips (X, Y);
      elsif Name = "strips_common_edge" then
         return Strips_Common_Edge (X, Y, Z);
      elsif Name = "parallel_strips_offset" then
         return Parallel_Strips_Offset (X, Y, Z, W);
      elsif Name = "parallel_cylinders" then
         return Parallel_Cylinders (X, Y);
      elsif Name = "concentric_cylinders" then
         return Concentric_Cylinders (X, Y);
      elsif Name = "plane_to_tube_row" then
         return Plane_To_Tube_Row (X, Y);
      elsif Name = "strip_to_cylinder" then
         return Strip_To_Cylinder (X, Y, Z, W);
      elsif Name = "parallel_cylinders_unequal" then
         return Parallel_Cylinders_Unequal (X, Y, Z);
      else
         raise Program_Error with Name;
      end if;
   end Call;
   function Eval is new Call (Long_Float, D);
   function Single is new Call (Float, S);
   subtype Args is View_Tests.Arguments (1 .. 5);
   type Grid is array (Positive range <>) of Args;
   type Numbers is array (Positive range <>) of Long_Float;
   function Is_Two_D (Name : String) return Boolean
   is (Name
       in "crossed_strings"
        | "parallel_strips"
        | "strips_common_edge"
        | "parallel_strips_offset"
        | "parallel_cylinders"
        | "concentric_cylinders"
        | "plane_to_tube_row"
        | "strip_to_cylinder"
        | "parallel_cylinders_unequal");
   generic
      type Number is digits <>;
      with package V is new Ricemath_Viewfactor.Generic_Real (Number);
   procedure Check_File (Path : String; Expected, Errors, X_Rows : Natural);
   procedure Check_File (Path : String; Expected, Errors, X_Rows : Natural) is
      package Rd renames Fixture_Reader;
      T                        : constant Rd.Table := Rd.Read (Path);
      Fc                       : constant Natural := Rd.Col (T, "function");
      Ec                       : constant Natural := Rd.Col (T, "error");
      Xc                       : constant Natural := Rd.Col (T, "x");
      Seen, Bad_Count, X_Count : Natural := 0;
      function Run is new Call (Number, V);
   begin
      for Row of T.Rows loop
         if Is_Two_D (Row (Fc)) then
            declare
               Name : constant String := Row (Fc);
               A    : View_Tests.Arguments (1 .. 5) := [others => 1.0];
               function N (Name : String) return Long_Float
               is (Rd.Number (Row (Rd.Col (T, Name))));
            begin
               Seen := Seen + 1;
               for I in A'Range loop
                  declare
                     C : constant Natural :=
                       Rd.Col
                         (T, "a" & Character'Val (Character'Pos ('0') + I));
                  begin
                     if C /= 0 and then Row (C) /= "-" then
                        A (I) := Long_Float (Number (Rd.Number (Row (C))));
                     end if;
                  end;
               end loop;
               declare
                  R     : constant V.Result := Run (Name, A);
                  Has_X : constant Boolean := not Rd.Is_Absent (Row (Xc));
               begin
                  if Row (Ec) /= "-" then
                     Bad_Count := Bad_Count + 1;
                     Assert
                       (Replay.Error_Matches
                          (Row (Ec),
                           R.Kind,
                           (if R.Kind = Invalid_Input
                            then R.Failure.Name
                            else "")),
                        Name & " error");
                  else
                     X_Count := X_Count + Boolean'Pos (Has_X);
                     Assert
                       (R.Kind = Success
                        and then Replay.Within_Bound
                                   (Long_Float (R.Value),
                                    N ("o"),
                                    (if Has_X then N ("x") else 0.0),
                                    Has_X,
                                    N ("k")
                                    * Long_Float (V.Epsilon)
                                    * N ("scale")),
                        Name & A (1)'Image);
                  end if;
               end;
            end;
         end if;
      end loop;
      Assert
        (Seen = Expected and then Bad_Count = Errors and then X_Count = X_Rows,
         "all 2D rows, errors and quadrature rows: " & Path);
   end Check_File;
   procedure Check_Double is new Check_File (Long_Float, D);
   procedure Check_Single is new Check_File (Float, S);
   --  Given 2D fixtures, when replayed, both types meet bounds and errors.
   procedure Fixtures (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      Check_Double ("tests/fixtures/values.tsv", 339, 97, 16);
      Check_Single ("tests/fixtures/values_f32.tsv", 339, 97, 0);
      Check_Double ("tests/data/unequal_tubes.tsv", 31, 6, 8);
      Check_Single ("tests/data/unequal_tubes_f32.tsv", 31, 6, 0);
   end Fixtures;
   function Value (Name : String; A : Args) return Long_Float
   is (Eval (Name, A).Value);
   procedure Near (X, Y : Long_Float; Bound : Long_Float := 1.0E-14);
   procedure Near (X, Y : Long_Float; Bound : Long_Float := 1.0E-14) is
   begin
      Assert (abs (X - Y) <= Bound, "2D property" & X'Image & Y'Image);
   end Near;
   --  Given strip cases, when evaluated, geometry identities hold.
   procedure Strip_Properties (Object : in out Test) is
      pragma Unreferenced (Object);
      W, H, Expected : Long_Float;
   begin
      for A of
        Grid'
          [[1.0, 1.0, 0.0, 0.0, 0.0],
           [2.0, 0.5, 0.0, 0.0, 0.0],
           [0.25, 3.0, 0.0, 0.0, 0.0]]
      loop
         W := A (1);
         H := A (2);
         Near
           (Value ("parallel_strips_offset", [W, W, 0.0, H, 0.0]),
            Value ("parallel_strips", A));
      end loop;
      for A of
        Grid'
          [[1.0, 2.0, 0.5, 1.0, 0.0],
           [2.0, 0.75, -0.4, 1.5, 0.0],
           [1.2, 1.2, 0.0, 0.8, 0.0]]
      loop
         Near
           (A (1) * Value ("parallel_strips_offset", A),
            A (2)
            * Value
                ("parallel_strips_offset", [A (2), A (1), -A (3), A (4), 0.0]),
            1.0E-13);
      end loop;
      for A of
        Grid'
          [[1.0, 1.0, 0.0, 0.0, 0.0],
           [2.0, 1.0, 0.0, 0.0, 0.0],
           [1.0, 3.0, 0.0, 0.0, 0.0]]
      loop
         W := A (1);
         H := A (2);
         Expected := (W + H - Fn.Sqrt (W * W + H * H)) / (2.0 * W);
         Near
           (Value ("strips_common_edge", [W, H, D.Pi / 2.0, 0.0, 0.0]),
            Expected,
            1.0E-14 * abs Expected);
      end loop;
      for A of Grid'[[1.0, 1.0, 0.0, 0.0, 0.0], [2.0, 0.5, 0.0, 0.0, 0.0]] loop
         Assert
           (Value ("strips_common_edge", [A (1), A (2), 0.5, 0.0, 0.0])
            > Value ("strips_common_edge", [A (1), A (2), 1.5, 0.0, 0.0])
            and then Value
                       ("strips_common_edge", [A (1), A (2), 1.5, 0.0, 0.0])
                     > Value
                         ("strips_common_edge", [A (1), A (2), 2.5, 0.0, 0.0]),
            "factor falls with angle");
      end loop;
   end Strip_Properties;
   --  Given Rust tube cases, when evaluated, limits and reciprocity hold.
   procedure Tube_Properties (Object : in out Test) is
      pragma Unreferenced (Object);
      F, Last : Long_Float := Long_Float'Last;
   begin
      Near
        (Value ("parallel_cylinders", [1.0, 2.0, 0.0, 0.0, 0.0]),
         0.5 - 1.0 / D.Pi,
         4.0 * D.Epsilon * (0.5 - 1.0 / D.Pi));
      Near
        (Value ("plane_to_tube_row", [1.0, 1.0, 0.0, 0.0, 0.0]),
         1.0,
         2.0 * D.Epsilon);
      Near
        (Value ("plane_to_tube_row", [1.0, 1.0E6, 0.0, 0.0, 0.0]),
         D.Pi / 2.0 * 1.0E-6,
         1.0E-6 * (D.Pi / 2.0 * 1.0E-6));
      for A of
        Grid'
          [[1.0, 1.0, 2.0, 0.0, 0.0],
           [0.5, 0.9, 1.0, 0.0, 0.0],
           [0.2, 3.0, 4.0, 0.0, 0.0],
           [1.0E-4, 1.0E-3, 1.0, 0.0, 0.0]]
      loop
         F := Value ("strip_to_cylinder", [A (1), 0.0, A (2), A (3), 0.0]);
         Near
           (Value ("strip_to_cylinder", [A (1), -A (2), A (2), A (3), 0.0]),
            F,
            1.0E-14 * abs F);
      end loop;
      for A of
        Grid'
          [[1.0, 2.0, 0.0, 0.0, 0.0],
           [1.0, 4.0, 0.0, 0.0, 0.0],
           [0.5, 3.0, 0.0, 0.0, 0.0],
           [2.0, 40.0, 0.0, 0.0, 0.0]]
      loop
         Near
           (Value
              ("parallel_cylinders_unequal", [A (1), A (1), A (2), 0.0, 0.0]),
            Value ("parallel_cylinders", A),
            1.0E-12);
      end loop;
      for A of
        Grid'
          [[1.0, 2.0, 3.5, 0.0, 0.0],
           [0.3, 1.1, 2.0, 0.0, 0.0],
           [1.0, 1.0E-3, 1.5, 0.0, 0.0]]
      loop
         Near
           (A (1) * Value ("parallel_cylinders_unequal", A),
            A (2)
            * Value
                ("parallel_cylinders_unequal",
                 [A (2), A (1), A (3), 0.0, 0.0]),
            1.0E-12 * Long_Float'Max (A (1), A (2)));
      end loop;
      for Distance of Numbers'[3.0, 3.5, 4.0, 10.0, 100.0] loop
         F :=
           Value
             ("parallel_cylinders_unequal", [1.0, 2.0, Distance, 0.0, 0.0]);
         Assert (F < Last and then F > 0.0, "factor falls with distance");
         Last := F;
      end loop;
   end Tube_Properties;
   procedure Compare
     (Name : String; Points : Grid; Difference : Boolean := False);
   procedure Compare
     (Name : String; Points : Grid; Difference : Boolean := False)
   is
      A                : Args;
      Reference, Scale : Long_Float;
      function Hypot (X, Y : Long_Float) return Long_Float
      is (Fn.Sqrt (X * X + Y * Y));
   begin
      for Point of Points loop
         for I in A'Range loop
            A (I) := Long_Float (Float (Point (I)));
         end loop;
         Reference := Value (Name, A);
         Scale := abs Reference;
         if Name = "crossed_strings" then
            Scale := (A (1) + A (2)) / (2.0 * A (3));
         elsif Difference then
            Scale :=
              (Hypot (A (3) + A (2), A (4))
               + Hypot (A (3) - A (1), A (4))
               + Hypot (A (3), A (4))
               + Hypot ((A (3) + A (2)) - A (1), A (4)))
              / (2.0 * A (1));
         end if;
         Near
           (Long_Float (Single (Name, A).Value),
            Reference,
            (if Name = "parallel_cylinders_unequal"
             then 1.0E-6
             else 32.0 * Long_Float (S.Epsilon) * Scale));
      end loop;
   end Compare;
   --  Given rounded f32 inputs, when both types run, the Rust bounds hold.
   procedure Precision (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      Compare
        ("crossed_strings",
         [[2.0, 1.0, 1.0, 0.0, 0.0], [4.0, 2.5, 1.5, 0.0, 0.0]]);
      Compare
        ("parallel_strips",
         [[1.0, 1.0, 0.0, 0.0, 0.0], [2.5, 0.75, 0.0, 0.0, 0.0]]);
      Compare
        ("strips_common_edge",
         [[1.0, 1.0, 1.2, 0.0, 0.0], [0.5, 2.0, 0.8, 0.0, 0.0]]);
      Compare
        ("parallel_strips_offset",
         [[1.0, 1.0, 0.0, 1.0, 0.0], [1.0, 1.5, 2.0, 0.8, 0.0]],
         True);
      Compare
        ("parallel_cylinders",
         [[1.0, 2.0, 0.0, 0.0, 0.0], [1.0, 10.0, 0.0, 0.0, 0.0]]);
      Compare
        ("concentric_cylinders",
         [[1.0, 2.0, 0.0, 0.0, 0.0], [3.0, 7.0, 0.0, 0.0, 0.0]]);
      Compare
        ("plane_to_tube_row",
         [[1.0, 1.0, 0.0, 0.0, 0.0], [1.0, 10.0, 0.0, 0.0, 0.0]]);
      Compare
        ("strip_to_cylinder",
         [[0.5, -1.0, 1.0, 2.0, 0.0], [0.25, 0.0, 1.0, 1.0, 0.0]]);
      Compare ("parallel_cylinders_unequal", [[1.0, 2.0, 3.5, 0.0, 0.0]]);
   end Precision;
   procedure Bad (Name : String; A : Args; Field, Reason : String);
   procedure Bad (Name : String; A : Args; Field, Reason : String) is
      R : constant D.Result := Eval (Name, A);
   begin
      Assert
        (R.Kind = Invalid_Input
         and then R.Failure.Name = Field
         and then R.Failure.Reason = Reason,
         Name);
   end Bad;
   procedure Error_Order;
   procedure Error_Order is
   begin
      Bad
        ("crossed_strings",
         [0.0, 0.0, 0.0, 0.0, 0.0],
         "crossed",
         "must be greater than 0");
      Bad
        ("parallel_strips",
         [0.0, 0.0, 0.0, 0.0, 0.0],
         "w",
         "must be greater than 0");
      Bad
        ("strips_common_edge",
         [1.0, 0.0, 0.0, 0.0, 0.0],
         "w2",
         "must be greater than 0");
      Bad
        ("parallel_strips_offset",
         [1.0, 1.0, D.Nan, 0.0, 0.0],
         "s",
         "must be finite");
      Bad
        ("strip_to_cylinder",
         [1.0, 2.0, 1.0, 0.0, 0.0],
         "b2",
         "must be greater than b1");
   end Error_Order;
   --  Given bad inputs, when checked, the first name and reason match Rust.
   procedure Errors (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      Error_Order;
      for Angle of Numbers'[0.0, D.Pi] loop
         Bad
           ("strips_common_edge",
            [1.0, 1.0, Angle, 0.0, 0.0],
            "angle",
            "must be greater than 0 and less than pi");
      end loop;
      Assert
        (Eval ("crossed_strings", [1.0, 2.0, 1.0, 0.0, 0.0]).Kind = No_Value,
         "strings outside range");
      Bad
        ("parallel_cylinders",
         [1.0, 1.5, 0.0, 0.0, 0.0],
         "d",
         "must be at least 2 r");
      Bad
        ("strip_to_cylinder",
         [2.0, 0.0, 1.0, 1.0, 0.0],
         "c",
         "must be greater than r");
      Bad
        ("parallel_cylinders",
         [-1.0, 0.0, 0.0, 0.0, 0.0],
         "r",
         "must be at least 0");
      Bad
        ("concentric_cylinders",
         [1.0, 1.0, 0.0, 0.0, 0.0],
         "r_outer",
         "must be greater than r_inner");
      Bad
        ("plane_to_tube_row",
         [2.0, 1.0, 0.0, 0.0, 0.0],
         "s",
         "must be at least d");
      Bad
        ("strip_to_cylinder",
         [0.5, 2.0, 1.0, 1.0, 0.0],
         "b2",
         "must be greater than b1");
      Bad
        ("parallel_cylinders_unequal",
         [0.0, 1.0, 3.0, 0.0, 0.0],
         "r1",
         "must be greater than 0");
      Assert
        (Eval
           ("parallel_cylinders_unequal",
            [8.0E307, 8.0E307, 1.7E308, 0.0, 0.0])
           .Kind
         = No_Value,
         "double intermediate overflow");
      Assert
        (Single
           ("parallel_cylinders_unequal", [1.0E38, 1.0E38, 2.0E38, 0.0, 0.0])
           .Kind
         = No_Value,
         "single intermediate overflow");
   end Errors;
end Two_D_Tests;
