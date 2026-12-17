with AUnit.Test_Fixtures;

package Cone_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Fixtures (Object : in out Test);
   procedure Single_Precision (Object : in out Test);
   procedure Errors (Object : in out Test);
end Cone_Tests;
