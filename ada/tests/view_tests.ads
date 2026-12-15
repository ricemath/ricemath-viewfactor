with AUnit.Test_Fixtures;

package View_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Fixtures (Object : in out Test);
   procedure Properties (Object : in out Test);
end View_Tests;
