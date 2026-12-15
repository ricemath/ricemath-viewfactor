with Ada.Numerics.Generic_Elementary_Functions;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader, Replay;
with Ricemath_Viewfactor.Single, Ricemath_Viewfactor.Double;
with Ricemath_Viewfactor.Generic_Real.Cylinder_Enclosure;
with Ricemath_Viewfactor.Generic_Real.Disk_Pairs;
with Ricemath_Viewfactor.Generic_Real.Element_Views;
with Ricemath_Viewfactor.Generic_Real.Sphere_Views;
with Ricemath_Viewfactor.Generic_Real.Strips_2D;
with Ricemath_Viewfactor.Generic_Real.Tubes_2D;

with Ricemath_Viewfactor.Generic_Real.Rectangle_Pairs;
with Ricemath_Viewfactor.Generic_Real.Offset_Rectangles;

package body View_Tests is
   use Ricemath_Viewfactor;
   package Rd renames Fixture_Reader;
   package D renames Ricemath_Viewfactor.Double;
   package S renames Ricemath_Viewfactor.Single;
   function Eval (Name : String; A : Arguments) return V.Result is
      package Cylinders is new V.Cylinder_Enclosure;
      package Disks is new V.Disk_Pairs;
      package Elements is new V.Element_Views;
      package Spheres is new V.Sphere_Views;
      package Strips is new V.Strips_2D;
      package Tubes is new V.Tubes_2D;
      use Cylinders, Disks, Elements, Spheres, Strips, Tubes;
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
      elsif Name = "sphere_to_coaxial_disk" then
         return Sphere_To_Coaxial_Disk (X, Y);
      elsif Name = "sphere_to_rectangle_corner" then
         return Sphere_To_Rectangle_Corner (X, Y, Z);
      elsif Name = "concentric_spheres" then
         return Concentric_Spheres (X, Y);
      elsif Name = "sphere_to_parallel_rectangle_offset" then
         return Sphere_To_Parallel_Rectangle_Offset (X, Y, Z, W, Q);
      elsif Name = "sphere_to_coaxial_annulus" then
         return Sphere_To_Coaxial_Annulus (X, Y, Z);
      elsif Name = "sphere_to_triangle" then
         return
           Sphere_To_Triangle
             ([X, Y, Z],
              [W, Q, Number (A (6))],
              [Number (A (7)), Number (A (8)), Number (A (9))]);
      elsif Name = "crossed_strings" then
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
         raise Program_Error with "unknown view " & Name;
      end if;
   end Eval;
   generic
      type Number is digits <>;
      with package V is new Ricemath_Viewfactor.Generic_Real (Number);
   procedure Check_File
     (Path     : String;
      Expected : Natural;
      Cylinder : Boolean := False;
      Sphere   : Boolean := False;
      Strips   : Boolean := False);
   procedure Check_File
     (Path     : String;
      Expected : Natural;
      Cylinder : Boolean := False;
      Sphere   : Boolean := False;
      Strips   : Boolean := False)
   is
      T    : constant Rd.Table := Rd.Read (Path);
      Fc   : constant Natural := Rd.Col (T, "function");
      Ec   : constant Natural := Rd.Col (T, "error");
      Oc   : constant Natural := Rd.Col (T, "o");
      Sc   : constant Natural := Rd.Col (T, "scale");
      Kc   : constant Natural := Rd.Col (T, "k");
      Xc   : constant Natural := Rd.Col (T, "x");
      Seen : Natural := 0;
      function Call is new Eval (Number, V);
      function Wide is new Eval (Long_Float, D);
   begin
      for Row of T.Rows loop
         declare
            Name : constant String := Row (Fc);
            A    : Arguments (1 .. 9) := [others => 1.0];
         begin
            if (if Strips
                then
                  Name
                  in "crossed_strings"
                   | "parallel_strips"
                   | "strips_common_edge"
                   | "parallel_strips_offset"
                   | "parallel_cylinders"
                   | "concentric_cylinders"
                   | "plane_to_tube_row"
                   | "strip_to_cylinder"
                   | "parallel_cylinders_unequal"
                elsif Sphere
                then
                  Name = "concentric_spheres"
                  or else (Name'Length > 7 and then Name (1 .. 7) = "sphere_")
                elsif Cylinder
                then Name'Length > 9 and then Name (1 .. 9) = "cylinder_"
                else
                  Name
                  in "parallel_rectangles"
                   | "perpendicular_rectangles"
                   | "parallel_rectangles_offset"
                   | "perpendicular_rectangles_offset"
                  or else Name = "coaxial_disks"
                  or else Name = "disk_to_coaxial_annulus"
                  or else (Name'Length > 8 and then Name (1 .. 8) = "annulus_")
                  or else (Name'Length > 8
                           and then Name (1 .. 8) = "element_"))
            then
               Seen := Seen + 1;
               for I in A'Range loop
                  declare
                     Column : constant Natural :=
                       Rd.Col
                         (T, "a" & Character'Val (Character'Pos ('0') + I));
                  begin
                     if Column /= 0 and then Row (Column) /= "-" then
                        A (I) :=
                          Long_Float (Number (Rd.Number (Row (Column))));
                     end if;
                  end;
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
                                    N (Kc) * Long_Float (V.Epsilon) * N (Sc))
                        and then (Number'Machine_Mantissa /= 24
                                  or else abs (Long_Float (R.Value)
                                               - Wide (Name, A).Value)
                                          <= 2.0
                                             * N (Kc)
                                             * Long_Float (V.Epsilon)
                                             * N (Sc))),
                     Name
                     & " "
                     & Number'Machine_Mantissa'Image
                     & " args "
                     & A (1)'Image
                     & A (2)'Image
                     & A (3)'Image
                     & " kind "
                     & R.Kind'Image
                     & (if R.Kind = Success
                        then
                          " got "
                          & R.Value'Image
                          & " oracle "
                          & Row (Oc)
                          & " k "
                          & Row (Kc)
                        else ""));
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
   --  Given sphere rows, when replayed in both types, bounds and errors match.
   procedure Sphere_Fixtures (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      Check_Single ("tests/fixtures/values_f32.tsv", 105, Sphere => True);
      Check_Single ("tests/data/sphere_offset_f32.tsv", 24, Sphere => True);
      Check_Double ("tests/fixtures/values.tsv", 105, Sphere => True);
      Check_Double ("tests/data/sphere_offset.tsv", 24, Sphere => True);
   end Sphere_Fixtures;
   --  Given all 2D rows, when replayed, both precisions meet each row bound.
   procedure Strips_Fixtures (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      Check_Double ("tests/fixtures/values.tsv", 339, Strips => True);
      Check_Single ("tests/fixtures/values_f32.tsv", 339, Strips => True);
      Check_Double ("tests/data/unequal_tubes.tsv", 31, Strips => True);
      Check_Single ("tests/data/unequal_tubes_f32.tsv", 31, Strips => True);
   end Strips_Fixtures;
   procedure Fixtures (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      Check_Double ("tests/data/perp_offset.tsv", 26);
      Check_Single ("tests/data/perp_offset_f32.tsv", 26);
      Check_Double ("tests/fixtures/values.tsv", 438);
      Check_Single ("tests/fixtures/values_f32.tsv", 438);
      Check_Double ("tests/data/annulus_pairs.tsv", 24);
      Check_Single ("tests/data/annulus_pairs_f32.tsv", 24);
      Check_Double ("tests/data/element_offset.tsv", 40);
      Check_Single ("tests/data/element_offset_f32.tsv", 40);
      Check_Double ("tests/data/element_disk_offset.tsv", 86);
      Check_Single ("tests/data/element_disk_offset_f32.tsv", 86);
   end Fixtures;
   package V renames D;
   subtype Number is Long_Float;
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
      Assert (abs (X - Y) <= T, "rectangle property");
   end Near;
   procedure Check_Tuple (X, Y, Z : Number);
   procedure Check_Tuple (X, Y, Z : Number) is
      Face : constant V.Rect := (0.0, X, 0.0, Y);
      Edge : constant V.Rect := (0.0, X, 0.0, Z);
      Side : constant V.Rect := (0.0, Y, 0.0, Z);
   begin
      Near (Par (X, Y, Z) + 2.0 * Perp (Y, Z, X) + 2.0 * Perp (X, Z, Y), 1.0);
      Near (Par (X, Y, Z), Par (Y, X, Z));
      Near (X * Perp (X, Y, Z), Y * Perp (Y, X, Z));
      if X in 0.1 .. 4.0 then
         Near (Off (Face, Face, Z), Par (X, Y, Z), 1.0E-12);
         Near (Bend (Edge, Side), Perp (X, Y, Z), 2.0E-14);
      end if;
   end Check_Tuple;
   procedure Rectangles;
   procedure Rectangles is
      A   : constant V.Rect := (0.0, 1.0, 0.0, 2.0);
      B   : constant V.Rect := (0.5, 2.5, -1.0, 1.0);
      C   : constant V.Rect := (0.25, 2.0, -1.0, 2.0);
      E   : constant V.Rect := (0.5, 1.5, -0.5, 1.0);
      Far : constant Number := 2.0E-10 / V.Pi;
   begin
      for X of Grid'[1.0E-20, 1.0, 3.0E20] loop
         Near (Par (X, X, X) + 4.0 * Perp (X, X, X), 1.0);
      end loop;
      Check_Tuple (1.0, 2.0, 3.0);
      Check_Tuple (0.01, 5.0, 0.2);
      Check_Tuple (40.0, 0.5, 7.0);
      Check_Tuple (1.0, 2.0, 0.5);
      Check_Tuple (1.0E-3, 4.0, 2.0);
      Check_Tuple (300.0, 0.7, 1.0);
      Check_Tuple (1.0, 1.0, 1.0);
      Check_Tuple (2.0, 3.0, 1.0);
      Check_Tuple (0.5, 1.5, 2.0);
      Check_Tuple (0.1, 2.0, 3.0);
      Check_Tuple (4.0, 0.2, 1.5);
      Near (Par (1.0E-5, 2.0E-5, 1.0), Far, 1.0E-9 * Far);
      Near (Perp (1.0, 3.0, 1.0E9), (4.0 - Fn.Sqrt (10.0)) / 2.0, 1.0E-7);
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
        (P.Parallel_Rectangles (-1.0, V.Nan, 0.0).Failure.Name = "a"
         and then P.Parallel_Rectangles (1.0, V.Nan, 0.0).Failure.Name = "b"
         and then P.Perpendicular_Rectangles (1.0, 1.0, 0.0).Failure.Name = "l"
         and then P.Parallel_Rectangles (0.25, V.Max, 1.0).Kind = No_Value,
         "rectangle order and overflow");
   end Rectangles;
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
      Rectangles;
      Geometry_Double;
      Geometry_Single;
      Assert
        (R.Kind = Invalid_Input and then R.Failure.Name = "r1", "first error");
   end Properties;
end View_Tests;
