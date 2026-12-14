--  Copyright (c) 2026 Kevin J. Rice
--  Reader for the .tsv fixture files of tests/fixtures/.

with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Unbounded;

package Fixture_Reader is
   use Ada.Strings.Unbounded;

   package Field_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   package Row_Vectors is new
     Ada.Containers.Indefinite_Vectors
       (Positive, Field_Vectors.Vector, Field_Vectors."=");

   Fixture_Error : exception;
   --  The message names the file and the line.

   type Table is record
      Name    : Unbounded_String;
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   function Read (Path : String) return Table;
   --  Skips lines that start with '#'. A row with another field count
   --  raises Fixture_Error.

   function Parse (Text, Name : String; Line_Skipped : Boolean := False)
     return Table;

   function Col (T : Table; Name : String) return Natural;
   --  Index of a column, or 0 when it is absent.

   function Number (Field : String) return Long_Float;
   --  nan, inf, -inf and decimal text. Raises Fixture_Error on bad text.

   function Is_Absent (Field : String) return Boolean
   is (Field = "-");
end Fixture_Reader;
