--  Copyright (c) 2026 Kevin J. Rice

with Ada.Characters.Latin_1;
with Ada.Containers.Indefinite_Vectors;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Doc_Example;

package body Doc_Tests is
   package Line_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   subtype Lines is Line_Vectors.Vector;

   Page : constant String := "docs/ada.md";

   function Read (Path : String) return Lines;
   function Read (Path : String) return Lines is
      File   : Ada.Text_IO.File_Type;
      Result : Lines;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read;

   function Split (Text : String) return Lines;
   function Split (Text : String) return Lines is
      Result : Lines;
      First  : Positive := Text'First;
   begin
      for Index in Text'Range loop
         if Text (Index) = Ada.Characters.Latin_1.LF then
            Result.Append (Text (First .. Index - 1));
            First := Index + 1;
         end if;
      end loop;
      if First <= Text'Last then
         Result.Append (Text (First .. Text'Last));
      end if;
      return Result;
   end Split;

   function Block
     (Doc : Lines; Marker : String; First : out Positive) return Lines;
   --  Return the lines after Marker and the next fence, up to the closing
   --  fence. First is set to the page line number of the first of them.
   function Block
     (Doc : Lines; Marker : String; First : out Positive) return Lines
   is
      Result : Lines;
      Index  : Positive := 1;
   begin
      while Index <= Natural (Doc.Length) and then Doc (Index) /= Marker loop
         Index := Index + 1;
      end loop;
      Assert (Index + 1 <= Natural (Doc.Length), Page & ": no " & Marker);
      Index := Index + 2;
      First := Index;
      while Index <= Natural (Doc.Length) and then Doc (Index) /= "```" loop
         Result.Append (Doc (Index));
         Index := Index + 1;
      end loop;
      return Result;
   end Block;

   function Difference
     (Have : Lines; First : Positive; Want : Lines) return Natural;
   --  Return the page line number of the first line of Want that the block
   --  does not hold, or 0 when the block equals Want.
   function Difference
     (Have : Lines; First : Positive; Want : Lines) return Natural
   is
      Count : constant Natural :=
        Natural'Max (Natural (Have.Length), Natural (Want.Length));
   begin
      for Offset in 1 .. Count loop
         if Offset > Natural (Have.Length)
           or else Offset > Natural (Want.Length)
           or else Have (Offset) /= Want (Offset)
         then
            return First + Offset - 1;
         end if;
      end loop;
      return 0;
   end Difference;

   function Message (Line : Positive) return String
   is (Page & ": output line" & Positive'Image (Line) & " differs");

   function Marked_Code return Lines;
   function Marked_Code return Lines is
      Source : constant Lines := Read ("ada/examples/doc_example.adb");
      Result : Lines;
      Inside : Boolean := False;
   begin
      for Line of Source loop
         if Line = "   --  docs:end" then
            Inside := False;
         elsif Inside then
            Result.Append (Line);
         elsif Line = "   --  docs:start" then
            Inside := True;
         end if;
      end loop;
      return Result;
   end Marked_Code;

   procedure Example_Matches_Document (Object : in out Test) is
      pragma Unreferenced (Object);
      Doc        : constant Lines := Read (Page);
      Code_First : Positive;
      Out_First  : Positive;
      Code       : constant Lines :=
        Block
          (Doc, "<!-- code of ada/examples/doc_example.adb -->", Code_First);
      Output     : constant Lines :=
        Block
          (Doc, "<!-- output of ada/examples/example_main.adb -->", Out_First);
      Dedented   : Lines;
      Bad        : Natural;
   begin
      for Line of Marked_Code loop
         Dedented.Append
           (if Line'Length >= 3
              and then Line (Line'First .. Line'First + 2) = "   "
            then Line (Line'First + 3 .. Line'Last)
            else Line);
      end loop;
      Bad := Difference (Code, Code_First, Dedented);
      Assert
        (Bad = 0, Page & ": code line" & Natural'Image (Bad) & " differs");
      Bad := Difference (Output, Out_First, Split (Doc_Example.Output));
      if Bad /= 0 then
         declare
            Actual : constant Lines := Split (Doc_Example.Output);
            Index  : constant Positive := Bad - Out_First + 1;
         begin
            Assert
              (False,
               Message (Bad)
               & (if Index <= Natural (Actual.Length)
                  then ", program prints: " & Actual (Index)
                  else ", program prints no such line"));
         end;
      end if;
   end Example_Matches_Document;

   procedure Changed_Line_Is_Named (Object : in out Test) is
      pragma Unreferenced (Object);
      Doc       : constant Lines := Read (Page);
      Out_First : Positive;
      Output    : Lines :=
        Block
          (Doc, "<!-- output of ada/examples/example_main.adb -->", Out_First);
      Bad       : Natural;
   begin
      Output.Replace_Element (1, Output.Element (1) & " x");
      Bad := Difference (Output, Out_First, Split (Doc_Example.Output));
      Assert (Bad = Out_First, "a changed line is not found");
      Assert
        (Ada.Strings.Fixed.Index (Message (Bad), Positive'Image (Bad)) > 0,
         "the message does not name the line");
   end Changed_Line_Is_Named;

   function Starts (Line, Label : String) return Boolean
   is (Line'Length >= Label'Length
       and then Line (Line'First .. Line'First + Label'Length - 1) = Label);

   function Has (Section : Lines; Label : String) return Boolean;
   function Has (Section : Lines; Label : String) return Boolean is
   begin
      for Line of Section loop
         if Starts (Line, Label) then
            return True;
         end if;
      end loop;
      return False;
   end Has;

   function Section (Doc : Lines; Name : String) return Lines;
   --  Return the lines of the "### Name" section of the page.
   function Section (Doc : Lines; Name : String) return Lines is
      Result : Lines;
      Inside : Boolean := False;
   begin
      for Line of Doc loop
         if Line = "### " & Name then
            Inside := True;
         elsif Inside
           and then Line'Length >= 3
           and then Line (Line'First .. Line'First + 2) in "## " | "###"
         then
            exit;
         elsif Inside then
            Result.Append (Line);
         end if;
      end loop;
      return Result;
   end Section;

   procedure Check_Spec (Doc : Lines; Path : String);
   procedure Check_Spec (Doc : Lines; Path : String) is
      Spec : constant Lines := Read (Path);
   begin
      for Line of Spec loop
         if Line'Length > 12
           and then Line (Line'First .. Line'First + 11) = "   function "
         then
            declare
               Rest : constant String := Line (Line'First + 12 .. Line'Last);
               Stop : constant Natural := Ada.Strings.Fixed.Index (Rest, " ");
               Name : constant String :=
                 (if Stop = 0 then Rest else Rest (Rest'First .. Stop - 1));
               Part : constant Lines := Section (Doc, Name);
            begin
               Assert (not Part.Is_Empty, Page & ": no section " & Name);
               Assert (Has (Part, "**Call:**"), Name & " has no call");
               Assert (Has (Part, "**Units:**"), Name & " has no units");
               Assert (Has (Part, "**Errors:**"), Name & " has no errors");
               Assert (Has (Part, "**Example:**"), Name & " has no example");
            end;
         end if;
      end loop;
   end Check_Spec;

   procedure Every_Function_Has_A_Section (Object : in out Test) is
      pragma Unreferenced (Object);
      Doc    : constant Lines := Read (Page);
      Search : Ada.Directories.Search_Type;
      Item   : Ada.Directories.Directory_Entry_Type;
      Count  : Natural := 0;
   begin
      Ada.Directories.Start_Search
        (Search, "ada/src", "ricemath_viewfactor-generic_real-*.ads");
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Item);
         --  The Duals helper is internal arithmetic: it has no section.
         if Ada.Directories.Simple_Name (Item)
           /= "ricemath_viewfactor-generic_real-duals.ads"
         then
            Check_Spec (Doc, Ada.Directories.Full_Name (Item));
            Count := Count + 1;
         end if;
      end loop;
      Ada.Directories.End_Search (Search);
      Assert (Count = 10, "expected 10 generic function packages");
   end Every_Function_Has_A_Section;

   procedure Alire_Fields (Object : in out Test) is
      pragma Unreferenced (Object);
      Toml : constant Lines := Read ("ada/alire.toml");
   begin
      for Line of Toml loop
         if Starts (Line, "description = ") then
            Assert (Line'Length - 16 <= 72, "the description is too long");
         end if;
      end loop;
      Assert (Has (Toml, "description = "), "description");
      Assert (Has (Toml, "long-description = "), "long-description");
      Assert (Has (Toml, "licenses = "), "licenses");
      Assert (Has (Toml, "tags = "), "tags");
      Assert (Has (Toml, "authors = [""Kevin J. Rice""]"), "authors");
      Assert
        (Has (Toml, "maintainers = [""Kevin J. Rice <info@ricemath.com>""]"),
         "maintainers");
      Assert (Has (Toml, "maintainers-logins = [""justanyone""]"), "logins");
      Assert
        (Has (Toml, "website = ""https://ricemath.com/viewfactor"""),
         "website");
      Assert (Has (Toml, "name = ""ricemath_viewfactor"""), "name");
   end Alire_Fields;
end Doc_Tests;
