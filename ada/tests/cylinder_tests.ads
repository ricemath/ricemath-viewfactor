--  Copyright (c) 2026 Kevin J. Rice
--  Tests of ada/src/...-cylinder_enclosure: the fixture replay in f64 and
--  f32, and the checks of the Rust function (error order, doc example).

with AUnit.Test_Fixtures;

package Cylinder_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Replay_F64 (Object : in out Test);
   procedure Replay_F32 (Object : in out Test);
   procedure Error_Order (Object : in out Test);
   procedure Properties (Object : in out Test);
   procedure Precision_Agreement (Object : in out Test);
   procedure Doc_Examples (Object : in out Test);
end Cylinder_Tests;
