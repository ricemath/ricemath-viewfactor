with Ada.Numerics.Generic_Elementary_Functions;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader, Replay;
with Ricemath_Viewfactor.Single, Ricemath_Viewfactor.Double;
with Ricemath_Viewfactor.Generic_Real.Cylinder_Enclosure;
with Ricemath_Viewfactor.Generic_Real.Disk_Pairs;
with Ricemath_Viewfactor.Generic_Real.Element_Views;
with Ricemath_Viewfactor.Generic_Real.Sphere_Views;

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
      use Cylinders, Disks, Elements, Spheres;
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
      Sphere   : Boolean := False);
   procedure Check_File
     (Path     : String;
      Expected : Natural;
      Cylinder : Boolean := False;
      Sphere   : Boolean := False)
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
            if (if Sphere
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
                                    N (Kc) * Long_Float (V.Epsilon) * N (Sc))
                        and then (Number'Machine_Mantissa /= 24
                                  or else abs (Long_Float (R.Value)
                                               - Wide (Name, A).Value)
                                          <= 2.0
                                             * N (Kc)
                                             * Long_Float (V.Epsilon)
                                             * N (Sc))),
                     Name & " " & Long_Float'Image (A (1)));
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
      Check_Tuple (40.0, 0
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 5524 bytes)
