--  Copyright (c) 2026 Kevin J. Rice
package Ricemath_Viewfactor with SPARK_Mode => On is
   Version : constant String := "0.1.1";

   type Status_Kind is (Success, Invalid_Input, No_Value);
   type Error
     (Kind : Status_Kind := Success;
      Name_Length : Natural := 0;
      Reason_Length : Natural := 0)
   is record
      Reason : String (1 .. Reason_Length);
      case Kind is
         when Invalid_Input =>
            Name : String (1 .. Name_Length);
         when Success | No_Value =>
            null;
      end case;
   end record;

   function Display (Item : Error) return String;

   type Batch_Status_Kind is (Length_Mismatch);
   type Batch_Error
     (Kind : Batch_Status_Kind := Length_Mismatch;
      Name_Length : Natural := 0)
   is record
      Name : String (1 .. Name_Length);
      Expected : Natural;
      Found : Natural;
   end record;

   function Display (Item : Batch_Error) return String;
end Ricemath_Viewfactor;
