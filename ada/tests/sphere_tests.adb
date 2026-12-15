with AUnit.Assertions; use AUnit.Assertions;
with View_Tests, Fixture_Reader;
with Ricemath_Viewfactor.Single, Ricemath_Viewfactor.Double;
with Ricemath_Viewfactor.Single_Sphere_Views;
with Ricemath_Viewfactor.Double_Sphere_Views;

package body Sphere_Tests is
   use Ricemath_Viewfactor;
   package S renames Ricemath_Viewfactor.Single;
   package D renames Ricemath_Viewfactor.Double;
   package V renames Ricemath_Viewfactor.Double_Sphere_Views;
   package L renames Ricemath_Viewfactor.Single_Sphere_Views;
   function Low is new View_Tests.Eval (Float, S);
   function Full is new View_Tests.Eval (Long_Float, D);
   procedure Near (X, Y : Long_Float; Bound : Long_Float := 1.0E-14);
   procedure Near (X, Y : Long_Float; Bound : Long_Float := 1.0E-14) is
   begin
      Assert (abs (X - Y) <= Bound, "sphere property");
   end Near;
   --  Given every sphere row, replay both types with O/X bounds and error names.
   procedure Fixtures (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      View_Tests.Sphere_Fixtures (False);
      View_Tests.Sphere_Fixtures (True);
   end Fixtures;
   --  Given the Rust property inputs, evaluation preserves limits and geometry.
   procedure Properties (Object : in out Test) is
      pragma Unreferenced (Object);
      type Grid is array (Positive range <>) of View_Tests.Arguments (1 .. 5);
      Tiles : Long_Float;
   begin
      Near
        (4.0 * V.Sphere_To_Rectangle_Corner (1.0E8, 1.0E8, 1.0).Value,
         0.5,
         1.0E-7);
      Near (V.Sphere_To_Coaxial_Disk (1.0E8, 1.0).Value, 0.5, 1.0E-7);
      Near
        (V.Sphere_To_Coaxial_Disk (1.0E-4, 1.0).Value,
         1.0E-8 / 4.0,
         1.0E-8 * (1.0E-8 / 4.0));
      Assert (V.Concentric_Spheres (1.0, 2.0).Value = 0.25, "exact ratio");
      for A of
        Grid'
          [[1.0, 2.0, 1.0, 0.0, 0.0],
           [0.1, 0.3, 2.0, 0.0, 0.0],
           [4.0, 0.2, 1.5, 0.0, 0.0]]
      loop
         Tiles := 0.0;
         for I in 0 .. 1 loop
            for J in 0 .. 1 loop
               Tiles :=
                 Tiles
                 + V.Sphere_To_Parallel_Rectangle_Offset
                     (Long_Float (I - 1) * A (1),
                      Long_Float (I) * A (1),
                      Long_Float (J - 1) * A (2),
                      Long_Float (J) * A (2),
                      A (3))
                     .Value;
            end loop;
         end loop;
         Near
           (Tiles,
            4.0 * V.Sphere_To_Rectangle_Corner (A (1), A (2), A (3)).Value);
         Near
           (V.Sphere_To_Coaxial_Annulus (0.0, A (1), A (3)).Value,
            V.Sphere_To_Coaxial_Disk (A (1), A (3)).Value);
      end loop;
      for A of Grid'[[-1.0, 2.0, -2.0, 3.0, 1.0], [1.0, 3.0, 2.0, 4.0, 0.2]]
      loop
         declare
            P : constant V.Point := [A (1), A (3), A (5)];
            Q : constant V.Point := [A (2), A (3), A (5)];
            R : constant V.Point := [A (2), A (4), A (5)];
            U : constant V.Point := [A (1), A (4), A (5)];
            C : V.Point;
            F : constant Long_Float := V.Sphere_To_Triangle (P, Q, R).Value;
         begin
            for I in C'Range loop
               C (I) := (P (I) + Q (I) + R (I)) / 3.0;
            end loop;
            Near
              (F + V.Sphere_To_Triangle (P, R, U).Value,
               V.Sphere_To_Parallel_Rectangle_Offset
                 (A (1), A (2), A (3), A (4), A (5))
                 .Value);
            Near
              (F,
               V.Sphere_To_Triangle (P, Q, C).Value
               + V.Sphere_To_Triangle (Q, R, C).Value
               + V.Sphere_To_Triangle (R, P, C).Value);
            Near (F, V.Sphere_To_Triangle (R, Q, P).Value);
            Near
              (V.Sphere_To_Parallel_Rectangle_Offset
                 (A (1), A (2), A (3), A (4), A (5))
                 .Value,
               V.Sphere_To_Parallel_Rectangle_Offset
                 (-A (2), -A (1), A (3), A (4), A (5))
                 .Value);
         end;
      end loop;
   end Properties;
   --  Given invalid inputs, the first Rust argument name and text are returned.
   procedure Errors (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      Assert
        (V.Sphere_To_Coaxial_Disk (-1.0, D.Nan).Failure.Name = "r", "r first");
      Assert (L.Sphere_To_Coaxial_Disk (1.0, 0.0).Failure.Name = "h", "h");
      Assert
        (V.Sphere_To_Rectangle_Corner (Fixture_Reader.Number ("inf"), 1.0, 1.0)
           .Failure
           .Name
         = "a",
         "a");
      Assert
        (V.Sphere_To_Rectangle_Corner (1.0, -2.0, D.Nan).Failure.Name = "b",
         "b first");
      Assert
        (L.Sphere_To_Rectangle_Corner (1.0, 1.0, S.Nan).Failure.Name = "h",
         "h last");
      Assert
        (V.Concentric_Spheres (0.0, 1.0).Failure.Name = "r_inner", "inner");
      Assert
        (V.Concentric_Spheres (2.0, 1.0).Failure.Name = "r_outer", "outer");
      Assert
        (L.Concentric_Spheres (1.0, 1.0).Failure.Name = "r_outer",
         "equal radii");
      for Bad of
        View_Tests.Arguments'
          [Fixture_Reader.Number ("nan"),
           Fixture_Reader.Number ("inf"),
           Fixture_Reader.Number ("-inf")]
      loop
         for I in 1 .. 9 loop
            declare
               type Points is array (1 .. 3) of L.Point;
               P     : Points :=
                 [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
               Names : constant array (1 .. 3) of String (1 .. 2) :=
                 ["p0", "p1", "p2"];
            begin
               P ((I - 1) / 3 + 1) ((I - 1) mod 3 + 1) := Float (Bad);
               Assert
                 (L.Sphere_To_Triangle (P (1), P (2), P (3)).Failure.Name
                  = Names ((I - 1) / 3 + 1),
                  "vertex order");
            end;
         end loop;
         Assert
           (L.Sphere_To_Parallel_Rectangle_Offset
              (Float (Bad), 1.0, 0.0, 1.0, 1.0)
              .Failure
              .Name
            = "x0",
            "offset order");
         Assert
           (L.Sphere_To_Coaxial_Annulus (Float (Bad), 0.0, Float (Bad))
              .Failure
              .Name
            = "r_inner",
            "annulus order");
      end loop;
   end Errors;
end Sphere_Tests;
