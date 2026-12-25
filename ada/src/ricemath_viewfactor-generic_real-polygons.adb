--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use floating-point arithmetic.

package body Ricemath_Viewfactor.Generic_Real.Polygons
  with SPARK_Mode => Off
is
   use Fn;

   GL_X : constant array (1 .. 4) of Long_Float :=
     [0.183_434_642_495_649_78,
      0.525_532_409_916_329,
      0.796_666_477_413_626_7,
      0.960_289_856_497_536_2];
   GL_W : constant array (1 .. 4) of Long_Float :=
     [0.362_683_783_378_361_66,
      0.313_706_645_877_886_9,
      0.222_381_034_453_374_5,
      0.101_228_536_290_377_06];
   Start_Parts   : constant := 4;
   Max_Depth_Cap : constant := 48;

   type Plane is record
      N, O       : Point;
      Area, Size : Real;
   end record;

   type Context is record
      Tol_Per_Len : Real;
      Floor       : Real;
      Max_Depth   : Natural;
      Max_Leaves  : Natural;
   end record;

   type Accum is record
      Total  : Real := Zero;
      Err    : Real := Zero;
      Leaves : Natural := 0;
   end record;

   function Default_Options return Polygon_Options
   is (if Mantissa_Digits <= 24
       then (1.0E-4, 1.0E-5, 40, 2048)
       else (1.0E-8, 1.0E-10, 40, 2048));

   function Sub (A, B : Point) return Point;
   function Sub (A, B : Point) return Point
   is [A (1) - B (1), A (2) - B (2), A (3) - B (3)];

   function Dot (A, B : Point) return Real;
   function Dot (A, B : Point) return Real
   is (A (1) * B (1) + A (2) * B (2) + A (3) * B (3));

   function Cross (A, B : Point) return Point;
   function Cross (A, B : Point) return Point
   is [A (2) * B (3) - A (3) * B (2),
       A (3) * B (1) - A (1) * B (3),
       A (1) * B (2) - A (2) * B (1)];

   function Norm (A : Point) return Real;
   function Norm (A : Point) return Real is (Sqrt (Dot (A, A)));

   function Axpy (A : Point; S : Real; B : Point) return Point;
   function Axpy (A : Point; S : Real; B : Point) return Point
   is [A (1) + S * B (1), A (2) + S * B (2), A (3) + S * B (3)];

   function Scaled (A : Point; S : Real) return Point;
   function Scaled (A : Point; S : Real) return Point
   is [A (1) / S, A (2) / S, A (3) / S];

   --  The corner I modulo the number of corners.
   function Vtx (P : Point_Array; I : Natural) return Point;
   function Vtx (P : Point_Array; I : Natural) return Point
   is (P (P'First + I mod P'Length));

   function Analyse
     (Name : String; P : Point_Array; Flat_Tol : Real; Pl : out Plane)
      return Result;
   function Analyse
     (Name : String; P : Point_Array; Flat_Tol : Real; Pl : out Plane)
      return Result
   is
      O          : constant Point := P (P'First);
      Nv         : Point := [Zero, Zero, Zero];
      Size       : Real := Zero;
      Twice, Dst : Real;
      C          : Point;
   begin
      Pl := (N => Nv, O => O, Area => Zero, Size => Zero);
      if P'Length < 3 then
         return Invalid (Name, "must have at least 3 corners");
      end if;
      for I in 0 .. P'Length - 1 loop
         for K in 1 .. 3 loop
            if not Is_Finite (Vtx (P, I) (K)) then
               return Invalid (Name, "must be finite");
            end if;
         end loop;
         Dst := Norm (Sub (Vtx (P, I), O));
         if Dst > Size then
            Size := Dst;
         end if;
         C := Cross (Sub (Vtx (P, I), O), Sub (Vtx (P, I + 1), O));
         Nv := [Nv (1) + C (1), Nv (2) + C (2), Nv (3) + C (3)];
      end loop;
      Twice := Norm (Nv);
      if not (Is_Finite (Twice) and then Twice > Zero) then
         return Invalid (Name, "must have an area greater than 0");
      end if;
      Pl := (Scaled (Nv, Twice), O, Twice * Half, Size);
      for I in 0 .. P'Length - 1 loop
         if abs Dot (Pl.N, Sub (Vtx (P, I), O)) > Flat_Tol * Size then
            return Invalid (Name, "must be flat within flat_tol");
         end if;
      end loop;
      return Ok (Zero);
   end Analyse;

   function Is_Convex (P : Point_Array; Pl : Plane; Tol : Real) return Boolean;
   function Is_Convex (P : Point_Array; Pl : Plane; Tol : Real) return Boolean
   is
      E1, E2 : Point;
   begin
      for I in 0 .. P'Length - 1 loop
         E1 := Sub (Vtx (P, I + 1), Vtx (P, I));
         E2 := Sub (Vtx (P, I + 2), Vtx (P, I + 1));
         if Dot (Cross (E1, E2), Pl.N) < -Tol * Norm (E1) * Norm (E2) then
            return False;
         end if;
      end loop;
      return True;
   end Is_Convex;

   function Dist (Pl : Plane; Q : Point) return Real;
   function Dist (Pl : Plane; Q : Point) return Real
   is (Dot (Pl.N, Sub (Q, Pl.O)));

   procedure Dist_Range
     (Pl : Plane; P : Point_Array; Lo, Hi : out Real);
   procedure Dist_Range (Pl : Plane; P : Point_Array; Lo, Hi : out Real) is
      D : Real;
   begin
      Lo := Dist (Pl, P (P'First));
      Hi := Lo;
      for I in P'Range loop
         D := Dist (Pl, P (I));
         if D < Lo then
            Lo := D;
         end if;
         if D > Hi then
            Hi := D;
         end if;
      end loop;
   end Dist_Range;

   --  Writes the part of the convex polygon Src in front of the plane
   --  (corner distance at least -Eps) to Out_Pts, minus Origin.
   procedure Clip
     (Src     : Point_Array;
      Out_Pts : in out Point_Array;
      K       : out Natural;
      Pl      : Plane;
      Eps     : Real;
      Origin  : Point);
   procedure Clip
     (Src     : Point_Array;
      Out_Pts : in out Point_Array;
      K       : out Natural;
      Pl      : Plane;
      Eps     : Real;
      Origin  : Point)
   is
      procedure Push (V : Point);
      procedure Push (V : Point) is
      begin
         if K < Out_Pts'Length then
            Out_Pts (Out_Pts'First + K) := Sub (V, Origin);
            K := K + 1;
         end if;
      end Push;
      C, Nx          : Point;
      Dc, Dn, T      : Real;
      In_C, In_N     : Boolean;
   begin
      K := 0;
      for I in 0 .. Src'Length - 1 loop
         C := Vtx (Src, I);
         Nx := Vtx (Src, I + 1);
         Dc := Dist (Pl, C);
         Dn := Dist (Pl, Nx);
         In_C := Dc >= -Eps;
         In_N := Dn >= -Eps;
         if In_C then
            Push (C);
         end if;
         if In_C /= In_N then
            T := Dc / (Dc - Dn);
            T := Real'Max (Zero, Real'Min (One, T));
            Push (Axpy (C, T, Sub (Nx, C)));
         end if;
      end loop;
   end Clip;

   function G_Term (X, D : Real) return Real;
   function G_Term (X, D : Real) return Real is
      S : constant Real := X * X + D * D;
   begin
      if S > Zero then
         return X * Log (S) - Two * X + Two * D * Arctan (X, D);
      end if;
      return Zero;
   end G_Term;

   --  The integral of ln(r) dt along an edge (start Q, unit direction E,
   --  length Len) seen from P.
   function Edge_Log (P, Q, E : Point; Len : Real) return Real;
   function Edge_Log (P, Q, E : Point; Len : Real) return Real is
      W : constant Point := Sub (P, Q);
      U : constant Real := Dot (W, E);
      D : constant Real := Norm (Cross (W, E));
   begin
      return (G_Term (Len - U, D) - G_Term (-U, D)) * Half;
   end Edge_Log;

   --  The integrand along the edge of A with start Q0 and direction E.
   function Integrand (Pb : Point_Array; Q0, E : Point; S : Real) return Real;
   function Integrand (Pb : Point_Array; Q0, E : Point; S : Real) return Real
   is
      P      : constant Point := Axpy (Q0, S, E);
      Sum    : Real := Zero;
      R0, Rv : Point;
      Rl     : Real;
   begin
      for J in 0 .. Pb'Length - 1 loop
         R0 := Vtx (Pb, J);
         Rv := Sub (Vtx (Pb, J + 1), R0);
         Rl := Norm (Rv);
         if Rl > Zero then
            Sum := Sum + Dot (E, Scaled (Rv, Rl)) * Edge_Log
                     (P, R0, Scaled (Rv, Rl), Rl);
         end if;
      end loop;
      return Sum;
   end Integrand;

   --  The 8-point rule on [Lo, Hi]: the integral and the absolute integral.
   procedure GL8
     (Pb       : Point_Array;
      Q0, E    : Point;
      Lo, Hi   : Real;
      Sum, Abs_Sum : out Real);
   procedure GL8
     (Pb       : Point_Array;
      Q0, E    : Point;
      Lo, Hi   : Real;
      Sum, Abs_Sum : out Real)
   is
      Mid : constant Real := (Lo + Hi) * Half;
      Hw  : constant Real := (Hi - Lo) * Half;
      Dx, W, Fp, Fm : Real;
      S, A : Real := Zero;
   begin
      for I in GL_X'Range loop
         Dx := Hw * Real (GL_X (I));
         W := Real (GL_W (I));
         Fp := Integrand (Pb, Q0, E, Mid + Dx);
         Fm := Integrand (Pb, Q0, E, Mid - Dx);
         S := S + W * (Fp + Fm);
         A := A + W * (abs Fp + abs Fm);
      end loop;
      Sum := Hw * S;
      Abs_Sum := abs Hw * A;
   end GL8;

   --  Bisects [Lo, Hi] until the coarse rule Whole and the fine rule agree.
   procedure Refine
     (Pb          : Point_Array;
      Q0, E       : Point;
      Lo, Hi      : Real;
      Whole       : Real;
      Depth       : Natural;
      Ctx         : Context;
      Acc         : in out Accum);
   procedure Refine
     (Pb          : Point_Array;
      Q0, E       : Point;
      Lo, Hi      : Real;
      Whole       : Real;
      Depth       : Natural;
      Ctx         : Context;
      Acc         : in out Accum)
   is
      Mid            : constant Real := (Lo + Hi) * Half;
      Li, La, Ri, Ra : Real;
      Fine, Diff     : Real;
      Tol, Floor     : Real;
   begin
      GL8 (Pb, Q0, E, Lo, Mid, Li, La);
      GL8 (Pb, Q0, E, Mid, Hi, Ri, Ra);
      Fine := Li + Ri;
      Diff := abs (Fine - Whole);
      Tol := Ctx.Tol_Per_Len * (Hi - Lo);
      Floor := Ctx.Floor * (La + Ra);
      if Diff <= Real'Max (Tol, Floor)
        or else Depth >= Ctx.Max_Depth
        or else Acc.Leaves >= Ctx.Max_Leaves
      then
         Acc.Total := Acc.Total + Fine;
         Acc.Err := Acc.Err + Diff;
         Acc.Leaves := Acc.Leaves + 1;
      else
         Refine (Pb, Q0, E, Lo, Mid, Li, Depth + 1, Ctx, Acc);
         Refine (Pb, Q0, E, Mid, Hi, Ri, Depth + 1, Ctx, Acc);
      end if;
   end Refine;

   --  The double contour sum and the sum of the error estimates, both with
   --  the factor 2 pi A_a still in them.
   procedure Contour
     (Pa, Pb   : Point_Array;
      Tol_Total : Real;
      O        : Polygon_Options;
      Total, Err : out Real);
   procedure Contour
     (Pa, Pb   : Point_Array;
      Tol_Total : Real;
      O        : Polygon_Options;
      Total, Err : out Real)
   is
      Perimeter : Real := Zero;
      Ctx       : Context;
      Q0, Dv, E : Point;
      Len       : Real;
      Acc       : Accum;
      Step, Lo, Hi, Whole, Unused : Real;
   begin
      for I in 0 .. Pa'Length - 1 loop
         Perimeter := Perimeter + Norm (Sub (Vtx (Pa, I + 1), Vtx (Pa, I)));
      end loop;
      Ctx :=
        (Tol_Per_Len => Tol_Total / Perimeter,
         Floor       => 32.0 * Epsilon,
         Max_Depth   => O.Max_Depth,
         Max_Leaves  => O.Max_Leaves);
      Total := Zero;
      Err := Zero;
      for I in 0 .. Pa'Length - 1 loop
         Q0 := Vtx (Pa, I);
         Dv := Sub (Vtx (Pa, I + 1), Q0);
         Len := Norm (Dv);
         if Len > Zero then
            E := Scaled (Dv, Len);
            Acc := (others => <>);
            Step := Len / Real (Start_Parts);
            for K in 0 .. Start_Parts - 1 loop
               Lo := Step * Real (K);
               Hi :=
                 (if K + 1 = Start_Parts then Len else Step * Real (K + 1));
               GL8 (Pb, Q0, E, Lo, Hi, Whole, Unused);
               Refine (Pb, Q0, E, Lo, Hi, Whole, 0, Ctx, Acc);
            end loop;
            Total := Total + Acc.Total;
            Err := Err + Acc.Err;
         end if;
      end loop;
   end Contour;

   function Failed (Item : Result) return Polygon_Result;
   function Failed (Item : Result) return Polygon_Result
   is (if Item.Kind = Invalid_Input
       then
         (Invalid_Input,
          Item.Name_Length,
          Item.Reason_Length,
          (Invalid_Input,
           Item.Name_Length,
           Item.Reason_Length,
           Item.Failure.Reason,
           Item.Failure.Name))
       else
         (No_Value,
          Item.Name_Length,
          Item.Reason_Length,
          (No_Value,
           Item.Name_Length,
           Item.Reason_Length,
           Item.Failure.Reason)));

   function Zero_Result (Area_A, Area_B : Real) return Polygon_Result;
   function Zero_Result (Area_A, Area_B : Real) return Polygon_Result
   is (Success, 0, 0, Zero, Zero, Area_A, Area_B, Zero);

   function Check_Options (O : Polygon_Options) return Result;
   function Check_Options (O : Polygon_Options) return Result
   is (Check_Finite ("options", O.Flat_Tol)
       and Check_Finite ("options", O.Rel_Tol)
       and Require (O.Flat_Tol > Zero, "options",
                    "flat_tol must be greater than 0")
       and Require (O.Rel_Tol > Zero, "options",
                    "rel_tol must be greater than 0")
       and Require (O.Max_Depth in 1 .. Max_Depth_Cap, "options",
                    "max_depth must be 1 to 48")
       and Require (O.Max_Leaves >= 1, "options",
                    "max_leaves must be at least 1"));

   function Polygon_View_Factor
     (A, B    : Point_Array;
      Work    : in out Point_Array;
      Options : Polygon_Options) return Polygon_Result
   is
      Pa, Pb          : Plane;
      Chk             : constant Result := Check_Options (Options);
      Ca              : constant Result :=
        (if Chk.Kind = Success
         then Analyse ("a", A, Options.Flat_Tol, Pa)
         else Chk);
      Cb              : constant Result :=
        (if Ca.Kind = Success
         then Analyse ("b", B, Options.Flat_Tol, Pb)
         else Ca);
      Eps, Size       : Real;
      A_Lo, A_Hi      : Real;
      B_Lo, B_Hi      : Real;
      Ka, Kb          : Natural;
      Two_Pi_A        : Real;
      Sum, Err        : Real;
      Fab, Fba        : Real;
   begin
      if Chk.Kind /= Success then
         return Failed (Chk);
      end if;
      if Cb.Kind /= Success then
         return Failed (Cb);
      end if;
      if Work'Length < Polygon_Work_Len (A'Length, B'Length) then
         return
           Failed
             (Invalid
                ("work", "must hold at least a.len() + b.len() + 2 points"));
      end if;
      Size := Real'Max (Pa.Size, Pb.Size);
      Eps := Options.Flat_Tol * Size;
      Dist_Range (Pa, B, B_Lo, B_Hi);
      Dist_Range (Pb, A, A_Lo, A_Hi);
      if B_Hi <= Eps or else A_Hi <= Eps then
         return Zero_Result (Pa.Area, Pb.Area);
      end if;
      if B_Lo < -Eps and then not Is_Convex (B, Pb, Options.Flat_Tol) then
         return
           Failed (Invalid ("b", "crosses the plane of a and is not convex"));
      end if;
      if A_Lo < -Eps and then not Is_Convex (A, Pa, Options.Flat_Tol) then
         return
           Failed (Invalid ("a", "crosses the plane of b and is not convex"));
      end if;
      declare
         Wa_Last : constant Positive := Work'First + A'Length;
         Wa : Point_Array renames Work (Work'First .. Wa_Last);
         Wb : Point_Array renames Work (Wa_Last + 1 .. Work'Last);
      begin
         Clip (A, Wa, Ka, Pb, Eps, Pa.O);
         Clip (B, Wb, Kb, Pa, Eps, Pa.O);
         if Ka < 3 or else Kb < 3 then
            return Zero_Result (Pa.Area, Pb.Area);
         end if;
         Two_Pi_A := 2.0 * Pi * Pa.Area;
         Contour
           (Wa (Wa'First .. Wa'First + Ka - 1),
            Wb (Wb'First .. Wb'First + Kb - 1),
            Options.Rel_Tol * Two_Pi_A,
            Options,
            Sum,
            Err);
      end;
      Fab := Sum / Two_Pi_A;
      Fba := Fab * Pa.Area / Pb.Area;
      if not (Is_Finite (Fab) and then Is_Finite (Fba)) then
         return
           Failed
             (Result'
                (No_Value,
                 0,
                 29,
                 (No_Value, 0, 29, "the contour sum is not finite")));
      end if;
      return
        (Success, 0, 0, Fab, Fba, Pa.Area, Pb.Area, Err / Two_Pi_A);
   end Polygon_View_Factor;
end Ricemath_Viewfactor.Generic_Real.Polygons;
