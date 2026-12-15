with AUnit.Test_Fixtures;
with Ricemath_Viewfactor.Generic_Real;

package View_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   type Arguments is array (Positive range <>) of Long_Float;
   generic
      type Number is digits <>;
      with package V is new Ricemath_Viewfactor.Generic_Real (Number);
   function Eval (Name : String; A : Arguments) return V.Result;
   procedure Strips_Fixtures (Object : in out Test);
   procedure Sphere_Fixtures (Object : in out Test);
   procedure Cylinder_Fixtures (Single : Boolean);
   procedure Fixtures (Object : in out Test);
   procedure Properties (Object : in out Test);
end View_Tests;
