with Ada.Numerics.Generic_Elementary_Functions;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader, Replay;
with Ricemath_Viewfactor.Single, Ricemath_Viewfactor.Double;
with Ricemath_Viewfactor.Generic_Real.Cylinder_Enclosure;
with Ricemath_Viewfactor.Generic_Real.Disk_Pairs;
with Ricemath_Viewfactor.Generic_Real.Element_Views;

with Ricemath_Viewfactor.Generic_Real.Rectangle_Pairs;
with Ricemath_Viewfactor.Generic_Real.Offset_Rectangles;

package body View_Tests is
   use Ricemath_Viewfactor;
   package Rd renames Fixture_Reader;
   package D renames Ricemath_Viewfactor.Double;
   package S renames Ricemath_Viewfactor.Single;
   function Eval (Name : String; A : Arguments) return V.Result is
      package Cylinders is new V.Cylinder_Enclosure;
      use Cylinders;
      package Disks is new V.Disk_Pairs;
      package Elements is new V.Element_Views;
      use Disks, Elements;
      package P is new V.Rectangle_Pairs;
      package O is new V.Offset_Rectangles;
      function Rect (I : Positive) return V.Rect
      is (Number (A (I)),
          Number (A (I + 1)),
          Number (A (I + 2)),
          Number (A (I + 3)));
      X : constant Number := Number (A (1));
      Y : constant Number := Number (A (2));
      Z : constant Number := Number (A (3));
      W : constant Number := Number (A (4));
      Q : constant Number := Number (A (5));
   begin
      if Name = "cylinder_end_to_end" then
         return Cylinder_End_To_End (X, Y);
      elsif Name = "cylinder_end_to_side" then
         return Cylinder_End_To_Side (X, Y);
      elsif Name = "cylinder_side_to_end" then
         return Cylinder_Side_To_End (X, Y);
      elsif Name = "cylinder_side_to_self" then
         return Cylinder_Side_To_Self (X, Y);
      elsif Name = "coaxial_disks" then
         return Coaxial_Disks (X, Y, Z);
      elsif Name = "disk_to_coaxial_annulus" then
         return Disk_To_Coaxial_Annulus (X, Y, Z, W);
      elsif Name = "annulus_to_coaxial_disk" then
         return Annulus_To_Coaxial_Disk (X, Y, Z, W);
      elsif Name = "annulus_to_coaxial_annulus" then
         return Annulus_To_Coaxial_Annulus (X, Y, Z, W, Q);
      elsif Name = "element_to_parallel_rectangle" then
         return Element_To_Parallel_Rectangle (X, Y, Z);
      elsif Name = "element_to_perpendicular_rectangle" then
         return Element_To_Perpendicular_Rectangle (X, Y, Z);
      elsif Name = "element_to_coaxial_disk" then
         return Element_To_Coaxial_Disk (X, Y);
      elsif Name = "element_to_sphere" then
         return Element_To_Sphere (X, Y);
      elsif Name = "element_to_parallel_rectangle_offset" then
         return Element_To_Parallel_Rectangle_Offset (X, Y, Z, W, Q);
      elsif Name = "element_to_perpendicular_rectangle_offset" then
         return Element_To_Perpendicular_Rectangle_Offset (X, Y, Z, W, Q);
      elsif Name = "element_to_parallel_disk_offset" then
         return Element_To_Parallel_Disk_Offset (X, Y, Z);
      elsif Name = "element_to_parallel_annulus_offset" then
         return Element_To_Parallel_Annulus_Offset (X, Y, Z, W);
      elsif Name = "parallel_rectangles" then
         return P.Parallel_Rectangles (X, Y, Z);
      elsif Name = "perpendicular_rectangles" then
         return P.Perpendicular_Rectangles (X, Y, Z);
      elsif Name = "parallel_rectangles_offset" then
         return
           O.Parallel_Rectangles_Offset (Rect (1), Rect (5), Number (A (9)));
      elsif Name = "perpendicular_rectangles_offset" then
         return O.Perpendicular_Rectangles_Offset (Rect (1), Rect (5));
      else
         raise Program_Error with "unknown view " & Name;
      end if;
   end Eval;
   generic
      type Number is digits <>;
      with package V is new Ricemath_Viewfactor.Generic_Real (Number);
   procedure Check_File
     (Path      : String;
      Expected  : Natural;
      Cylinder  : Boolean := False;
      Rectangle : Boolean := False);
   procedure Check_File
     (Path      : String;
      Expected  : Natural;
      Cylinder  : Boolean := False;
      Rectangle : Boolean := False)
   is
      T    : constant Rd.Table := Rd.Read (Path);
      Fc   : constant Natural := Rd.Col (T, "function");
      Ec   : constant Natural := Rd.Col (T, "error");
      Oc   : constant Natural := Rd.Col (T, "o");
      Sc   : constant Natural := Rd.Col (T, "scale");
      Kc   : constant Natural := Rd.Col (T, "k");
      Xc   : constant Natural := Rd.Col (T, "x");
      A1   : constant Natural := Rd.Col (T, "a1");
      Seen : Natural := 0;
      function Call is new Eval (Number, V);
      function Wide is new Eval (Long_Float, D);
   begin
      for Row of T.Rows loop
         declare
            Name : constant String := Row (Fc);
            A    : Arguments (1 .. 9) := [others => 1.0];
         begin
            if (if Rectangle
                then
                  Name = "parallel_rectangles"
                  or else Name = "perpendicular_rectangles"
                  or else Name = "parallel_rectangles_offset"
                  or else Name = "perpendicular_rectangles_offset"
                elsif Cylinder
                then Name'Length > 9 and then Name (1 .. 9) = "cylinder_"
                else
                  Name = "coaxial_disks"
                  or else Name = "disk_to_coaxial_annulus"
                  or else (Name'Length > 8 and then Name (1 .. 8) = "annulus_")
                  or else (Name'Length > 8
                           and then Name (1 .. 8) = "element_"))
            then
               Seen := Seen + 1;
               for I in A'Range loop
                  if A1 + I - 1 < Ec and then Row (A1 + I - 1) /= "-" then
                     A (I) :=
                       Long_Float (Number (Rd.Number (Row (A1 + I - 1))));
                  end if;
               end loop;
               declare
                  R : constant V.Result := Call (Name, A);
                  function N (Column : Positive) return Long_Float
                  is (Rd.Number (Row (Column)));
               begin
                  Assert
                    ((if Row (Ec) /= "-"
                      then
                        Replay.Error_Matches
                          (Row (Ec),
                           R.Kind,
                           (if R.Kind = Invalid_Input
                            then R.Failure.Name
                            else ""))
                      else
                        R.Kind = Success
                        and then Replay.Within_Bound
                                   (Long_Float (R.Value),
                                    N (Oc),
                                    (if Rd.Is_Absent (Row (Xc))
                                     then 0.0
                                     else N (Xc)),
                                    not Rd.Is_Absent (Row (Xc)),
                                    N (Kc) * Long_Float (V.Epsilon) * N (Sc))),
                     Name & " " & Long_Float'Image (A (1)));
                  if Rectangle
                    and then Number'Machine_Mantissa = 24
                    and then R.Kind = Success
                  then
                     Assert
                       (Replay.Within_Bound
                          (Long_Float (R.Value),
                           Wide (Name, A).Value,
                           0.0,
                           False,
                           2.0 * N (Kc) * Long_Float (V.Epsilon) * N (Sc)),
                        Name & " precision");
                  end if;
               end;
            end if;
         end;
      end loop;
      Assert (Seen = Expected, "all view rows in " & Path);
   end Check_File;
   procedure Check_Double is new Check_File (Long_Float, D);
   procedure Check_Single is new Check_File (Float, S);
   procedure Cylinder_Fixtures (Single : Boolean) is
   begin
      if Single then
         Check_Single ("tests/fixtures/values_f32.tsv", 84, True);
      else
         Check_Double ("tests/fixtures/values.tsv", 84, True);
      end if;
   end Cylinder_Fixtures;
   procedure Fixtures (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      Check_Double ("tests/fixtures/values.tsv", 182, Rectangle => True);
      Check_Single ("tests/fixtures/values_f32.tsv", 182, Rectangle => True);
      Check_Double ("tests/data/perp_offset.tsv", 26, Rectangle => True);
      Check_Single ("tests/data/perp_offset_f32.tsv", 26, Rectangle => True);
      Check_Double ("tests/fixtures/values.tsv", 256);
      Check_Single ("tests/fixtures/values_f32.tsv", 256);
      Check_Double ("tests/data/annulus_pairs.tsv", 24);
      Check_Single ("tests/data/annulus_pairs_f32.tsv", 24);
      Check_Double ("tests/data/element_offset.tsv", 40);
      Check_Single ("tests/data/element_offset_f32.tsv", 40);
      Check_Double ("tests/data/element_disk_offset.tsv", 86);
      Check_Single ("tests/data/element_disk_offset_f32.tsv", 86);
   end Fixtures;
   generic
      type Number is digits <>;
      with package V is new Ricemath_Viewfactor.Generic_Real (Number);
   procedure Rectangles;
   procedure Rectangles is
      package Fn is new Ada.Numerics.Generic_Elementary_Functions (Number);
      package P is new V.Rectangle_Pairs;
      package O is new V.Offset_Rectangles;
      function Par (A, B, C : Number) return Number
      is (P.Parallel_Rectangles (A, B, C).Value);
      function Perp (A, B, C : Number) return Number
      is (P.Perpendicular_Rectangles (A, B, C).Value);
      function Off (A, B : V.Rect; Z : Number := 1.0) return Number
      is (O.Parallel_Rectangles_Offset (A, B, Z).Value);
      function Bend (A, B : V.Rect) return Number
      is (O.Perpendicular_Rectangles_Offset (A, B).Value);
      type Grid is array (Positive range <>) of Number;
      procedure Near (X, Y : Number; T : Long_Float := 1.0E-14);
      procedure Near (X, Y : Number; T : Long_Float := 1.0E-14) is
      begin
         Assert
           (abs (X - Y) <= Number'Max (Number (T), 256.0 * V.Epsilon),
            "rectangle property");
      end Near;
      A : constant V.Rect := (0.0, 1.0, 0.0, 2.0);
      B : constant V.Rect := (0.5, 2.5, -1.0, 1.0);
      C : constant V.Rect := (0.25, 2.0, -1.0, 2.0);
      E : constant V.Rect := (0.5, 1.5, -0.5, 1.0);
      type Triples is array (Positive range <>) of Grid (1 .. 3);
   begin
      for X of Grid'[1.0E-20, 1.0, 3.0E20] loop
         Near (Par (X, X, X) + 4.0 * Perp (X, X, X), 1.0);
      end loop;
      for T of Triples'[[1.0, 2.0, 3.0], [0.01, 5.0, 0.2], [40.0, 0.5, 7.0]]
      loop
         Near
           (Par (T (1), T (2), T (3))
            + 2.0 * Perp (T (2), T (3), T (1))
            + 2.0 * Perp (T (1), T (3), T (2)),
            1.0);
      end loop;
      for T of Triples'[[1.0, 2.0, 0.5], [1.0E-3, 4.0, 2.0], [300.0, 0.7, 1.0]]
      loop
         Near (Par (T (1), T (2), T (3)), Par (T (2), T (1), T (3)));
         Near
           (T (1) * Perp (T (1), T (2), T (3)),
            T (2) * Perp (T (2), T (1), T (3)));
      end loop;
      Near
        (Par (1.0E-5, 2.0E-5, 1.0),
         2.0E-10 / V.Pi,
         1.0E-9 * 2.0E-10 / Long_Float (V.Pi));
      Near (Perp (1.0, 3.0, 1.0E9), (4.0 - Fn.Sqrt (10.0)) / 2.0, 1.0E-7);
      for T of Triples'[[1.0, 1.0, 1.0], [2.0, 3.0, 1.0], [0.5, 1.5, 2.0]] loop
         Near
           (Off ((0.0, T (1), 0.0, T (2)), (0.0, T (1), 0.0, T (2)), T (3)),
            Par (T (1), T (2), T (3)),
            1.0E-12);
      end loop;
      for T of Triples'[[1.0, 1.0, 1.0], [0.1, 2.0, 3.0], [4.0, 0.2, 1.5]] loop
         Near
           (Bend ((0.0, T (1), 0.0, T (3)), (0.0, T (2), 0.0, T (3))),
            Perp (T (1), T (2), T (3)),
            2.0E-14);
      end loop;
      Near (2.0 * Off (A, B), 4.0 * Off (B, A), 1.0E-13);
      Near
        (Off (A, B),
         Off ((3.0, 4.0, -7.0, -5.0), (3.5, 5.5, -8.0, -6.0)),
         1.0E-13);
      Near
        (Off (A, B),
         Off (A, (0.5, 2.5, -1.0, 0.0)) + Off (A, (0.5, 2.5, 0.0, 1.0)),
         1.0E-13);
      Near (5.25 * Bend (C, E), 1.5 * Bend (E, C));
      Near
        (Bend (C, E),
         Bend (C, (0.5, 1.0, -0.5, 1.0)) + Bend (C, (1.0, 1.5, -0.5, 1.0)));
      Near
        (Bend (C, E),
         Bend (C, (0.5, 1.5, -0.5, 0.0)) + Bend (C, (0.5, 1.5, 0.0, 1.0)));
      Assert
        (P.Parallel_Rectangles (-1.0, V.Nan, 0.0).Failure.Name = "a",
         "order a");
      Assert
        (P.Parallel_Rectangles (1.0, V.Nan, 0.0).Failure.Name = "b",
         "order b");
      Assert
        (P.Perpendicular_Rectangles (1.0, 1.0, 0.0).Failure.Name = "l",
         "order l");
      Assert
        (P.Parallel_Rectangles (0.25, V.Max, 1.0).Kind = No_Value,
         "overflow at switch");
   end Rectangles;
   procedure Rectangles_Double is new Rectangles (Long_Float, D);
   procedure Rectangles_Single is new Rectangles (Float, S);
   generic
      type Number is digits <>;
      with package V is new Ricemath_Viewfactor.Generic_Real (Number);
   procedure Geometry;
   procedure Geometry is
      package Disks is new V.Disk_Pairs;
      package Elements is new V.Element_Views;
      use Disks, Elements;
      type Grid is array (Positive range <>) of Number;
      procedure Near (Differences : Grid);
      procedure Near (Differences : Grid) is
      begin
         for Delta_Value of Differences loop
            Assert (abs Delta_Value <= 64.0 * V.Epsilon, Delta_Value'Image);
         end loop;
      end Near;
      function Offset (X0, X1, Y0, Y1, C : Number) return V.Result
      renames Element_To_Parallel_Rectangle_Offset;
      function Perp (D0, Y0, Y1, Z0, Z1 : Number) return V.Result
      renames Element_To_Perpendicular_Rectangle_Offset;
      Previous : Number := 0.0;
      P        : constant Number := Offset (-0.5, 2.0, 0.2, 3.0, 1.0).Value;
   begin
      for R of Grid'[0.1, 1.0, 10.0, 1.0E4] loop
         declare
            F : constant Number := Coaxial_Disks (1.0, R, 1.0).Value;
         begin
            Assert (F >= Previous and then F <= 1.0, "disk monotonicity");
            Previous := F;
            Near ([F - R * R * Coaxial_Disks (R, 1.0, 1.0).Value]);
            Assert
              (Disk_To_Coaxial_Annulus (1.0, -0.0, R, 1.0).Value = F,
               "zero hole disk");
         end;
      end loop;
      for H of Grid'[0.01, 0.5, 2.0, 100.0] loop
         Near
           ([0.96
             * Annulus_To_Coaxial_Annulus (0.2, 1.0, 0.4, 1.5, H).Value
             - 2.09 * Annulus_To_Coaxial_Annulus (0.4, 1.5, 0.2, 1.0, H).Value,
             Annulus_To_Coaxial_Annulus (0.2, 1.0, 0.4, 1.5, H).Value
             - Annulus_To_Coaxial_Annulus (0.2, 1.0, 0.4, 0.95, H).Value
             - Annulus_To_Coaxial_Annulus (0.2, 1.0, 0.95, 1.5, H).Value,
             Annulus_To_Coaxial_Disk (0.0, 1.0, 2.0, H).Value
             - Coaxial_Disks (1.0, 2.0, H).Value]);
      end loop;
      for H of Grid'[1.0E-6, 0.2, 1.0, 1.0E6] loop
         for E of Grid'[0.0, 0.5, 1.0, 2.0, 10.0] loop
            Near
              ([Element_To_Parallel_Annulus_Offset (0.5, 1.0, H, E).Value
                + Element_To_Parallel_Disk_Offset (0.5, H, E).Value
                - Element_To_Parallel_Disk_Offset (1.0, H, E).Value]);
            if E >= 1.0 and then Number'Machine_Mantissa > 24 then
               Assert
                 (Element_To_Parallel_Disk_Offset (1.0, H, E + 1.0).Value
                  < Element_To_Parallel_Disk_Offset (1.0, H, E).Value,
                  "off axis decay");
            end if;
         end loop;
      end loop;
      Assert
        (abs (4.0
              * Element_To_Parallel_Rectangle (1.0E8, 1.0E8, 1.0).Value
              - 1.0)
         <= 1.0E-7
         and then abs (Element_To_Coaxial_Disk (1.0E8, 1.0).Value - 1.0)
                  <= 1.0E-15
         and then abs (2.0
                       * Element_To_Perpendicular_Rectangle
                           (1.0E8, 1.0E8, 1.0E-8)
                           .Value
                       - 0.5)
                  <= 1.0E-7,
         "plane, disk and perpendicular limits");
      Near
        ([P - Offset (-2.0, 0.5, 0.2, 3.0, 1.0).Value,
          P - Offset (-0.5, 2.0, -3.0, -0.2, 1.0).Value,
          Offset (-1.0, 1.0, -2.0, 2.0, 3.0).Value
          - 4.0 * Element_To_Parallel_Rectangle (1.0, 2.0, 3.0).Value,
          Perp (1.0, -0.5, 2.0, 0.2, 3.0).Value
          - Perp (1.0, -0.5, 2.0, 0.2, 1.0).Value
          - Perp (1.0, -0.5, 2.0, 1.0, 3.0).Value]);
   end Geometry;
   procedure Geometry_Double is new Geometry (Long_Float, D);
   procedure Geometry_Single is new Geometry (Float, S);
   procedure Properties (Object : in out Test) is
      pragma Unreferenced (Object);
      function Call is new Eval (Long_Float, D);
      R : constant D.Result :=
        Call ("coaxial_disks", [-1.0, D.Nan, 0.0, 1.0, 1.0]);
   begin
      Rectangles_Double;
      Rectangles_Single;
      Geometry_Double;
      Geometry_Single;
      Assert
        (R.Kind = Invalid_Input and then R.Failure.Name = "r1", "first error");
   end Properties;
end View_Tests;
