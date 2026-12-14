--  Copyright (c) 2026 Kevin J. Rice

package body Ricemath_Viewfactor
  with SPARK_Mode => On
is
   function Display (Item : Error) return String is
   begin
      case Item.Kind is
         when Success       =>
            return "";

         when Invalid_Input =>
            return "invalid input " & Item.Name & ": " & Item.Reason;

         when No_Value      =>
            return "no value: " & Item.Reason;
      end case;
   end Display;

   function Decimal (Value : Natural) return String
   with Post => Decimal'Result'Length <= Natural'Width;

   function Decimal (Value : Natural) return String is
      Image : constant String := Natural'Image (Value);
   begin
      return Image (Image'First + 1 .. Image'Last);
   end Decimal;

   function Display (Item : Batch_Error) return String is
   begin
      return
        "slice "
        & Item.Name
        & " has length "
        & Decimal (Item.Found)
        & ", expected "
        & Decimal (Item.Expected);
   end Display;
end Ricemath_Viewfactor;
