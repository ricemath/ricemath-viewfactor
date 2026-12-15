with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader, Replay;
with Ricemath_Viewfactor.Single, Ricemath_Viewfactor.Double;
with Ricemath_Viewfactor.Single_Cylinder_Enclosure;
with Ricemath_Viewfactor.Double_Cylinder_Enclosure;

package body Cylinder_Tests is
   use AUnit.Assertions;
   use Ricemath_Viewfactor;
   use Ada.Strings.Unbounded;
   package Rd renames Fixture_Reader;
   package Rp renames Replay;
   package S renames Ricemath_Viewfactor.Single;
   package D renames Ricemath_Viewfactor.Double;

   function Is_Cylinder (Name : String) return Boolean
   is (Name'Length > 9
       and then Name (Name'First .. Name'First + 8) = "cylinder_");

   type Outcome is record
      Kind  : Status_Kind;
      Value : Long_Float;
      Bad   : Unbounded_String;
   end record;

   procedure Eval_Double (Name : String; A, B : Long_Float; O : out Outcome);
   procedure Eval_Single (Name : String; A, B : Long_Float; O : out Outcome);
   procedure Fill_Double (Res : D.Result; O : out Outcome);
   procedure Fill_Single (Res : S.Result; O : out Outcome);

   procedure Fill_Double (Res : D.Result; O : out Outcome) is
   begin
      O := (Res.Kind, 0.0, Null_Unbounded_String);
      if Res.Kind = Success then
         O.Value := Res.Value;
      elsif Res.Kind = Invalid_Input then
         O.Bad := To_Unbounded_String (Res.Failure.Name);
      end if;
   end Fill_Double;

   procedure Fill_Single (Res : S.Result; O : out Outcome) is
   begin
      O := (Res.Kind, 0.0, Null_Unbounded_String);
      if Res.Kind = Success then
         O.Value := Long_Float (Res.Value);
      elsif Res.Kind = Invalid_Input then
         O.Bad := To_Unbounded_String (Res.Failure.Name);
      end if;
   end Fill_Single;

   procedure Eval_Double (Name : String; A, B : Long_Float; O : out Outcome) is
      use Ricemath_Viewfactor.Double_Cylinder_Enclosure;
   begin
      if Name = "cylinder_end_to_end" then
         Fill_Double (Cylinder_End_To_End (A, B), O);
      elsif Name = "cylinder_end_to_side" then
         Fill_Double (Cylinder_End_To_Side (A, B), O);
      elsif Name = "cylinder_side_to_end" then
         Fill_Double (Cylinder_Side_To_End (A, B), O);
      else
         Fill_Double (Cylinder_Side_To_Self (A, B), O);
      end if;
   end Eval_Double;

   procedure Eval_Single (Name : String; A, B : Long_Float; O : out Outcome) is
      use Ricemath_Viewfactor.Single_Cylinder_Enclosure;
      X : constant Float := Float (A);
      Y : constant Float := Float (B);
   begin
      if Name = "cylinder_end_to_end" then
         Fill_Single (Cylinder_End_To_End (X, Y), O);
      elsif Name = "cylinder_end_to_side" then
         Fill_Single (Cylinder_End_To_Side (X, Y), O);
      elsif Name = "cylinder_side_to_end" then
         Fill_Single (Cylinder_Side_To_End (X, Y), O);
      else
         Fill_Single (Cylinder_Side_To_Self (X, Y), O);
      end if;
   end Eval_Single;

   generic
      with procedure Eval (Name : String; A, B : Long_Float; O : out Outcome);
   procedure Replay_File (Path : String; Epsilon : Long_Float);

   procedure Replay_File (Path : String; Epsilon : Long_Float) is
      T    : constant Rd.Table := Rd.Read (Path);
      Fc   : constant Natural := Rd.Col (T, "function");
      Ec   : constant Natural := Rd.Col (T, "error");
      Oc   : constant Natural := Rd.Col (T, "o");
      Sc   : constant Natural := Rd.Col (T, "scale");
      Kc   : constant Natural := Rd.Col (T, "k");
      Xc   : constant Natural := Rd.Col (T, "x");
      A1   : constant Natural := Rd.Col (T, "a1");
      Seen : Natural := 0;
   begin
      for Row of T.Rows loop
         if Is_Cylinder (Row (Fc)) then
            Seen := Seen + 1;
            declare
               R    : Outcome;
               Id   : constant String := Row (Fc) & " " & Row (A1);
               Have : constant Boolean := Row (Ec) /= "-";
            begin
               Eval
                 (Row (Fc), Rd.Number (Row (A1)), Rd.Number (Row (A1 + 1)), R);
               if Have then
                  Assert
                    (Rp.Error_Matches (Row (Ec), R.Kind, To_String (R.Bad)),
                     Id & " error " & Row (Ec));
               else
                  Assert (R.Kind = Success, Id & " value");
                  declare
                     O     : constant Long_Float := Rd.Number (Row (Oc));
                     Bound : constant Long_Float :=
                       Rd.Number (Row (Kc)) * Epsilon * Rd.Number (Row (Sc));
                     Has_X : constant Boolean := not Rd.Is_Absent (Row (Xc));
                     X     : constant Long_Float :=
                       (if Has_X then Rd.Number (Row (Xc)) else 0.0);
                  begin
                     Assert
                       (Rp.Within_Bound (R.Value, O, X, Has_X, Bound),
                        Id & " route O or X");
                  end;
               end if;
            end;
         end if;
      end loop;
      Assert (Seen >= 84, "cylinder rows replayed in " & Path);
   end Replay_File;

   procedure Replay_Double is new Replay_File (Eval_Double);
   procedure Replay_Single is new Replay_File (Eval_Single);

   procedure Replay_F64 (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      Replay_Double ("tests/fixtures/values.tsv", 2.0**(-52));
   end Replay_F64;

   procedure Replay_F32 (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      Replay_Single ("tests/fixtures/values_f32.tsv", 2.0**(-23));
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
         < 1.0E-14,
         "end to end");
      Assert
        (abs (Cylinder_End_To_Side (1.0, 1.0).Value - 0.618_033_988_749_895)
         < 1.0E-14,
         "end to side");
      Assert
        (abs (Cylinder_Side_To_End (1.0, 1.0).Value - 0.309_016_994_374_947)
         < 1.0E-14,
         "side to end");
      Assert
        (abs (Cylinder_Side_To_Self (1.0, 1.0).Value - 0.381_966_011_250_105)
         < 1.0E-14,
         "side to self");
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
