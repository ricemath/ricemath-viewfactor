with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Viewfactor.Single;
with Ricemath_Viewfactor.Double;

package body Foundation_Tests is
   use AUnit.Assertions;
   use Ricemath_Viewfactor;

   procedure Version_Matches (Object : in out Test) is
      pragma Unreferenced (Object);
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line = "version = """ & Version & """" then
               Found := True;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "Version must match Cargo.toml");
   end Version_Matches;

   procedure Error_Text (Object : in out Test) is
      pragma Unreferenced (Object);
      Invalid     : constant Error := (Invalid_Input, 1, 1, "x", "a");
      Missing     : constant Error := (No_Value, 0, 1, "r");
      Empty       : constant Error := (Invalid_Input, 0, 0, "", "");
      Batch       : constant Batch_Error := (Length_Mismatch, 3, "out", 2, 1);
      S           : constant Single.Result := (Invalid_Input, 1, 1, Invalid);
      D           : constant Double.Result := (No_Value, 0, 1, Missing);
      Empty_Batch : constant Batch_Error := (Length_Mismatch, 0, "", 0, 0);
   begin
      Assert (Display (Invalid) = "invalid input a: x", "InvalidInput");
      Assert (Display (Missing) = "no value: r", "NoValue");
      Assert (Display (Empty) = "invalid input : ", "empty fields");
      Assert (Display (Error'(Success, 0, 0, "")) = "", "success");
      Assert
        (Display (Batch) = "slice out has length 1, expected 2",
         "LengthMismatch");
      Assert (Display (S.Failure) = "invalid input a: x", "f32 failure");
      Assert (Display (D.Failure) = "no value: r", "f64 failure");
      Assert
        (Display (Empty_Batch) = "slice  has length 0, expected 0",
         "empty batch fields");
   end Error_Text;

   procedure Check_32 (Actual, Expected : Float; Message : String);
   procedure Check_64 (Actual, Expected : Long_Float; Message : String);
   procedure Check_Bits (Actual, Expected : Positive; Message : String);

   procedure Check_32 (Actual, Expected : Float; Message : String) is
   begin
      Assert (Actual = Expected, Message);
   end Check_32;

   procedure Check_64 (Actual, Expected : Long_Float; Message : String) is
   begin
      Assert (Actual = Expected, Message);
   end Check_64;

   procedure Check_Bits (Actual, Expected : Positive; Message : String) is
   begin
      Assert (Actual = Expected, Message);
   end Check_Bits;

   procedure Constants_Match (Object : in out Test) is
      pragma Unreferenced (Object);
      S : constant Single.Result := (Success, 0, 0, 0.5);
      D : constant Double.Result := (Success, 0, 0, 0.5);
      R : constant Double.Rect := (0.0, 1.0, 0.0, 2.0);
   begin
      Check_32 (Single.Zero, 0.0, "f32 zero");
      Check_32 (Single.One, 1.0, "f32 one");
      Check_64 (Double.Zero, 0.0, "f64 zero");
      Check_64 (Double.One, 1.0, "f64 one");
      Check_32 (Single.Two, 2.0, "f32 two");
      Check_32 (Single.Half, 0.5, "f32 half");
      Check_64 (Double.Two, 2.0, "f64 two");
      Check_64 (Double.Half, 0.5, "f64 half");
      Check_32 (Single.Pi, 16#1.921FB6#E+0 * 2.0, "f32 pi");
      Check_64 (Double.Pi, 16#1.921FB54442D18#E+0 * 2.0, "f64 pi");
      Check_32 (Single.Epsilon, 2.0**(-23), "f32 epsilon");
      Check_64 (Double.Epsilon, 2.0**(-52), "f64 epsilon");
      Check_32 (Single.Max, (2.0 - 2.0**(-23)) * 2.0**127, "f32 max");
      Check_64 (Double.Max, (2.0 - 2.0**(-52)) * 2.0**1023, "f64 max");
      Check_32 (Single.Min_Positive, 2.0**(-126), "f32 minimum");
      Check_64 (Double.Min_Positive, 2.0**(-1022), "f64 minimum");
      Check_Bits (Single.Mantissa_Digits, 24, "f32 significand");
      Check_Bits (Double.Mantissa_Digits, 53, "f64 significand");
      Assert (Single.Is_Nan (Single.Nan), "f32 NaN");
      Assert (Double.Is_Nan (Double.Nan), "f64 NaN");
      Assert (not Single.Is_Nan (Single.One), "finite value");
      Assert (S.Value = 0.5 and D.Value = 0.5, "success results");
      Assert (R.X1 = 1.0 and R.Y1 = 2.0, "rectangle fields");
   end Constants_Match;
end Foundation_Tests;
