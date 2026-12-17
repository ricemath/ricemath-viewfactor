with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with View_Tests;
with Ricemath_Viewfactor.Single, Ricemath_Viewfactor.Double;
with Ricemath_Viewfactor.Double_Cylinder_Enclosure;

package body Cylinder_Tests is
   use AUnit.Assertions;
   use Ricemath_Viewfactor;
   use Ada.Strings.Unbounded;
   package Rd renames Fixture_Reader;
   package S renames Ricemath_Viewfactor.Single;
   package D renames Ricemath_Viewfactor.Double;

   function Eval_Double is new View_Tests.Eval (Long_Float, D);
   function Eval_Single is new View_Tests.Eval (Float, S);

   procedure Replay_F64 (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      View_Tests.Cylinder_Fixtures (False);
   end Replay_F64;

   procedure Replay_F32 (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      View_Tests.Cylinder_Fixtures (True);
   end Replay_F32;

   procedure Error_Order (Object : in out Test) is
      pragma Unreferenced (Object);
      use Ricemath_Viewfactor.Double_Cylinder_Enclosure;
      Inf  : constant Long_Float := Rd.Number ("inf");
      Nan  : constant Long_Float := Rd.Number ("nan");
      Big  : constant Long_Float := 1.0E300;
      Tiny : constant Long_Float := 1.0E-300;
   begin
      Assert (Cylinder_End_To_End (-1.0, -1.0).Failure.Name = "r", "r first");
      Assert (Cylinder_End_To_End (1.0, 0.0).Failure.Name = "h", "h second");
      Assert (Cylinder_End_To_Side (Inf, 1.0).Failure.Name = "r", "inf r");
      Assert (Cylinder_Side_To_End (1.0, Nan).Kind = Invalid_Input, "nan h");
      Assert
        (Display (Cylinder_End_To_End (0.0, 1.0).Failure)
         = "invalid input r: must be greater than 0",
         "text");
      Assert
        (Display (Cylinder_Side_To_Self (Big, Tiny).Failure)
         = "no value: a ratio of the inputs is outside the range of the "
           & "float type",
         "overflow is NoValue");
   end Error_Order;

   procedure Doc_Examples (Object : in out Test) is
      pragma Unreferenced (Object);
      use Ricemath_Viewfactor.Double_Cylinder_Enclosure;
   begin
      Assert
        (abs (Cylinder_End_To_End (1.0, 1.0).Value - 0.381_966_011_250_105)
         < 1.0E-14
         and then abs (Cylinder_End_To_Side (1.0, 1.0).Value
                       - 0.618_033_988_749_895)
                  < 1.0E-14
         and then abs (Cylinder_Side_To_End (1.0, 1.0).Value
                       - 0.309_016_994_374_947)
                  < 1.0E-14
         and then abs (Cylinder_Side_To_Self (1.0, 1.0).Value
                       - 0.381_966_011_250_105)
                  < 1.0E-14,
         "four cylinder examples");
   end Doc_Examples;
   --  Given long, square and flat cylinders, the enclosure sums and
   --  reciprocity hold with the bounds in tests/cylinder_enclosure.rs.
   procedure Properties (Object : in out Test) is
      pragma Unreferenced (Object);
      use Ricemath_Viewfactor.Double_Cylinder_Enclosure;
      type Radii is array (Positive range <>) of Long_Float;
      Grid : constant Radii := [1.0E-4, 1.0, 1.0E4];
   begin
      for R of Grid loop
         declare
            A     : constant Long_Float := Cylinder_End_To_End (R, 1.0).Value;
            B     : constant Long_Float := Cylinder_End_To_Side (R, 1.0).Value;
            C     : constant Long_Float := Cylinder_Side_To_End (R, 1.0).Value;
            E     : constant Long_Float :=
              Cylinder_Side_To_Self (R, 1.0).Value;
            Left  : constant Long_Float := D.Pi * R * R * B;
            Right : constant Long_Float := (2.0 * D.Pi) * R * 1.0 * C;
         begin
            Assert (abs ((A + B) - 1.0) <= 4.0 * D.Epsilon, "end sum");
            Assert (abs ((2.0 * C + E) - 1.0) <= 8.0 * D.Epsilon, "side sum");
            Assert (abs (Left - Right) <= 1.0E-14 * abs Right, "reciprocity");
         end;
      end loop;
      Assert
        (Cylinder_Side_To_Self (1.0, 1.0E6).Value > 1.0 - 1.0E-5,
         "long limit");
      Assert
        (Cylinder_End_To_End (1.0E6, 1.0).Value > 1.0 - 1.0E-5, "flat limit");
   end Properties;

   --  Given either precision, all four functions agree within 32 f32 eps.
   procedure Precision_Agreement (Object : in out Test) is
      pragma Unreferenced (Object);
      type Names is array (Positive range <>) of Unbounded_String;
      Functions : constant Names :=
        [To_Unbounded_String ("cylinder_end_to_end"),
         To_Unbounded_String ("cylinder_end_to_side"),
         To_Unbounded_String ("cylinder_side_to_end"),
         To_Unbounded_String ("cylinder_side_to_self")];
   begin
      for Name of Functions loop
         for Radius in 1 .. 2 loop
            declare
               A    : constant View_Tests.Arguments :=
                 [Long_Float (Radius), 1.0, 1.0, 1.0, 1.0];
               Full : constant D.Result := Eval_Double (To_String (Name), A);
               Low  : constant S.Result := Eval_Single (To_String (Name), A);
            begin
               Assert
                 (Full.Kind = Success and then Low.Kind = Success,
                  "both precisions succeed");
               Assert
                 (abs (Long_Float (Low.Value) - Full.Value)
                  <= 32.0 * Long_Float (S.Epsilon) * abs Full.Value,
                  To_String (Name) & " precision agreement");
            end;
         end loop;
      end loop;
   end Precision_Agreement;
end Cylinder_Tests;
