--  Copyright (c) 2026 Kevin J. Rice

with Interfaces;
with Ada.Unchecked_Conversion;

package body Replay is
   use Ricemath_Viewfactor;
   use type Interfaces.Unsigned_64;

   function To_Bits is new
     Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);

   function Dist (A, B : Long_Float) return Long_Float
   is (abs (A - B));

   function Within_Bound
     (Got, Oracle, Scipy : Long_Float; Has_X : Boolean;
      Bound : Long_Float) return Boolean is
   begin
      if Got /= Got then
         return False;
      end if;
      if Dist (Got, Oracle) > Bound then
         return False;
      end if;
      return
        not Has_X
        or else Dist (Got, Scipy) <= Bound + Dist (Scipy, Oracle);
   end Within_Bound;

   function Same_Bits (Left, Right : Long_Float) return Boolean is
   begin
      if Left /= Left and then Right /= Right then
         return True;
      end if;
      return To_Bits (Left) = To_Bits (Right);
   end Same_Bits;

   function Error_Matches
     (Field : String; Kind : Status_Kind; Name : String) return Boolean
   is
      Prefix : constant String := "InvalidInput:";
   begin
      if Field'Length > Prefix'Length
        and then Field (Field'First .. Field'First + Prefix'Length - 1)
                 = Prefix
      then
         return
           Kind = Invalid_Input
           and then Field (Field'First + Prefix'Length .. Field'Last) = Name;
      end if;
      return Kind = No_Value;
   end Error_Matches;
end Replay;
