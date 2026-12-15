--  Copyright (c) 2026 Kevin J. Rice

with Ada.Long_Float_Text_IO;
with Ricemath_Viewfactor.Double;
with Ricemath_Viewfactor.Double_Cylinder_Enclosure;
with Ricemath_Viewfactor.Double_Relations;
with Ricemath_Viewfactor.Double_Sphere_Views;
with Ricemath_Viewfactor.Double_Strips_2D;

package body Doc_Example is
   use Ricemath_Viewfactor;
   package D renames Ricemath_Viewfactor.Double;

   LF : constant Character := ASCII.LF;

   function Image (Value : Long_Float) return String is
      Buffer : String (1 .. 24);
      First  : Positive := Buffer'First;
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, Value, Aft => 9, Exp => 2);
      while Buffer (First) = ' ' loop
         First := First + 1;
      end loop;
      return Buffer (First .. Buffer'Last);
   end Image;

   --  docs:start
   function Output return String is
      package Cylinder renames Ricemath_Viewfactor.Double_Cylinder_Enclosure;
      package Spheres renames Ricemath_Viewfactor.Double_Sphere_Views;
      package Strips renames Ricemath_Viewfactor.Double_Strips_2D;
      package Relations renames Ricemath_Viewfactor.Double_Relations;
      --  Lengths use one unit. View factors have no unit.
      Ends    : constant D.Result := Cylinder.Cylinder_End_To_End (1.0, 1.0);
      Sphere  : constant D.Result := Spheres.Concentric_Spheres (1.0, 2.0);
      Strip   : constant D.Result := Strips.Parallel_Strips (1.0, 1.0);
      Failure : constant D.Result :=
        Relations.Reciprocity (0.1, 1.0, 1.0E-6);
   begin
      if Ends.Kind /= Success
        or else Sphere.Kind /= Success
        or else Strip.Kind /= Success
        or else Failure.Kind /= No_Value
      then
         return "unexpected result" & LF;
      end if;
      return
        "cylinder end to end: " & Image (Ends.Value) & LF
        & "concentric spheres: " & Image (Sphere.Value) & LF
        & "parallel strips: " & Image (Strip.Value) & LF
        & "error: " & Display (Failure.Failure) & LF;
   end Output;
   --  docs:end
end Doc_Example;
