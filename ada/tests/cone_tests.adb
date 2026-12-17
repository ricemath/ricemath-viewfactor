with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Viewfactor.Double_Cones, Ricemath_Viewfactor.Single_Cones;
with Ricemath_Viewfactor.Double, Ricemath_Viewfactor.Single;

package body Cone_Tests is
   use Ricemath_Viewfactor;
   package Rd renames Fixture_Reader;
   package D renames Ricemath_Viewfactor.Double_Cones;
   package S renames Ricemath_Viewfactor.Single_Cones;
   Path : constant String := "tests/fixtures/cones.tsv";

   function Eval (Name : String; X, Y, Z : Long_Float) return Double.Result;
   function Eval (Name : String; X, Y, Z : Long_Float) return Double.Result is
   begin
      if Name = "cone_lateral_to_base" then
         return D.Cone_Lateral_To_Base (X);
      elsif Name = "cone_lateral_to_lateral" then
         return D.Cone_Lateral_To_Lateral (X);
      elsif Name = "frustum_end_to_lateral" then
         return D.Frustum_End_To_Lateral (X, Y, Z);
      elsif Name = "frustum_lateral_to_end" then
         return D.Frustum_Lateral_To_End (X, Y, Z);
      else
         Assert
           (Name = "frustum_lateral_to_lateral", "unknown function " & Name);
         return D.Frustum_Lateral_To_Lateral (X, Y, Z);
      end if;
   end Eval;

   function Eval_Single (Name : String; X, Y, Z : Float) return Single.Result;
   function Eval_Single (Name : String; X, Y, Z : Float) return Single.Result
   is
   begin
      if Name = "cone_lateral_to_base" then
         return S.Cone_Lateral_To_Base (X);
      elsif Name = "cone_lateral_to_lateral" then
         return S.Cone_Lateral_To_Lateral (X);
      elsif Name = "frustum_end_to_lateral" then
         return S.Frustum_End_To_Lateral (X, Y, Z);
      elsif Name = "frustum_lateral_to_end" then
         return S.Frustum_Lateral_To_End (X, Y, Z);
      else
         return S.Frustum_Lateral_To_Lateral (X, Y, Z);
      end if;
   end Eval_Single;

   function Field (T : Rd.Table; Row : Positive; Name : String) return String
   is (T.Rows (Row) (Rd.Col (T, Name)));

   --  Cone rows have one argument; "-" marks the two that are absent.
   function Number
     (T : Rd.Table; Row : Positive; Name : String) return Long_Float
   is (if Rd.Is_Absent (Field (T, Row, Name))
       then 0.0
       else Rd.Number (Field (T, Row, Name)));

   procedure Fixtures (Object : in out Test) is
      pragma Unreferenced (Object);
      T : constant Rd.Table := Rd.Read (Path);
   begin
      Assert (Natural (T.Rows.Length) = 25, "row count");
      for I in 1 .. Natural (T.Rows.Length) loop
         declare
            Name    : constant String := Field (T, I, "function");
            X       : constant Long_Float := Number (T, I, "a1");
            Y       : constant Long_Float := Number (T, I, "a2");
            Z       : constant Long_Float := Number (T, I, "a3");
            Want    : constant Long_Float := Number (T, I, "o");
            Message : constant String := Name & Positive'Image (I);
            Wide    : constant Double.Result := Eval (Name, X, Y, Z);
            Narrow  : constant Single.Result :=
              Eval_Single (Name, Float (X), Float (Y), Float (Z));
         begin
            Assert (Wide.Kind = Success, Message);
            Assert (Narrow.Kind = Success, Message);
            --  The rule of tests/cones.rs.
            Assert (abs (Wide.Value - Want) <= 1.0E-12, Message);
            Assert (abs (Long_Float (Narrow.Value) - Want) <= 1.0E-5, Message);
         end;
      end loop;
   end Fixtures;

   procedure Check (Got : Double.Result; Name : String);
   procedure Check (Got : Double.Result; Name : String) is
   begin
      Assert (Got.Kind = Invalid_Input, "must refuse " & Name);
      Assert (Got.Failure.Name = Name, "field " & Name);
   end Check;

   type Values is array (Positive range <>) of Long_Float;

   procedure Errors (Object : in out Test) is
      pragma Unreferenced (Object);
      Nan : constant Long_Float := Rd.Number ("nan");
   begin
      for Bad of Values'[0.0, -1.0, Nan, 2.0] loop
         Check (D.Cone_Lateral_To_Base (Bad), "half_angle");
         Check (D.Cone_Lateral_To_Lateral (Bad), "half_angle");
      end loop;
      Check (D.Frustum_End_To_Lateral (0.0, 1.0, 1.0), "r_end");
      Check (D.Frustum_Lateral_To_End (1.0, Nan, 1.0), "r_other");
      Check (D.Frustum_Lateral_To_Lateral (1.0, 1.0, 0.0), "h");
   end Errors;
end Cone_Tests;
