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
   package S renames Ricemath_Viewfactor.Single;
   package D renames Ricemath_Viewfactor.Double;

   function Is_Cylinder (Name : String) return Boolean
   is (Name'Length > 9
       and then Name (Name'First .. Name'First + 8) = "cylinder_");

   procedure Eval_Double
     (Name : String; A, B : Long_Float;
      Kind : out Status_Kind; Value : out Long_Float;
      Bad  : out Unbounded_String);
   procedure Eval_Single
     (Name : String; A, B : Long_Float;
      Kind : out Status_Kind; Value : out Long_Float;
      Bad  : out Unbounded_String);

   procedure Eval_Double
     (Name : String; A, B : Long_Float;
      Kind : out Status_Kind; Value : out Long_Float;
      Bad  : out Unbounded_String)
   is
      use Ricemath_Viewfactor.Double_Cylinder_Enclosure;
      Res : constant D.Result :=
        (if Name = "cylinder_end_to_end" then Cylinder_End_To_End (A, B)
         elsif Name = "cylinder_end_to_side" then Cylinder_End_To_Side (A, B)
         elsif Name = "cylinder_side_to_end" then Cylinder_Side_To_End (A, B)
         else Cylinder_Side_To_Self (A, B));
   begin
      Kind := Res.Kind;
      Value := 0.0;
      Bad := Null_Unbounded_String;
      case Res.Kind is
         when Success       => Value := Res.Value;
         when Invalid_Input => Bad := To_Unbounded_String (Res.Failure.Name);
         when No_Value      => null;
      end case;
   end Eval_Double;

   procedure Eval_Single
     (Name : String; A, B : Long_Float;
      Kind : out Status_Kind; Value : out Long_Float;
      Bad  : out Unbounded_String)
   is
      use Ricemath_Viewfactor.Single_Cylinder_Enclosure;
      X : constant Float := Float (A);
      Y : constant Float := Float (B);
      Res : constant S.Result :=
        (if Name = "cylinder_end_to_end" then Cylinder_End_To_End (X, Y)
         elsif Name = "cylinder_end_to_side" then Cylinder_End_To_Side (X, Y)
         elsif Name = "cylinder_side_to_end" then Cylinder_Side_To_End (X, Y)
         else Cylinder_Side_To_Self (X, Y));
   begin
      Kind := Res.Kind;
      Value := 0.0;
      Bad := Null_Unbounded_String;
      case Res.Kind is
         when Success       => Value := Long_Float (Res.Value);
         when Invalid_Input => Bad := To_Unbounded_String (Res.Failure.Name);
         when No_Value      => null;
      end case;
   end Eval_Single;

   generic
      with procedure Eval
        (Name : String; A, B : Long_Float;
         Kind : out Status_Kind; Value : out Long_Float;
         Bad  : out Unbounded_String);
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
               Kind  : Status_Kind;
               Value : Long_Float;
               Bad   : Unbounded_String;
            begin
               Eval (Row (Fc), Rd.Number (Row (A1)), Rd.Number (Row (A1 + 1)),
                     Kind, Value, Bad);
               if Row (Ec) /= "-" then
                  Assert
                    (Replay.Error_Matches (Row (Ec), Kind, To_String (Bad)),
                     Row (Fc) & " " & Row (A1) & " error " & Row (Ec));
                  Assert
                    (Kind = Success, Row (Fc) & " " & Row (A1) & " value");
                  Assert (Kind = Success, Row (Fc) & " " & Row (A1) & " value");
                  declare
                     O     : constant Long_Float := Rd.Number (Row (Oc));
                     Bound : constant Long_Float :=
                       Rd.Number (Row (Kc)) * Epsilon * Rd.Number (Row (Sc));
                     Has_X : constant Boolean := not Rd.Is_Absent (Row (Xc));
                     X     : constant Long_Float :=
                       (if Has_X then Rd.Number (Row (Xc)) else 0.0);
                  begin
                     Assert
                       (Replay.Within_Bound (Value, O, X, Has_X, Bound),
                        Row (Fc) & " " & Row (A1) & " route O or X");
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
      Inf : constant Long_Float := Rd.Number ("inf");
      Nan : constant Long_Float := Rd.Number ("nan");
      Big : constant Long_Float := 1.0E300;
      Tiny : constant Long_Float := 1.0E-300;
   begin
      Assert (Cylinder_End_To_End (-1.0, -1.0).Failure.Name = "r", "r first");
      Assert (Cylinder_End_To_End (1.0, 0.0).Failure.Name = "h", "h second");
      Assert (Cylinder_End_To_Side (Inf, 1.0).Failure.Name = "r", "inf r");
      Assert
        (Cylinder_Side_To_End (1.0, Nan)
           .Kind = Invalid_Input, "nan h");
      Assert
        (Display (Cylinder_End_To_End (0.0, 1.0).Failure)
         = "invalid input r: must be greater than 0", "text");
      Assert
        (Display (Cylinder_Side_To_Self (Big, Tiny).Failure)
         = "no value: a ratio of the inputs is outside the range of the "
           & "float type", "overflow is NoValue");
   end Error_Order;

   procedure Doc_Examples (Object : in out Test) is
      pragma Unreferenced (Object);
      use Ricemath_Viewfactor.Double_Cylinder_Enclosure;
   begin
      Assert
        (abs (Cylinder_End_To_End (1.0, 1.0).Value - 0.381_966_011_250_105)
         < 1.0E-14, "end to end");
      Assert
        (abs (Cylinder_End_To_Side (1.0, 1.0).Value - 0.618_033_988_749_895)
         < 1.0E-14, "end to side");
      Assert
        (abs (Cylinder_Side_To_End (1.0, 1.0).Value - 0.309_016_994_374_947)
         < 1.0E-14, "side to end");
      Assert
        (abs (Cylinder_Side_To_Self (1.0, 1.0).Value - 0.381_966_011_250_105)
         < 1.0E-14, "side to self");
   end Doc_Examples;
end Cylinder_Tests;
