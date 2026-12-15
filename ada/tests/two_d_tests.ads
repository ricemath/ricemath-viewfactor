with AUnit.Test_Fixtures;

package Two_D_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Strip_Properties (Object : in out Test);
   procedure Tube_Properties (Object : in out Test);
   procedure Precision (Object : in out Test);
   procedure Errors (Object : in out Test);
end Two_D_Tests;
