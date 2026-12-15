with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader, Replay;
with Ricemath_Viewfactor.Single, Ricemath_Viewfactor.Double;
with Ricemath_Viewfactor.Generic_Real.Cylinder_Enclosure;
with Ricemath_Viewfactor.Generic_Real.Disk_Pairs;
with Ricemath_Viewfactor.Generic_Real.Element_Views;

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
      else
         raise Program_Error with "unknown view " & Name;
      end if;
   end Eval;
   generic
      type Number is digits <>;
      with package V is new Ricemath_Viewfactor.Generic_Real (Number);
   procedure Check_File
     (Path : String; Expected : Natural; Cylinder : Boolean := False);
   procedure Check_File
     (Path : String; Expected : Natural; Cylinder : Boolean := False)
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
   begin
      for Row of T.Rows loop
         declare
            Name : constant String := Row (Fc);
            A    : Arguments := [others => 1.0];
         begin
            if (if Cylinder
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
                     A (I) := Rd.Number (Row (A1 + I - 1));
                  end if;
               end loop;
               declare
                  R   : constant V.Result := Call (Name, A);
                  Bad : constant String :=
                    (if R.Kind = Invalid_Input then R.Failure.Name else "");
               begin
                  if Row (Ec) /= "-" then
                     Assert
                       (Replay.Error_Matches (Row (Ec), R.Kind, Bad),
                        Name & " error " & Row (Ec));
                  else
                     Assert (R.Kind = Success, Name & " value");
                     declare
                        O     : constant Long_Float := Rd.Number (Row (Oc));
                        Bound : constant Long_Float :=
                          Rd.Number (Row (Kc))
                          * Long_Float (V.Epsilon)
                          * Rd.Number (Row (Sc));
                        Has_X : constant Boolean :=
                          not Rd.Is_Absent (Row (Xc));
                        X     : constant Long_Float :=
                          (if Has_X then Rd.Number (Row (Xc)) else 0.0);
                     begin
                        Assert
                          (Replay.Within_Bound
                             (Long_Float (R.Value), O, X, Has_X, Bound),
                           Name & " route O/X " & Long_Float'Image (A (1)));
                     end;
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
   procedure Geometry;
   procedure Geometry is
      package Disks is new V.Disk_Pairs;
      package Elements is new V.Element_Views;
      use Disks, Elements;
      function Disk_Offset (R, H, E : Number) return V.Result
      renames Elements.Element_To_Parallel_Disk_Offset;
      function Annulus_Offset (Ri, Ro, H, E : Number) return V.Result
      renames Elements.Element_To_Parallel_Annulus_Offset;
      type Grid is array (Positive range <>) of Number;
      Tolerance : constant Number := 64.0 * V.Epsilon;
      Previous  : Number := 0.0;
      procedure Near (Left, Right : Number; Label : String);
      procedure Near (Left, Right : Number; Label : String) is
      begin
         Assert (abs (Left - Right) <= Tolerance, Label);
      end Near;
   begin
      for R of Grid'[0.1, 1.0, 10.0, 1.0E4] loop
         declare
            F : constant Number := Coaxial_Disks (1.0, R, 1.0).Value;
         begin
            Assert (F >= Previous and then F <= 1.0, "disk monotonicity");
            Previous := F;
            Near
              (F,
               R * R * Coaxial_Disks (R, 1.0, 1.0).Value,
               "disk reciprocity");
            Assert
              (Disk_To_Coaxial_Annulus (1.0, -0.0, R, 1.0).Value = F,
               "zero hole disk");
         end;
      end loop;
      for H of Grid'[0.01, 0.5, 2.0, 100.0] loop
         declare
            F     : constant Number :=
              Annulus_To_Coaxial_Annulus (0.2, 1.0, 0.4, 1.5, H).Value;
            G     : constant Number :=
              Annulus_To_Coaxial_Annulus (0.4, 1.5, 0.2, 1.0, H).Value;
            Split : constant Number :=
              Annulus_To_Coaxial_Annulus (0.2, 1.0, 0.4, 0.95, H).Value
              + Annulus_To_Coaxial_Annulus (0.2, 1.0, 0.95, 1.5, H).Value;
         begin
            Near (0.96 * F, 2.09 * G, "ring reciprocity");
            Near (F, Split, "target ring split");
            Near
              (Annulus_To_Coaxial_Disk (0.0, 1.0, 2.0, H).Value,
               Coaxial_Disks (1.0, 2.0, H).Value,
               "source disk limit");
         end;
      end loop;
      for H of Grid'[1.0E-6, 0.2, 1.0, 1.0E6] loop
         for E of Grid'[0.0, 0.5, 1.0, 2.0, 10.0] loop
            declare
               F : constant Number := Disk_Offset (1.0, H, E).Value;
            begin
               Near
                 (Annulus_Offset (0.5, 1.0, H, E).Value
                  + Disk_Offset (0.5, H, E).Value,
                  F,
                  "off axis additivity");
               if E >= 1.0 and then Number'Machine_Mantissa > 24 then
                  Assert
                    (Disk_Offset (1.0, H, E + 1.0).Value < F,
                     "off axis decay");
               end if;
            end;
         end loop;
      end loop;
   end Geometry;
   procedure Geometry_Double is new Geometry (Long_Float, D);
   procedure Geometry_Single is new Geometry (Float, S);
   procedure Properties (Object : in out Test) is
      pragma Unreferenced (Object);
      package Elements is new D.Element_Views;
      use Elements;
      function Parallel (A, B, C : Long_Float) return D.Result
      renames Elements.Element_To_Parallel_Rectangle;
      function Perpendicular (A, B, C : Long_Float) return D.Result
      renames Elements.Element_To_Perpendicular_Rectangle;
      function Coaxial (R, H : Long_Float) return D.Result
      renames Elements.Element_To_Coaxial_Disk;
      function Parallel_Offset (X0, X1, Y0, Y1, C : Long_Float) return D.Result
      renames Elements.Element_To_Parallel_Rectangle_Offset;
      function Perp_Offset (D0, Y0, Y1, Z0, Z1 : Long_Float) return D.Result
      renames Elements.Element_To_Perpendicular_Rectangle_Offset;
      function Perp (D0, Y0, Y1, Z0, Z1 : Long_Float) return D.Result
      renames Perp_Offset;
      function Call is new Eval (Long_Float, D);
      R : constant D.Result :=
        Call ("coaxial_disks", [-1.0, D.Nan, 0.0, 1.0, 1.0]);
      P : constant Long_Float :=
        Parallel_Offset (-0.5, 2.0, 0.2, 3.0, 1.0).Value;
   begin
      Assert
        (abs (4.0 * Parallel (1.0E8, 1.0E8, 1.0).Value - 1.0) <= 1.0E-7,
         "plane limit");
      Assert (abs (Coaxial (1.0E8, 1.0).Value - 1.0) <= 1.0E-15, "large disk");
      Assert
        (abs (2.0 * Perpendicular (1.0E8, 1.0E8, 1.0E-8).Value - 0.5)
         <= 1.0E-7,
         "perpendicular limit");
      Geometry_Double;
      Geometry_Single;
      Assert
        (R.Kind = Invalid_Input and then R.Failure.Name = "r1",
         "first error precedes nan and zero");
      Assert
        (abs (P - Parallel_Offset (-2.0, 0.5, 0.2, 3.0, 1.0).Value) < 1.0E-14,
         "x reflection");
      Assert
        (abs (P - Parallel_Offset (-0.5, 2.0, -3.0, -0.2, 1.0).Value)
         < 1.0E-14,
         "y reflection");
      Assert
        (abs (Parallel_Offset (-1.0, 1.0, -2.0, 2.0, 3.0).Value
              - 4.0 * Parallel (1.0, 2.0, 3.0).Value)
         < 1.0E-14,
         "rectangle tiling");
      Assert
        (abs (Perp (1.0, -0.5, 2.0, 0.2, 3.0).Value
              - Perp (1.0, -0.5, 2.0, 0.2, 1.0).Value
              - Perp (1.0, -0.5, 2.0, 1.0, 3.0).Value)
         < 1.0E-14,
         "perpendicular tiles");
   end Properties;
end View_Tests;
