with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Viewfactor.Single;
with Ricemath_Viewfactor.Double;

package body Foundation_Tests is
   use AUnit.Assertions;
   use Ricemath_Viewfactor;

   procedure Version_Matches (Object : in out Test) is
      pragma Unreferenced (Object);
      File : Ada.Text_IO.File_Type;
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
      Invalid : constant Error :=
        (Invalid_Input, 1, 1, "x", "a");
      Missing : constant Error := (No_Value, 0, 1, "r");
      Empty : constant Error := (Invalid_Input, 0, 0, "", "");
      Batch : constant Batch_Error := (Length_Mismatch, 3, "out", 2, 1);
   begin
      Assert (Display (Invalid) = "invalid input a: x", "InvalidInput");
      Assert (Display (Missing) = "no value: r", "NoValue");
      Assert (Display (Empty) = "invalid input : ", "empty fields");
      Assert (Display (Error'(others => <>)) = "", "success");
      Assert
        (Display (Batch) = "slice out has length 1, expected 2",
         "LengthMismatch");
   end Error_Text;

   procedure Constants_Match (Object : in out Test) is
      pragma Unreferenced (Object);
      use type Single.Result;
      use type Double.Result;
      S : constant Single.Result := (Success, 0, 0, 0.5);
      D : constant Double.Result := (Success, 0, 0, 0.5);
      R : constant Double.Rect := (0.0, 1.0, 0.0, 2.0);
   begin
      Assert (Single.Zero = 0.0 and Single.One = 1.0, "f32 zero, one");
      Assert (Double.Zero = 0.0 and Double.One = 1.0, "f64 zero, one");
      Assert (Single.Two = 2.0 and Single.Half = 0.5, "f32 two, half");
      Assert (Double.Two = 2.0 and Double.Half = 0.5, "f64 two, half");
      Assert (Single.Pi = 16#1.921FB6#E+0 * 2.0, "f32 pi");
      Assert (Double.Pi = 16#1.921FB54442D18#E+0 * 2.0, "f64 pi");
      Assert (Single.Epsilon = 2.0 ** (-23), "f32 epsilon");
      Assert (Double.Epsilon = 2.0 ** (-52), "f64 epsilon");
      Assert (Single.Max = (2.0 - 2.0 ** (-23)) * 2.0 ** 127, "f32 max");
      Assert (Double.Max = (2.0 - 2.0 ** (-52)) * 2.0 ** 1023, "f64 max");
      Assert (Single.Min_Positive = 2.0 ** (-126), "f32 minimum");
      Assert (Double.Min_Positive = 2.0 ** (-1022), "f64 minimum");
      Assert (Single.Mantissa_Digits = 24, "f32 significand");
      Assert (Double.Mantissa_Digits = 53, "f64 significand");
      Assert (Single.Is_Nan (Single.Nan), "f32 NaN");
      Assert (Double.Is_Nan (Double.Nan), "f64 NaN");
      Assert (not Single.Is_Nan (Single.One), "finite value");
      Assert (S.Value = 0.5 and D.Value = 0.5, "success results");
      Assert (R.X1 = 1.0 and R.Y1 = 2.0, "rectangle fields");
   end Constants_Match;
end Foundation_Tests;
