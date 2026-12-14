--  Copyright (c) 2026 Kevin J. Rice
--  Replay helper: the comparison rules of tests/common/mod.rs.

with Ricemath_Viewfactor;

generic
   type Real is digits <>;
   with function To_Long (Item : Real) return Long_Float;
package Replay is
   type Vector is array (Positive range <>) of Real;

   function Within_Bound
     (Got, Oracle, Scipy : Long_Float; Has_X : Boolean;
      Bound : Long_Float) return Boolean;
   --  Route O: |y - o| <= bound. Route X (when Has_X):
   --  |y - x| <= bound + |x - o|. A NaN result fails.

   function Same_Bits (Left, Right : Long_Float) return Boolean;
   --  Equal bits; two NaN values count as equal.

   function Is_Error_Row (Field : String) return Boolean
   is (Field /= "-");

   function Error_Matches
     (Field : String; Kind : Ricemath_Viewfactor.Status_Kind;
      Name : String) return Boolean;
   --  "InvalidInput:<name>" needs Invalid_Input with that name; any
   --  other error text needs No_Value.
end Replay;
