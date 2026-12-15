with AUnit.Test_Fixtures;

package Sphere_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Fixtures (Object : in out Test);
   procedure Properties (Object : in out Test);
   procedure Errors (Object : in out Test);
end Sphere_Tests;
