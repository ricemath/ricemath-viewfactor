--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because these formulas use IEEE floating-point arithmetic.

--  Forward-mode derivatives. A Dual holds a value and its partial
--  derivatives for up to Max_Inputs inputs. The uncertain forms write each
--  closed form once in Dual arithmetic and read the gradient from the result.

generic
package Ricemath_Viewfactor.Generic_Real.Duals with SPARK_Mode => Off is
   type Dual is record
      V : Real;
      G : Gradient_Array;
   end record;
   function Const (X : Real) return Dual;
   --  Input number Index with value X.
   function Var (X : Real; Index : Positive) return Dual;
   function "+" (A, B : Dual) return Dual;
   function "-" (A, B : Dual) return Dual;
   function "-" (A : Dual) return Dual;
   function "*" (A, B : Dual) return Dual;
   function "/" (A, B : Dual) return Dual;
   function "+" (A : Dual; B : Real) return Dual;
   function "-" (A : Dual; B : Real) return Dual;
   function "-" (A : Real; B : Dual) return Dual;
   function "*" (A : Real; B : Dual) return Dual;
   function "/" (A : Dual; B : Real) return Dual;
   function Sqrt (A : Dual) return Dual;
   function Sin (A : Dual) return Dual;
   function Cos (A : Dual) return Dual;
   function Log (A : Dual) return Dual;
   function Hypot (A, B : Dual) return Dual;
   function Arctan (Y, X : Dual) return Dual;
   function Arctan (A : Dual) return Dual;
   type Measured_Array is array (Positive range <>) of Measured;
   --  Open range of an input. Hi is Max when there is no upper limit.
   type Limit is record
      Lo, Hi : Real;
   end record;
   type Limit_Array is array (Positive range <>) of Limit;
   --  True when the std_devs are valid and the plain call succeeded.
   function Can_Propagate (X : Measured_Array; Plain : Result) return Boolean;
   --  The failure for a call where Can_Propagate is False.
   function Early_Failure
     (X : Measured_Array; Plain : Result) return Uncertain_Result;
   --  Plain value, gradient of F, near_limit note. Names is a comma list.
   --  The standard deviation uses the full gradient with no correlation.
   function Propagate
     (Plain  : Result;
      F      : Dual;
      X      : Measured_Array;
      Limits : Limit_Array;
      Names  : String) return Uncertain_Result;
   --  Closed form of the disk to coaxial disk factor, as in Disk_Pairs.
   function Disk (R1, R2, H : Dual) return Dual;
end Ricemath_Viewfactor.Generic_Real.Duals;
