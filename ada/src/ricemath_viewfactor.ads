--  Copyright (c) 2026 Kevin J. Rice

package Ricemath_Viewfactor
  with SPARK_Mode => On
is
   Version : constant String := "0.1.2";

   type Status_Kind is (Success, Invalid_Input, No_Value);
   type Error
     (Kind          : Status_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      Reason : String (1 .. Reason_Length);
      case Kind is
         when Invalid_Input =>
            Name : String (1 .. Name_Length);

         when Success | No_Value =>
            null;
      end case;
   end record;

   function Display (Item : Error) return String
   with
     Pre =>
       Item.Reason_Length <= Natural'Last - 16
       and then Item.Name_Length <= Natural'Last - 16 - Item.Reason_Length;

   type Batch_Status_Kind is (Length_Mismatch);
   type Batch_Error
     (Kind        : Batch_Status_Kind;
      Name_Length : Natural)
   is record
      Name     : String (1 .. Name_Length);
      Expected : Natural;
      Found    : Natural;
   end record;

   function Display (Item : Batch_Error) return String
   with Pre => Item.Name_Length <= Natural'Last - 32 - 2 * Natural'Width;
end Ricemath_Viewfactor;
