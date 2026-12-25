with Ada.Command_Line;
with AUnit.Reporter.Text, AUnit.Run, AUnit.Test_Caller, AUnit.Test_Suites;
with Foundation_Tests, Fixture_Tests, Cylinder_Tests, View_Tests;
with Relation_Tests, Sphere_Tests, Two_D_Tests, Doc_Tests;
with Cone_Tests, Uncertain_Tests, Polygon_Tests;

procedure Run_Tests is
   use type AUnit.Status;
   package Caller is new AUnit.Test_Caller (Foundation_Tests.Test);
   package FC is new AUnit.Test_Caller (Fixture_Tests.Test);
   package CC is new AUnit.Test_Caller (Cylinder_Tests.Test);
   package VC is new AUnit.Test_Caller (View_Tests.Test);
   package RC is new AUnit.Test_Caller (Relation_Tests.Test);
   package SC is new AUnit.Test_Caller (Sphere_Tests.Test);
   package TC is new AUnit.Test_Caller (Two_D_Tests.Test);
   package DC is new AUnit.Test_Caller (Doc_Tests.Test);
   package KC is new AUnit.Test_Caller (Cone_Tests.Test);
   package PC is new AUnit.Test_Caller (Polygon_Tests.Test);
   package UC is new AUnit.Test_Caller (Uncertain_Tests.Test);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create ("version", Foundation_Tests.Version_Matches'Access));
      Result.Add_Test
        (Caller.Create ("errors", Foundation_Tests.Error_Text'Access));
      Result.Add_Test
        (Caller.Create ("constants", Foundation_Tests.Constants_Match'Access));
      Result.Add_Test
        (FC.Create ("row counts", Fixture_Tests.Row_Counts'Access));
      Result.Add_Test
        (FC.Create ("bad row", Fixture_Tests.Bad_Row_Names_Line'Access));
      Result.Add_Test
        (FC.Create ("numbers", Fixture_Tests.Number_Forms'Access));
      Result.Add_Test
        (FC.Create ("replay rules", Fixture_Tests.Replay_Rules'Access));
      Result.Add_Test (FC.Create ("log bits", Fixture_Tests.Log_Bits'Access));
      Result.Add_Test
        (CC.Create ("cylinder f64", Cylinder_Tests.Replay_F64'Access));
      Result.Add_Test
        (CC.Create ("cylinder f32", Cylinder_Tests.Replay_F32'Access));
      Result.Add_Test
        (CC.Create ("cylinder errors", Cylinder_Tests.Error_Order'Access));
      Result.Add_Test
        (CC.Create ("cylinder examples", Cylinder_Tests.Doc_Examples'Access));
      Result.Add_Test
        (CC.Create ("cylinder properties", Cylinder_Tests.Properties'Access));
      Result.Add_Test
        (CC.Create
           ("cylinder precision", Cylinder_Tests.Precision_Agreement'Access));
      Result.Add_Test
        (VC.Create ("disk and element fixtures", View_Tests.Fixtures'Access));
      Result.Add_Test
        (VC.Create
           ("disk and element properties", View_Tests.Properties'Access));
      Result.Add_Test
        (RC.Create ("relations fixtures", Relation_Tests.Fixtures'Access));
      Result.Add_Test
        (RC.Create ("relations properties", Relation_Tests.Properties'Access));
      Result.Add_Test
        (VC.Create ("sphere fixtures", View_Tests.Sphere_Fixtures'Access));
      Result.Add_Test
        (SC.Create ("sphere properties", Sphere_Tests.Properties'Access));
      Result.Add_Test
        (SC.Create ("sphere errors", Sphere_Tests.Errors'Access));
      Result.Add_Test
        (TC.Create ("strips and tubes fixtures", Two_D_Tests.Fixtures'Access));
      Result.Add_Test
        (TC.Create
           ("2D Strip_Properties", Two_D_Tests.Strip_Properties'Access));
      Result.Add_Test
        (TC.Create ("2D Tube_Properties", Two_D_Tests.Tube_Properties'Access));
      Result.Add_Test
        (TC.Create ("2D Precision", Two_D_Tests.Precision'Access));
      Result.Add_Test (TC.Create ("2D Errors", Two_D_Tests.Errors'Access));
      Result.Add_Test
        (DC.Create ("doc example", Doc_Tests.Example_Matches_Document'Access));
      Result.Add_Test
        (DC.Create
           ("doc changed line", Doc_Tests.Changed_Line_Is_Named'Access));
      Result.Add_Test
        (DC.Create
           ("doc functions", Doc_Tests.Every_Function_Has_A_Section'Access));
      Result.Add_Test
        (DC.Create ("alire fields", Doc_Tests.Alire_Fields'Access));
      Result.Add_Test
        (KC.Create ("cone fixtures", Cone_Tests.Fixtures'Access));
      Result.Add_Test (KC.Create ("cone errors", Cone_Tests.Errors'Access));
      Result.Add_Test
        (PC.Create ("polygon fixtures", Polygon_Tests.Fixtures'Access));
      Result.Add_Test
        (PC.Create ("polygon errors", Polygon_Tests.Errors'Access));
      Result.Add_Test
        (UC.Create
           ("uncertain reference", Uncertain_Tests.Reference_Table'Access));
      Result.Add_Test
        (UC.Create
           ("uncertain plain literals",
            Uncertain_Tests.Plain_Literals'Access));
      Result.Add_Test
        (UC.Create
           ("uncertain exact inputs", Uncertain_Tests.Exact_Inputs'Access));
      Result.Add_Test
        (UC.Create
           ("uncertain near limit", Uncertain_Tests.Near_Limit_Note'Access));
      Result.Add_Test
        (UC.Create
           ("uncertain errors", Uncertain_Tests.Errors_Name_Reason'Access));
      Result.Add_Test
        (UC.Create
           ("uncertain new forms bits and notes",
            Uncertain_Tests.New_Forms_Bits_And_Notes'Access));
      return Result;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
