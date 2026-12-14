with Ada.Characters.Latin_1;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Containers;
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
   use type Interfaces.Unsigned_64;

   function Id (Item : Long_Float) return Long_Float
   is (Item);
   package R is new Replay (Long_Float, Id);

   function Header_Rows (Path : String) return Natural;
   procedure Check (Path : String);

   function Header_Rows (Path : String) return Natural is
      --  The "N rows" count that the generator writes in the file header.
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Stop : constant Natural := Ada.Strings.Fixed.Index (Line, " rows");
         begin
            if Line (1) = '#' and then Stop > 0 then
               declare
                  First : Natural := Stop;
               begin
                  while First > Line'First
                    and then Line (First - 1) in '0' .. '9'
                  loop
                     First := First - 1;
                  end loop;
                  Ada.Text_IO.Close (File);
                  return Natural'Value (Line (First .. Stop - 1));
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return 0;
   end Header_Rows;

   procedure Check (Path : String) is
      T : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
      Want : constant Natural := Header_Rows (Path);
   begin
      Assert (Want > 0, Path & ": header has no row count");
      Assert (Natural (T.Rows.Length) = Want, Path & ": row count");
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
      Raised : Boolean := False;
   begin
      begin
         declare
            T : constant Fixture_Reader.Table :=
              Fixture_Reader.Parse (Text, "t.tsv");
         begin
            Assert (T.Rows.Length = 99, "unreachable");
         end;
      exception
         when E : Fixture_Reader.Fixture_Error =>
            Raised := True;
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "t.tsv: 4:") = 1
               or else Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "t.tsv: 4") > 0,
               "message names line 4");
      end;
      Assert (Raised, "bad row must raise");
   end Bad_Row_Names_Line;

   procedure Number_Forms (Object : in out Test) is
      pragma Unreferenced (Object);
      use Fixture_Reader;
      Inf : constant Long_Float := Number ("inf");
   begin
      Assert (Number ("nan") /= Number ("nan"), "nan");
      Assert (Number ("inf") = Inf and Number ("-inf") = -Inf, "inf");
      Assert (Number ("0.1") = 0.1, "decimal");
      Assert (Is_Absent ("-") and not Is_Absent ("1"), "absent");
   end Number_Forms;

   procedure Replay_Rules (Object : in out Test) is
      pragma Unreferenced (Object);
      use Ricemath_Viewfactor;
      Nan : constant Long_Float := Fixture_Reader.Number ("nan");
   begin
      Assert (R.Within_Bound (1.0, 1.0, 0.0, False, 0.0), "equal");
      Assert (not R.Within_Bound (1.5, 1.0, 0.0, False, 0.1), "far");
      Assert (not R.Within_Bound (Nan, 1.0, 0.0, False, 1.0), "nan");
      Assert (R.Within_Bound (1.1, 1.0, 1.0, True, 0.1), "x ok");
      Assert (not R.Within_Bound (1.0, 1.0, 1.5, True, 0.1), "x far");
      Assert (R.Same_Bits (Nan, Nan), "nan bits");
      Assert (not R.Same_Bits (0.0, -0.0), "signed zero");
      Assert (R.Error_Matches ("InvalidInput:a", Invalid_Input, "a"), "ie");
      Assert (not R.Error_Matches ("InvalidInput:a", Invalid_Input, "b"), "n");
      Assert (R.Error_Matches ("NoValue", No_Value, ""), "nv");
      Assert (not R.Error_Matches ("NoValue", Invalid_Input, ""), "nv2");
   end Replay_Rules;

   function To_Bits is new
     Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   function Hex (Text : String) return Interfaces.Unsigned_64
   is (Interfaces.Unsigned_64'Value ("16#" & Text & "#"));

   procedure Log_Bits (Object : in out Test) is
      pragma Unreferenced (Object);
      T : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("ada/tests/data/libm_f64.tsv");
   begin
      Assert (T.Rows.Length > 50, "expected values exist");
      for Row of T.Rows loop
         declare
            X   : constant Long_Float := From_Bits (Hex (Row (1)));
            Got : constant Long_Float :=
              Ricemath_Viewfactor.Libm_Double.Log (X);
         begin
            Assert
              (R.Same_Bits (Got, From_Bits (Hex (Row (2)))),
               "log bits for " & Row (1));
         end;
      end loop;
      Assert (To_Bits (1.0) /= 0, "bits helper");
   end Log_Bits;
end Fixture_Tests;
