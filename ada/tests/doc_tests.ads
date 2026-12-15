--  Copyright (c) 2026 Kevin J. Rice

with AUnit.Test_Fixtures;

package Doc_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   --  Given docs/ada.md, when the example is run, then code and output agree.
   procedure Example_Matches_Document (Object : in out Test);
   --  Given one changed output line, when the check runs, then it names it.
   procedure Changed_Line_Is_Named (Object : in out Test);
   --  Given the public functions, when the page is read, then each has a
   --  section with call, units, errors and an example.
   procedure Every_Function_Has_A_Section (Object : in out Test);
   --  Given ada/alire.toml, when it is read, then the index fields exist.
   procedure Alire_Fields (Object : in out Test);
end Doc_Tests;
