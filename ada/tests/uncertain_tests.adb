--  Copyright (c) 2026 Kevin J. Rice
with Ada.Strings.Fixed;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Viewfactor.Double;
with Ricemath_Viewfactor.Generic_Real.Tubes_2D;
with Ricemath_Viewfactor.Generic_Real.Cones;
with Ricemath_Viewfactor.Generic_Real.Cylinder_Enclosure;
with Ricemath_Viewfactor.Generic_Real.Disk_Pairs;
with Ricemath_Viewfactor.Generic_Real.Element_Views;
with Ricemath_Viewfactor.Generic_Real.Sphere_Views;
with Ricemath_Viewfactor.Generic_Real.Strips_2D;
with Ricemath_Viewfactor.Generic_Real.Rectangle_Pairs;
with Ricemath_Viewfactor.Generic_Real.Offset_Rectangles;

package body Uncertain_Tests is
   package D renames Ricemath_Viewfactor.Double;
   package Tubes is new D.Tubes_2D;
   package Cones is new D.Cones;
   package Cyl is new D.Cylinder_Enclosure;
   package Disks is new D.Disk_Pairs;
   package Elem is new D.Element_Views;
   package Spheres is new D.Sphere_Views;
   package Strips is new D.Strips_2D;
   package Rect is new D.Rectangle_Pairs;
   package Offs is new D.Offset_Rectangles;
   use Ricemath_Viewfactor;
   Reference : constant String := "tests/data/uncertain_reference.tsv";
   type Numbers is array (1 .. D.Max_Inputs) of Long_Float;

   function Split (Field : String) return Numbers;
   function Split (Field : String) return Numbers is
      Result : Numbers := [others => 0.0];
      First  : Positive := Field'First;
      Count  : Natural := 0;
   begin
      for I in Field'First .. Field'Last + 1 loop
         if I > Field'Last or else Field (I) = ',' then
            Count := Count + 1;
            Result (Count) := Fixture_Reader.Number (Field (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      return Result;
   end Split;

   function Close (A, B : Long_Float) return Boolean
   is (abs (A - B) <= 1.0e-12 * (abs B + 1.0e-3));

   function Measure (V, U : Numbers; I : Positive) return D.Measured
   is ((Value => V (I), Std_Dev => U (I)));
   function Run (Name : String; V, U : Numbers) return D.Uncertain_Result;
   function Run (Name : String; V, U : Numbers) return D.Uncertain_Result is
   begin
      if Name = "parallel_cylinders" then
         return
           Tubes.Parallel_Cylinders (Measure (V, U, 1), Measure (V, U, 2));
      elsif Name = "concentric_cylinders" then
         return
           Tubes.Concentric_Cylinders (Measure (V, U, 1), Measure (V, U, 2));
      elsif Name = "plane_to_tube_row" then
         return Tubes.Plane_To_Tube_Row (Measure (V, U, 1), Measure (V, U, 2));
      elsif Name = "strip_to_cylinder" then
         return
           Tubes.Strip_To_Cylinder
             (Measure (V, U, 1),
              Measure (V, U, 2),
              Measure (V, U, 3),
              Measure (V, U, 4));
      elsif Name = "parallel_cylinders_unequal" then
         return
           Tubes.Parallel_Cylinders_Unequal
             (Measure (V, U, 1), Measure (V, U, 2), Measure (V, U, 3));
      elsif Name = "cone_lateral_to_base" then
         return Cones.Cone_Lateral_To_Base (Measure (V, U, 1));
      elsif Name = "cone_lateral_to_lateral" then
         return Cones.Cone_Lateral_To_Lateral (Measure (V, U, 1));
      elsif Name = "frustum_end_to_lateral" then
         return
           Cones.Frustum_End_To_Lateral
             (Measure (V, U, 1), Measure (V, U, 2), Measure (V, U, 3));
      elsif Name = "frustum_lateral_to_end" then
         return
           Cones.Frustum_Lateral_To_End
             (Measure (V, U, 1), Measure (V, U, 2), Measure (V, U, 3));
      elsif Name = "frustum_lateral_to_lateral" then
         return
           Cones.Frustum_Lateral_To_Lateral
             (Measure (V, U, 1), Measure (V, U, 2), Measure (V, U, 3));
      elsif Name = "cylinder_end_to_end" then
         return Cyl.Cylinder_End_To_End (Measure (V, U, 1), Measure (V, U, 2));
      elsif Name = "cylinder_end_to_side" then
         return
           Cyl.Cylinder_End_To_Side (Measure (V, U, 1), Measure (V, U, 2));
      elsif Name = "cylinder_side_to_end" then
         return
           Cyl.Cylinder_Side_To_End (Measure (V, U, 1), Measure (V, U, 2));
      elsif Name = "cylinder_side_to_self" then
         return
           Cyl.Cylinder_Side_To_Self (Measure (V, U, 1), Measure (V, U, 2));
      elsif Name = "coaxial_disks" then
         return
           Disks.Coaxial_Disks
             (Measure (V, U, 1), Measure (V, U, 2), Measure (V, U, 3));
      elsif Name = "disk_to_coaxial_annulus" then
         return
           Disks.Disk_To_Coaxial_Annulus
             (Measure (V, U, 1),
              Measure (V, U, 2),
              Measure (V, U, 3),
              Measure (V, U, 4));
      elsif Name = "annulus_to_coaxial_disk" then
         return
           Disks.Annulus_To_Coaxial_Disk
             (Measure (V, U, 1),
              Measure (V, U, 2),
              Measure (V, U, 3),
              Measure (V, U, 4));
      elsif Name = "annulus_to_coaxial_annulus" then
         return
           Disks.Annulus_To_Coaxial_Annulus
             (Measure (V, U, 1),
              Measure (V, U, 2),
              Measure (V, U, 3),
              Measure (V, U, 4),
              Measure (V, U, 5));
      elsif Name = "concentric_spheres" then
         return
           Spheres.Concentric_Spheres (Measure (V, U, 1), Measure (V, U, 2));
      elsif Name = "crossed_strings" then
         return
           Strips.Crossed_Strings
             (Measure (V, U, 1), Measure (V, U, 2), Measure (V, U, 3));
      elsif Name = "element_to_parallel_rectangle" then
         return
           Elem.Element_To_Parallel_Rectangle
             (Measure (V, U, 1), Measure (V, U, 2), Measure (V, U, 3));
      elsif Name = "element_to_coaxial_disk" then
         return
           Elem.Element_To_Coaxial_Disk (Measure (V, U, 1), Measure (V, U, 2));
      elsif Name = "element_to_parallel_rectangle_offset" then
         return
           Elem.Element_To_Parallel_Rectangle_Offset
             (Measure (V, U, 1),
              Measure (V, U, 2),
              Measure (V, U, 3),
              Measure (V, U, 4),
              Measure (V, U, 5));
      elsif Name = "element_to_parallel_disk_offset" then
         return
           Elem.Element_To_Parallel_Disk_Offset
             (Measure (V, U, 1), Measure (V, U, 2), Measure (V, U, 3));
      elsif Name = "element_to_parallel_annulus_offset" then
         return
           Elem.Element_To_Parallel_Annulus_Offset
             (Measure (V, U, 1),
              Measure (V, U, 2),
              Measure (V, U, 3),
              Measure (V, U, 4));
      elsif Name = "parallel_strips" then
         return Strips.Parallel_Strips (Measure (V, U, 1), Measure (V, U, 2));
      elsif Name = "strips_common_edge" then
         return
           Strips.Strips_Common_Edge
             (Measure (V, U, 1), Measure (V, U, 2), Measure (V, U, 3));
      elsif Name = "parallel_strips_offset" then
         return
           Strips.Parallel_Strips_Offset
             (Measure (V, U, 1),
              Measure (V, U, 2),
              Measure (V, U, 3),
              Measure (V, U, 4));
      elsif Name = "parallel_rectangles" then
         return
           Rect.Parallel_Rectangles
             (Measure (V, U, 1), Measure (V, U, 2), Measure (V, U, 3));
      elsif Name = "perpendicular_rectangles" then
         return
           Rect.Perpendicular_Rectangles
             (Measure (V, U, 1), Measure (V, U, 2), Measure (V, U, 3));
      elsif Name = "sphere_to_coaxial_disk" then
         return
           Spheres.Sphere_To_Coaxial_Disk
             (Measure (V, U, 1), Measure (V, U, 2));
      elsif Name = "sphere_to_rectangle_corner" then
         return
           Spheres.Sphere_To_Rectangle_Corner
             (Measure (V, U, 1), Measure (V, U, 2), Measure (V, U, 3));
      elsif Name = "sphere_to_parallel_rectangle_offset" then
         return
           Spheres.Sphere_To_Parallel_Rectangle_Offset
             (Measure (V, U, 1),
              Measure (V, U, 2),
              Measure (V, U, 3),
              Measure (V, U, 4),
              Measure (V, U, 5));
      elsif Name = "sphere_to_coaxial_annulus" then
         return
           Spheres.Sphere_To_Coaxial_Annulus
             (Measure (V, U, 1), Measure (V, U, 2), Measure (V, U, 3));
      elsif Name = "element_to_perpendicular_rectangle" then
         return
           Elem.Element_To_Perpendicular_Rectangle
             (Measure (V, U, 1), Measure (V, U, 2), Measure (V, U, 3));
      elsif Name = "element_to_sphere" then
         return Elem.Element_To_Sphere (Measure (V, U, 1), Measure (V, U, 2));
      elsif Name = "element_to_perpendicular_rectangle_offset" then
         return
           Elem.Element_To_Perpendicular_Rectangle_Offset
             (Measure (V, U, 1),
              Measure (V, U, 2),
              Measure (V, U, 3),
              Measure (V, U, 4),
              Measure (V, U, 5));
      elsif Name = "coaxial_cylinders_outer_to_inner" then
         return
           Cyl.Coaxial_Cylinders_Outer_To_Inner
             (Measure (V, U, 1), Measure (V, U, 2), Measure (V, U, 3));
      elsif Name = "coaxial_cylinders_inner_to_outer" then
         return
           Cyl.Coaxial_Cylinders_Inner_To_Outer
             (Measure (V, U, 1), Measure (V, U, 2), Measure (V, U, 3));
      elsif Name = "coaxial_cylinders_outer_to_self" then
         return
           Cyl.Coaxial_Cylinders_Outer_To_Self
             (Measure (V, U, 1), Measure (V, U, 2), Measure (V, U, 3));
      elsif Name = "coaxial_cylinders_outer_to_end" then
         return
           Cyl.Coaxial_Cylinders_Outer_To_End
             (Measure (V, U, 1), Measure (V, U, 2), Measure (V, U, 3));
      elsif Name = "parallel_rectangles_offset" then
         return
           Offs.Parallel_Rectangles_Offset
             ((Measure (V, U, 1),
               Measure (V, U, 2),
               Measure (V, U, 3),
               Measure (V, U, 4)),
              (Measure (V, U, 5),
               Measure (V, U, 6),
               Measure (V, U, 7),
               Measure (V, U, 8)),
              Measure (V, U, 9));
      elsif Name = "perpendicular_rectangles_offset" then
         return
           Offs.Perpendicular_Rectangles_Offset
             ((Measure (V, U, 1),
               Measure (V, U, 2),
               Measure (V, U, 3),
               Measure (V, U, 4)),
              (Measure (V, U, 5),
               Measure (V, U, 6),
               Measure (V, U, 7),
               Measure (V, U, 8)));
      end if;
      raise Program_Error with Name;
   end Run;

   function Covered (Name : String) return Boolean
   is (Name
       in "parallel_cylinders"
        | "concentric_cylinders"
        | "plane_to_tube_row"
        | "strip_to_cylinder"
        | "parallel_cylinders_unequal"
        | "cone_lateral_to_base"
        | "cone_lateral_to_lateral"
        | "frustum_end_to_lateral"
        | "frustum_lateral_to_end"
        | "frustum_lateral_to_lateral"
        | "cylinder_end_to_end"
        | "cylinder_end_to_side"
        | "cylinder_side_to_end"
        | "cylinder_side_to_self"
        | "coaxial_disks"
        | "disk_to_coaxial_annulus"
        | "annulus_to_coaxial_disk"
        | "annulus_to_coaxial_annulus"
        | "concentric_spheres"
        | "crossed_strings"
        | "element_to_parallel_rectangle"
        | "element_to_coaxial_disk"
        | "element_to_parallel_rectangle_offset"
        | "element_to_parallel_disk_offset"
        | "element_to_parallel_annulus_offset"
        | "parallel_strips"
        | "strips_common_edge"
        | "parallel_strips_offset"
        | "parallel_rectangles"
        | "perpendicular_rectangles"
        | "sphere_to_coaxial_disk"
        | "sphere_to_rectangle_corner"
        | "sphere_to_parallel_rectangle_offset"
        | "sphere_to_coaxial_annulus"
        | "element_to_perpendicular_rectangle"
        | "element_to_sphere"
        | "element_to_perpendicular_rectangle_offset"
        | "coaxial_cylinders_outer_to_inner"
        | "coaxial_cylinders_inner_to_outer"
        | "coaxial_cylinders_outer_to_self"
        | "coaxial_cylinders_outer_to_end"
        | "parallel_rectangles_offset"
        | "perpendicular_rectangles_offset");

   procedure Reference_Table (Object : in out Test) is
      pragma Unreferenced (Object);
      T    : constant Fixture_Reader.Table := Fixture_Reader.Read (Reference);
      Seen : Natural := 0;
      Fcol : constant Natural := Fixture_Reader.Col (T, "function");
      Icol : constant Natural := Fixture_Reader.Col (T, "inputs");
      Scol : constant Natural := Fixture_Reader.Col (T, "std_devs");
      Gcol : constant Natural := Fixture_Reader.Col (T, "gradient");
      Ocol : constant Natural := Fixture_Reader.Col (T, "std_dev");
   begin
      Assert (Fcol * Icol * Scol * Gcol * Ocol > 0, "reference columns");
      for Row of T.Rows loop
         declare
            Name : constant String := Row (Fcol);
         begin
            if Covered (Name) then
               declare
                  V : constant Numbers := Split (Row (Icol));
                  U : constant Numbers := Split (Row (Scol));
                  G : constant Numbers := Split (Row (Gcol));
                  R : constant D.Uncertain_Result := Run (Name, V, U);
               begin
                  Seen := Seen + 1;
                  Assert (R.Kind = Success, Name & ": " & D.Image (R));
                  Assert
                    (Close (R.Std_Dev, Fixture_Reader.Number (Row (Ocol))),
                     Name & " std_dev");
                  for I in 1 .. R.Count loop
                     Assert
                       (Close (R.Gradient (I), G (I)),
                        Name & " gradient" & Integer'Image (I));
                  end loop;
               end;
            end if;
         end;
      end loop;
      Assert (Seen = 86, "86 rows compared:" & Natural'Image (Seen));
   end Reference_Table;

   procedure Plain_Literals (Object : in out Test) is
      pragma Unreferenced (Object);
      --  Literals select the plain overload: no qualified expression.
      P : constant D.Result := Tubes.Parallel_Cylinders (1.0, 3.0);
      Q : constant D.Result := Tubes.Strip_To_Cylinder (1.0, -1.0, 2.0, 3.0);
      M : constant D.Uncertain_Result :=
        Tubes.Parallel_Cylinders ((1.0, 0.01), (3.0, 0.03));
      N : constant D.Uncertain_Result :=
        Tubes.Strip_To_Cylinder
          ((1.0, 0.01), (-1.0, 0.01), (2.0, 0.02), (3.0, 0.03));
   begin
      Assert (P.Kind = Success and then M.Kind = Success, "success");
      Assert (P.Value = M.Value, "same bits");
      Assert (Q.Value = N.Value, "same bits, four inputs");
   end Plain_Literals;

   procedure Exact_Inputs (Object : in out Test) is
      pragma Unreferenced (Object);
      P : constant D.Result :=
        Tubes.Parallel_Cylinders_Unequal (1.0, 2.0, 4.0);
      M : constant D.Uncertain_Result :=
        Tubes.Parallel_Cylinders_Unequal ((1.0, 0.0), (2.0, 0.0), (4.0, 0.0));
   begin
      Assert (M.Kind = Success and then M.Std_Dev = 0.0, "std_dev is 0");
      Assert (M.Value = P.Value, "same bits");
   end Exact_Inputs;

   procedure Near_Limit_Note (Object : in out Test) is
      pragma Unreferenced (Object);
      M : constant D.Uncertain_Result :=
        Tubes.Parallel_Cylinders ((1.0, 0.01), (2.1, 0.1));
      Q : constant D.Uncertain_Result :=
        Tubes.Parallel_Cylinders ((1.0, 0.01), (3.0, 0.03));
   begin
      Assert (M.Kind = Success, "full result, no exception");
      Assert (D.Image (M) = "near_limit: d", "note: " & D.Image (M));
      Assert (M.Std_Dev > 0.0, "std_dev given");
      Assert (D.Image (Q) = "none", "no note away from the limit");
      Assert (D.Value (M) = M.Value, "value readable");
   end Near_Limit_Note;

   procedure Names_Std (Item : D.Uncertain_Result);
   procedure Names_Std (Item : D.Uncertain_Result) is
   begin
      Assert
        (Item.Kind = Invalid_Input and then Item.Failure.Name = "std_dev",
         "names std_dev");
   end Names_Std;

   procedure Errors_Name_Reason (Object : in out Test) is
      pragma Unreferenced (Object);
      Inf          : constant Long_Float := Fixture_Reader.Number ("inf");
      Nan          : constant Long_Float := Fixture_Reader.Number ("nan");
      Bad          : constant D.Uncertain_Result :=
        Tubes.Concentric_Cylinders ((1.0, -0.1), (2.0, 0.1));
      Big          : constant D.Uncertain_Result :=
        Tubes.Concentric_Cylinders ((1.0, 0.1), (2.0, Inf));
      Not_A_Number : constant D.Uncertain_Result :=
        Tubes.Concentric_Cylinders ((1.0, Nan), (2.0, 0.1));
      Core         : constant D.Uncertain_Result :=
        Tubes.Concentric_Cylinders ((2.0, 0.1), (1.0, 0.1));
      Raised       : Boolean := False;
   begin
      Names_Std (Bad);
      Names_Std (Big);
      Names_Std (Not_A_Number);
      Assert (Core.Kind = Invalid_Input, "core error");
      Assert (Core.Failure.Name = "r_outer", "core error names the input");
      begin
         Assert (D.Value (Core) = 0.0, "unreachable");
      exception
         when D.Uncertain_Error =>
            Raised := True;
      end;
      Assert (Raised, "Value raises Uncertain_Error");
      Assert
        (Ada.Strings.Fixed.Index (D.Image (Bad), "std_dev") > 0,
         "Image names std_dev");
   end Errors_Name_Reason;

   procedure New_Forms_Bits_And_Notes (Object : in out Test) is
      pragma Unreferenced (Object);
      C1  : constant D.Result := Cones.Cone_Lateral_To_Base (0.5);
      C2  : constant D.Uncertain_Result :=
        Cones.Cone_Lateral_To_Base ((0.5, 0.01));
      Y1  : constant D.Result := Cyl.Cylinder_Side_To_Self (1.0, 2.0);
      Y2  : constant D.Uncertain_Result :=
        Cyl.Cylinder_Side_To_Self ((1.0, 0.01), (2.0, 0.02));
      E1  : constant D.Result :=
        Elem.Element_To_Parallel_Rectangle_Offset (-1.0, 2.0, 0.0, 3.0, 1.5);
      E2  : constant D.Uncertain_Result :=
        Elem.Element_To_Parallel_Rectangle_Offset
          ((-1.0, 0.01), (2.0, 0.01), (0.0, 0.01), (3.0, 0.01), (1.5, 0.01));
      N1  : constant D.Uncertain_Result :=
        Disks.Coaxial_Disks ((1.0, 0.01), (1.0, 0.01), (0.01, 0.01));
      N2  : constant D.Uncertain_Result :=
        Cones.Cone_Lateral_To_Base ((0.01, 0.01));
      Bad : constant D.Uncertain_Result :=
        Cyl.Cylinder_End_To_End ((1.0, -1.0), (2.0, 0.1));
   begin
      --  Value bits equal the plain result; the seam at x = 0 is smooth.
      Assert (C1.Value = C2.Value, "cone bits");
      Assert (Y1.Value = Y2.Value, "cylinder bits");
      Assert (E1.Value = E2.Value, "offset rectangle bits (corner at 0)");
      Assert (D.Image (E2) = "none", "no note: " & D.Image (E2));
      Assert (D.Image (N1) = "near_limit: h", "h note: " & D.Image (N1));
      Assert
        (D.Image (N2) = "near_limit: half_angle",
         "half_angle note: " & D.Image (N2));
      Assert (Bad.Kind = Invalid_Input, "bad std_dev refused");
      Assert (Bad.Failure.Name = "std_dev", "names std_dev");
   end New_Forms_Bits_And_Notes;
end Uncertain_Tests;
