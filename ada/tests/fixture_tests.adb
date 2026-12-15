with Ada.Containers;
with Ada.Characters.Latin_1;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Interfaces;
with Replay;
with Ricemath_Viewfactor;
with Ricemath_Viewfactor.Libm_Double;
with Ada.Unchecked_Conversion;

package body Fixture_Tests is
   use AUnit.Assertions;
   use type Ada.Containers.Count_Type;

   package R renames Replay;

   function Header_Rows (Path : String) return Natural;
   procedure Check (Path : String);

   function Header_Rows (Path : String) return Natural is
      --  The "N rows" count that the generator writes in the file header.
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      loop
         declare
            Line  : constant String := Ada.Text_IO.Get_Line (File);
            Stop  : constant Natural :=
              Ada.Strings.Fixed.Index (Line, " rows");
            First : Natural := Stop;
         begin
            if Line (1) = '#' and then Stop > 0 then
               while Line (First - 1) in '0' .. '9' loop
                  First := First - 1;
               end loop;
               Ada.Text_IO.Close (File);
               return Natural'Value (Line (First .. Stop - 1));
            end if;
         end;
      end loop;
   end Header_Rows;

   procedure Check (Path : String) is
      T : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
   begin
      Assert (Natural (T.Rows.Length) = Header_Rows (Path), Path & ": rows");
      Assert (Fixture_Reader.Col (T, "function") = 1, "column function");
      Assert (Fixture_Reader.Col (T, "no_such_column") = 0, "absent column");
   end Check;

   procedure Row_Counts (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      Check ("tests/fixtures/values.tsv");
      Check ("tests/fixtures/values_f32.tsv");
   end Row_Counts;

   procedure Bad_Row_Names_Line (Object : in out Test) is
      pragma Unreferenced (Object);
      use Ada.Characters.Latin_1;
      Text : constant String :=
        "# comment" & LF & "a" & HT & "b" & LF & "1" & HT & "2" & LF
        & "3" & LF;
   begin
      Assert (Fixture_Reader.Parse (Text, "t.tsv").Rows.Length = 99, "x");
   exception
      when E : Fixture_Reader.Fixture_Error =>
         Assert
           (Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (E), "t.tsv: 4") = 1,
            "message names line 4");
   end Bad_Row_Names_Line;

   procedure Number_Forms (Object : in out Test) is
      pragma Unreferenced (Object);
      use Fixture_Reader;
   begin
      Assert (Number ("nan") /= Number ("nan"), "nan");
      Assert (Number ("-inf") = -Number ("inf"), "inf");
      Assert (Number ("0.1") = 0.1 and Is_Absent ("-"), "decimal");
   end Number_Forms;

   procedure Replay_Rules (Object : in out Test) is
      pragma Unreferenced (Object);
      use Ricemath_Viewfactor;
      Nan : constant Long_Float := Fixture_Reader.Number ("nan");
   begin
      Assert (R.Within_Bound (1.0, 1.0, 0.0, False, 0.0), "equal");
      Assert (not R.Within_Bound (Nan, 1.0, 0.0, False, 1.0), "nan");
      Assert (R.Within_Bound (1.0, 1.0, 1.5, True, 0.1), "x far ok");
      Assert (R.Same_Bits (Nan, Nan), "nan bits");
      Assert (not R.Same_Bits (0.0, -0.0), "signed zero");
      Assert (R.Error_Matches ("InvalidInput:a", Invalid_Input, "a"), "ie");
      Assert (not R.Error_Matches ("NoValue", Invalid_Input, ""), "nv");
   end Replay_Rules;

   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   function Hex (Text : String) return Long_Float
   is (From_Bits (Interfaces.Unsigned_64'Value ("16#" & Text & "#")));

   procedure Log_Bits (Object : in out Test) is
      pragma Unreferenced (Object);
      T : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("ada/tests/data/libm_f64.tsv");
   begin
      Assert (T.Rows.Length > 50, "expected values exist");
      for Row of T.Rows loop
         Assert
           (R.Same_Bits
              (Ricemath_Viewfactor.Libm_Double.Log (Hex (Row (1))),
               Hex (Row (2))),
            "log bits for " & Row (1));
      end loop;
   end Log_Bits;
end Fixture_Tests;
