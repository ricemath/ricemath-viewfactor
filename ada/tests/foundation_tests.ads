with AUnit.Test_Fixtures;

package Foundation_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Version_Matches (Object : in out Test);
   procedure Error_Text (Object : in out Test);
   procedure Constants_Match (Object : in out Test);
end Foundation_Tests;
