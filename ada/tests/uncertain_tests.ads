--  Copyright (c) 2026 Kevin J. Rice
with AUnit.Test_Fixtures;

package Uncertain_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   --  Scenarios of tests/features/uncertain_ada.feature, in Ada.
   procedure Reference_Table (Object : in out Test);
   procedure Plain_Literals (Object : in out Test);
   procedure Exact_Inputs (Object : in out Test);
   procedure Near_Limit_Note (Object : in out Test);
   procedure Errors_Name_Reason (Object : in out Test);
   procedure New_Forms_Bits_And_Notes (Object : in out Test);
end Uncertain_Tests;
