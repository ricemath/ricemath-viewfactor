--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use IEEE floating-point arithmetic.

package body Ricemath_Viewfactor.Generic_Real.Duals
  with SPARK_Mode => Off
is
   function Chain (V : Real; A : Dual; D : Real) return Dual;
   --  Result with value V whose derivatives are D times those of A.
   function Chain (V : Real; A : Dual; D : Real) return Dual is
      R : Dual := (V => V, G => [others => Zero]);
   begin
      for I in R.G'Range loop
         R.G (I) := D * A.G (I);
      end loop;
      return R;
   end Chain;

   function Const (X : Real) return Dual
   is ((V => X, G => [others => Zero]));

   function Var (X : Real; Index : Positive) return Dual is
      R : Dual := (V => X, G => [others => Zero]);
   begin
      R.G (Index) := One;
      return R;
   end Var;

   function "+" (A, B : Dual) return Dual is
      R : Dual := (V => A.V + B.V, G => [others => Zero]);
   begin
      for I in R.G'Range loop
         R.G (I) := A.G (I) + B.G (I);
      end loop;
      return R;
   end "+";

   function "-" (A, B : Dual) return Dual is
      R : Dual := (V => A.V - B.V, G => [others => Zero]);
   begin
      for I in R.G'Range loop
         R.G (I) := A.G (I) - B.G (I);
      end loop;
      return R;
   end "-";

   function "-" (A : Dual) return Dual
   is (Chain (-A.V, A, -One));

   function "*" (A, B : Dual) return Dual is
      R : Dual := (V => A.V * B.V, G => [others => Zero]);
   begin
      for I in R.G'Range loop
         R.G (I) := A.G (I) * B.V + A.V * B.G (I);
      end loop;
      return R;
   end "*";

   function "/" (A, B : Dual) return Dual is
      Q : constant Real := A.V / B.V;
      R : Dual := (V => Q, G => [others => Zero]);
   begin
      for I in R.G'Range loop
         R.G (I) := (A.G (I) - Q * B.G (I)) / B.V;
      end loop;
      return R;
   end "/";

   function "+" (A : Dual; B : Real) return Dual
   is (A + Const (B));
   function "-" (A : Dual; B : Real) return Dual
   is (A - Const (B));
   function "-" (A : Real; B : Dual) return Dual
   is (Const (A) - B);
   function "*" (A : Real; B : Dual) return Dual
   is (Chain (A * B.V, B, A));
   function "/" (A : Dual; B : Real) return Dual
   is (Chain (A.V / B, A, One / B));

   function Sqrt (A : Dual) return Dual is
      S : constant Real := Fn.Sqrt (A.V);
   begin
      return Chain (S, A, One / (Two * S));
   end Sqrt;

   function Sin (A : Dual) return Dual
   is (Chain (Fn.Sin (A.V), A, Fn.Cos (A.V)));

   function Cos (A : Dual) return Dual
   is (Chain (Fn.Cos (A.V), A, -Fn.Sin (A.V)));

   function Log (A : Dual) return Dual
   is (Chain (Fn.Log (A.V), A, One / A.V));

   function Hypot (A, B : Dual) return Dual is
      H : constant Real := Fn.Hypot (A.V, B.V);
      R : Dual := (V => H, G => [others => Zero]);
   begin
      for I in R.G'Range loop
         R.G (I) := (A.V * A.G (I) + B.V * B.G (I)) / H;
      end loop;
      return R;
   end Hypot;

   --  d atan2(y,x) = (x dy - y dx) / (x^2 + y^2).
   function Arctan (Y, X : Dual) return Dual is
      Den : constant Real := X.V * X.V + Y.V * Y.V;
      R   : Dual := (V => Fn.Arctan (Y.V, X.V), G => [others => Zero]);
   begin
      for I in R.G'Range loop
         R.G (I) := (X.V * Y.G (I) - Y.V * X.G (I)) / Den;
      end loop;
      return R;
   end Arctan;

   function Arctan (A : Dual) return Dual
   is (Arctan (A, Const (One)));

   function Disk (R1, R2, H : Dual) return Dual is
      O    : constant Dual := Const (One);
      X1   : constant Dual := R1 / H;
      X2   : constant Dual := R2 / H;
      Dm   : constant Dual := X1 - X2;
      Sp   : constant Dual := X1 + X2;
      Root : constant Dual := Sqrt (O + Dm * Dm) * Sqrt (O + Sp * Sp);
   begin
      return (Two * (X2 * X2)) / (((O + X1 * X1) + X2 * X2) + Root);
   end Disk;

   function Std_Devs (X : Measured_Array) return Gradient_Array;
   function Std_Devs (X : Measured_Array) return Gradient_Array is
      U : Gradient_Array := [others => Zero];
   begin
      for I in X'Range loop
         U (I) := X (I).Std_Dev;
      end loop;
      return U;
   end Std_Devs;

   function Can_Propagate (X : Measured_Array; Plain : Result) return Boolean
   is (Bad_Std_Dev (Std_Devs (X), X'Length) = 0 and then Plain.Kind = Success);

   function Early_Failure
     (X : Measured_Array; Plain : Result) return Uncertain_Result
   is
      Bad : constant Natural := Bad_Std_Dev (Std_Devs (X), X'Length);
   begin
      if Bad > 0 then
         return Std_Dev_Failure (Bad);
      end if;
      return Uncertain_Failure (Plain);
   end Early_Failure;

   function Propagate
     (Plain  : Result;
      F      : Dual;
      X      : Measured_Array;
      Limits : Limit_Array;
      Names  : String) return Uncertain_Result
   is
      First : Positive := Names'First;
      Near  : Natural := 0;
      Stop  : Natural;
   begin
      --  Index of the first input within 2 std_dev of a limit.
      for I in X'Range loop
         if X (I).Std_Dev > Zero
           and then Leaves (X (I), Limits (I).Lo, Limits (I).Hi, True, True)
         then
            Near := I;
            exit;
         end if;
      end loop;
      if Near = 0 then
         return Make_Uncertain (Plain.Value, X'Length, F.G, Std_Devs (X), "");
      end if;
      for I in 2 .. Near loop
         while Names (First) /= ',' loop
            First := First + 1;
         end loop;
         First := First + 1;
      end loop;
      Stop := First;
      while Stop < Names'Last and then Names (Stop + 1) /= ',' loop
         Stop := Stop + 1;
      end loop;
      return
        Make_Uncertain
          (Plain.Value, X'Length, F.G, Std_Devs (X), Names (First .. Stop));
   end Propagate;
end Ricemath_Viewfactor.Generic_Real.Duals;
