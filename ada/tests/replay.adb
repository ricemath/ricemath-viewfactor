--  Copyright (c) 2026 Kevin J. Rice

with Interfaces;
with Ada.Unchecked_Conversion;

package body Replay is
   use Ricemath_Viewfactor;
   use type Interfaces.Unsigned_64;

   function To_Bits is new
     Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);

   function Within_Bound
     (Got, Oracle, Scipy : Long_Float; Has_X : Boolean;
      Bound : Long_Float) return Boolean is
   begin
      return
        Got = Got
        and then abs (Got - Oracle) <= Bound
        and then
          (not Has_X
           or else abs (Got - Scipy) <= Bound + abs (Scipy - Oracle));
   end Within_Bound;

   function Same_Bits (Left, Right : Long_Float) return Boolean
   is ((Left /= Left and then Right /= Right)
       or else To_Bits (Left) = To_Bits (Right));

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
