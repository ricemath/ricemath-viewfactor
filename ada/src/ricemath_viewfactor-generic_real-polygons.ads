--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off for floating-point arithmetic.

generic
package Ricemath_Viewfactor.Generic_Real.Polygons with
    SPARK_Mode => Off
is
   --  The view factor between two flat polygons in any position, by
   --  contour integration (Stokes' theorem). Nothing between the two
   --  polygons is taken into account.
   --  A point is x, y, z in one length unit. A polygon is its corner
   --  points in order; the front is the side from which the corners run
   --  counterclockwise. A polygon that crosses the plane of the other is
   --  cut at the plane (convex only). Polygons that face away give 0.
   type Point is array (1 .. 3) of Real;
   type Point_Array is array (Positive range <>) of Point;

   --  Flat_Tol: largest corner distance from the plane, as a fraction of
   --  the largest corner distance. Rel_Tol: target absolute error of F_Ab.
   --  Max_Depth is 1 to 48. Max_Leaves is at least 1.
   type Polygon_Options is record
      Flat_Tol   : Real;
      Rel_Tol    : Real;
      Max_Depth  : Natural;
      Max_Leaves : Natural;
   end record;

   --  Float: 1.0E-4, 1.0E-5. Long_Float: 1.0E-8, 1.0E-10. Depth 40, 2048.
   function Default_Options return Polygon_Options;

   --  The number of work points that Polygon_View_Factor needs: Na + Nb + 2.
   function Polygon_Work_Len (Na, Nb : Natural) return Natural
   is (Na + Nb + 2)
   with
     Pre => Na <= Natural'Last / 2 - 2 and then Nb <= Natural'Last / 2 - 2;

   --  Areas are in the square of the length unit; Error_Estimate is an
   --  absolute error estimate of F_Ab.
   type Polygon_Result
     (Kind          : Status_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      case Kind is
         when Success =>
            F_Ab           : Real;
            F_Ba           : Real;
            Area_A         : Real;
            Area_B         : Real;
            Error_Estimate : Real;

         when Invalid_Input | No_Value =>
            Failure : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;

   --  F_Ab is the view factor from A to B; F_Ba = F_Ab * Area_A / Area_B.
   --  Work holds at least Polygon_Work_Len (A'Length, B'Length) points.
   --  Invalid_Input names "a" or "b" (fewer than 3 corners, nonfinite, no
   --  area, not flat, or non-convex and crossing the plane of the other),
   --  "work" (too short) or "options". No_Value: the sum is not finite.
   function Polygon_View_Factor
     (A, B    : Point_Array;
      Work    : in out Point_Array;
      Options : Polygon_Options) return Polygon_Result;
end Ricemath_Viewfactor.Generic_Real.Polygons;
