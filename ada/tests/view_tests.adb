with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions;      use AUnit.Assertions;
with Fixture_Reader, Replay;
with Ricemath_Viewfactor.Single, Ricemath_Viewfactor.Double;
with Ricemath_Viewfactor.Generic_Real.Disk_Pairs;
with Ricemath_Viewfactor.Generic_Real.Element_Views;

package body View_Tests is
   use Ricemath_Viewfactor;
   package Rd renames Fixture_Reader;
   package D renames Ricemath_Viewfactor.Double;
   package S renames Ricemath_Viewfactor.Single;
   type Arguments is array (1 .. 5) of Long_Float;
   generic
      type Number is digits <>;
      with package V is new Ricemath_Viewfactor.Generic_Real (Number);
   procedure Check_File (Path : String);
   procedure Check_File (Path : String) is
      package Disks is new V.Disk_Pairs;
      package Elements is new V.Element_Views;
      use Disks, Elements;
      T    : constant Rd.Table := Rd.Read (Path);
      Fc   : constant Natural := Rd.Col (T, "function");
      Ec   : constant Natural := Rd.Col (T, "error");
      Oc   : constant Natural := Rd.Col (T, "o");
      Sc   : constant Natural := Rd.Col (T, "scale");
      Kc   : constant Natural := Rd.Col (T, "k");
      Xc   : constant Natural := Rd.Col (T, "x");
      A1   : constant Natural := Rd.Col (T, "a1");
      Seen : Natural := 0;
      function Eval (Name : String; A : Arguments) return V.Result;
      function Eval (Name : String; A : Arguments) return V.Result is
         X : constant Number := Number (A (1));
         Y : constant Number := Number (A (2));
         Z : constant Number := Number (A (3));
         W : constant Number := Number (A (4));
         Q : constant Number := Number (A (5));
      begin
         if Name = "coaxial_disks" then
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
   begin
      for Row of T.Rows loop
         declare
            Name : constant String := Row (Fc);
            A    : Arguments := [others => 1.0];
         begin
            if Name = "coaxial_disks"
              or else Name = "disk_to_coaxial_annulus"
              or else (Name'Length > 8 and then Name (1 .. 8) = "annulus_")
              or else (Name'Length > 8 and then Name (1 .. 8) = "element_")
            then
               Seen := Seen + 1;
               for I in A'Range loop
                  if A1 + I - 1 < Ec and then Row (A1 + I - 1) /= "-" then
                     A (I) := Rd.Number (Row (A1 + I - 1));
                  end if;
               end loop;
               declare
                  R   : constant V.Result := Eval (Name, A);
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
      Assert (Seen > 0, "view rows in " & Path);
   end Check_File;
   procedure Check_Double is new Check_File (Long_Float, D);
   procedure Check_Single is new Check_File (Float, S);
   --  Given generated rows, when both types replay them, then O/X and errors
   --  pass.
   procedure Fixtures (Object : in out Test) is
      pragma Unreferenced (Object);
      type Paths is array (Positive range <>) of Unbounded_String;
      Files : constant Paths :=
        [To_Unbounded_String ("tests/fixtures/values"),
         To_Unbounded_String ("tests/data/annulus_pairs"),
         To_Unbounded_String ("tests/data/element_offset"),
         To_Unbounded_String ("tests/data/element_disk_offset")];
   begin
      for File of Files loop
         Check_Double (To_String (File) & ".tsv");
         Check_Single (To_String (File) & "_f32.tsv");
      end loop;
   end Fixtures;
   procedure Properties (Object : in out Test) is
      pragma Unreferenced (Object);
      package Disks is new D.Disk_Pairs;
      package Elements is new D.Element_Views;
      use Disks, Elements;
   begin
      Assert (Coaxial_Disks (1.0, 2.0, 1.0).Value > 0.0, "positive");
   end Properties;
end View_Tests;
