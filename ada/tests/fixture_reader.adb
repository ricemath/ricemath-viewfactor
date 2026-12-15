--  Copyright (c) 2026 Kevin J. Rice

with Ada.Characters.Handling;
with Ada.Characters.Latin_1;
with Ada.Text_IO;
with Interfaces.C;
with Interfaces;
with Ada.Unchecked_Conversion;
with System;

package body Fixture_Reader is
   use type Ada.Containers.Count_Type;

   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   function C_Strtod
     (Text : Interfaces.C.char_array; End_Ptr : System.Address)
      return Interfaces.C.double
   with Import, Convention => C, External_Name => "strtod";

   function Number (Field : String) return Long_Float is
      Low : constant String := Ada.Characters.Handling.To_Lower (Field);
      Inf : constant Long_Float := From_Bits (16#7FF0_0000_0000_0000#);
   begin
      if Low = "nan" then
         return From_Bits (16#7FF8_0000_0000_0000#);
      elsif Low = "inf" or else Low = "+inf" then
         return Inf;
      elsif Low = "-inf" then
         return -Inf;
      elsif Low'Length = 0
        or else (for some C of Low =>
                   C not in '0' .. '9' | '.' | '-' | '+' | 'e')
      then
         raise Fixture_Error with "bad number '" & Field & "'";
      end if;
      return
        Long_Float (C_Strtod (Interfaces.C.To_C (Low), System.Null_Address));
   end Number;

   function Split (Line : String) return Field_Vectors.Vector;
   procedure Add (T : in out Table; Line, Name : String; No : Positive);

   function Split (Line : String) return Field_Vectors.Vector is
      Result : Field_Vectors.Vector;
      First  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Ada.Characters.Latin_1.HT then
            Result.Append (Line (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      Result.Append (Line (First .. Line'Last));
      return Result;
   end Split;

   procedure Add (T : in out Table; Line, Name : String; No : Positive) is
      Fields : Field_Vectors.Vector;
   begin
      if Line'Length > 0 and then Line (Line'First) = '#' then
         return;
      end if;
      Fields := Split (Line);
      if T.Columns.Is_Empty then
         T.Columns := Fields;
      elsif Fields.Length /= T.Columns.Length then
         raise Fixture_Error
           with Name & ":" & Positive'Image (No) & ": got"
                & Ada.Containers.Count_Type'Image (Fields.Length)
                & " fields, want"
                & Ada.Containers.Count_Type'Image (T.Columns.Length);
      else
         T.Rows.Append (Fields);
      end if;
   end Add;

   function Parse (Text, Name : String) return Table is
      Result : Table;
      First  : Positive := Text'First;
      No     : Natural := 0;
   begin
      for I in Text'Range loop
         if Text (I) = Ada.Characters.Latin_1.LF then
            No := No + 1;
            Add (Result, Text (First .. I - 1), Name, No);
            First := I + 1;
         end if;
      end loop;
      if First <= Text'Last then
         Add (Result, Text (First .. Text'Last), Name, No + 1);
      end if;
      return Result;
   end Parse;

   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      No     : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         No := No + 1;
         Add (Result, Ada.Text_IO.Get_Line (File), Path, No);
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read;

   function Col (T : Table; Name : String) return Natural is
   begin
      for I in 1 .. Natural (T.Columns.Length) loop
         if T.Columns (I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Col;
end Fixture_Reader;
