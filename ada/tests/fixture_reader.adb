--  Copyright (c) 2026 Kevin J. Rice

with Ada.Characters.Handling;
with Ada.Characters.Latin_1;
with Ada.Direct_IO;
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
        Long_Float
          (C_Strtod (Interfaces.C.To_C (Low), System.Null_Address));
   end Number;

   function Split (Line : String) return Field_Vectors.Vector;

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

   function Parse (Text, Name : String; Line_Skipped : Boolean := False)
     return Table
   is
      pragma Unreferenced (Line_Skipped);
      Result  : Table;
      First   : Positive := Text'First;
      Line_No : Natural := 0;

      procedure Take (Line : String);

      procedure Take (Line : String) is
      begin
         Line_No := Line_No + 1;
         if Line'Length > 0 and then Line (Line'First) = '#' then
            return;
         end if;
         declare
            Fields : constant Field_Vectors.Vector := Split (Line);
         begin
            if Result.Columns.Is_Empty then
               Result.Columns := Fields;
            elsif Fields.Length /= Result.Columns.Length then
               raise Fixture_Error
                 with Name & ":" & Natural'Image (Line_No) & ": got"
                      & Ada.Containers.Count_Type'Image (Fields.Length)
                      & " fields, want"
                      & Ada.Containers.Count_Type'Image
                          (Result.Columns.Length);
            else
               Result.Rows.Append (Fields);
            end if;
         end;
      end Take;
   begin
      Result.Name := To_Unbounded_String (Name);
      for I in Text'Range loop
         if Text (I) = Ada.Characters.Latin_1.LF then
            Take (Text (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      if First <= Text'Last then
         Take (Text (First .. Text'Last));
      end if;
      if Result.Columns.Is_Empty then
         raise Fixture_Error with Name & ": no column line";
      end if;
      return Result;
   end Parse;

   function Read (Path : String) return Table is
      package Char_IO is new Ada.Direct_IO (Character);
      File : Char_IO.File_Type;
   begin
      Char_IO.Open (File, Char_IO.In_File, Path);
      declare
         Size : constant Natural := Natural (Char_IO.Size (File));
         Text : String (1 .. Size);
      begin
         for I in Text'Range loop
            Char_IO.Read (File, Text (I));
         end loop;
         Char_IO.Close (File);
         return Parse (Text, Path);
      end;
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
