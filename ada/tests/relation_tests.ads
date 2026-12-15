--  Copyright (c) 2026 Kevin J. Rice
with AUnit.Test_Fixtures;

package Relation_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Fixtures (Object : in out Test);
   procedure Properties (Object : in out Test);
end Relation_Tests;
