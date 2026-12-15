with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with View_Tests;
with Ricemath_Viewfactor.Single, Ricemath_Viewfactor.Double;
with Ricemath_Viewfactor.Generic_Real.Cylinder_Enclosure;
with Ricemath_Viewfactor.Double_Cylinder_Enclosure;

package body Cylinder_Tests is
   use AUnit.Assertions;
   use Ricemath_Viewfactor;
   use Ada.Strings.Unbounded;
   package Rd renames Fixture_Reader;
   package S renames Ricemath_Viewfactor.Single;
   package D renames Ricemath_Viewfactor.Double;

   type Outcome is record
      Kind  : Status_Kind;
      Value : Long_Float;
      Bad   : Unbounded_String;
   end record;

   generic
      type Number is digits <>;
      with package Values is new Ricemath_Viewfactor.Generic_Real (Number);
   procedure Eval (Name : String; A, B : Long_Float; O : out Outcome);

   procedure Eval (Name : String; A, B : Long_Float; O : out Outcome) is
      package Cylinder is new Values.Cylinder_Enclosure;
      use Cylinder;
      X : constant Number := Number (A);
      Y : constant Number := Number (B);
      procedure Fill (Res : Values.Result);
      procedure Fill (Res : Values.Result) is
      begin
         O := (Res.Kind, 0.0, Null_Unbounded_String);
         if Res.Kind = Success then
            O.Value := Long_Float (Res.Value);
         elsif Res.Kind = Invalid_Input then
            O.Bad := To_Unbounded_String (Res.Failure.Name);
         end if;
      end Fill;
   begin
      if Name = "cylinder_end_to_end" then
         Fill (Cylinder_End_To_End (X, Y));
      elsif Name = "cylinder_end_to_side" then
         Fill (Cylinder_End_To_Side (X, Y));
      elsif Name = "cylinder_side_to_end" then
         Fill (Cylinder_Side_To_End (X, Y));
      else
         Fill (Cylinder_Side_To_Self (X, Y));
      end if;
   end Eval;

   procedure Eval_Double is new Eval (Long_Float, D);
   procedure Eval_Single is new Eval (Float, S);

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
      Full, Low : Outcome;
   begin
      for Name of Functions loop
         for Radius in 1 .. 2 loop
            Eval_Double (To_String (Name), Long_Float (Radius), 1.0, Full);
            Eval_Single (To_String (Name), Long_Float (Radius), 1.0, Low);
            Assert
              (Full.Kind = Success and then Low.Kind = Success,
               "both precisions succeed");
            Assert
              (abs (Low.Value - Full.Value)
               <= 32.0 * Long_Float (S.Epsilon) * abs Full.Value,
               To_String (Name) & " precision agreement");
         end loop;
      end loop;
   end Precision_Agreement;
end Cylinder_Tests;
