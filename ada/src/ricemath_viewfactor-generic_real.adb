--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off because this unit handles IEEE floating-point values.

package body Ricemath_Viewfactor.Generic_Real
  with SPARK_Mode => Off
is
   function Log_1p (X : Real) return Real is
      U : constant Real := One + X;
   begin
      if U = One or else not Is_Finite (X) then
         return X;
      elsif U <= Zero then
         return Nan;
      end if;
      --  Correct the rounding of 1+x before taking the logarithm.
      return Fn.Log (U) * (X / (U - One));
   end Log_1p;
   function Exp_M1 (X : Real) return Real is
      Term, Total : Real := X;
   begin
      if abs X <= Half then
         --  Taylor terms are small here; 24 terms suffice for both types.
         for K in 2 .. 24 loop
            Term := Term * X / Real (K);
            Total := Total + Term;
         end loop;
         return Total;
      end if;
      return
        (if X < -Real (Real'Machine_Emax)
         then -One
         elsif not Is_Finite (X)
         then Nan
         else Fn.Exp (X) - One);
   end Exp_M1;
   Overflow_Text : constant String :=
     "a ratio of the inputs is outside the range of the float type";
   function Is_Finite (Value : Real) return Boolean
   is (Value = Value and then abs Value <= Max);
   function Ok (Value : Real) return Result
   is (Success, 0, 0, Value);
   function Invalid (Name, Reason : String) return Result
   is (Invalid_Input,
       Name'Length,
       Reason'Length,
       (Invalid_Input, Name'Length, Reason'Length, Reason, Name));
   function Finite_Value (Value : Real) return Result
   is (if Is_Finite (Value)
       then Ok (Value)
       else
         (No_Value,
          0,
          Overflow_Text'Length,
          (No_Value, 0, Overflow_Text'Length, Overflow_Text)));
   function Require (Valid : Boolean; Name, Reason : String) return Result
   is (if Valid then Ok (Zero) else Invalid (Name, Reason));
   function "and" (Left, Right : Result) return Result
   is (if Left.Kind /= Success then Left else Right);
   function Check_Finite (Name : String; Value : Real) return Result
   is (Require (Is_Finite (Value), Name, "must be finite"));
   function Check_Non_Negative (Name : String; Value : Real) return Result
   is (Check_Finite (Name, Value)
       and Require (Value >= Zero, Name, "must be at least 0"));
   function Check_Positive (Name : String; Value : Real) return Result
   is (Check_Non_Negative (Name, Value)
       and Require (Value > Zero, Name, "must be greater than 0"));
   function Check_Annulus
     (Inner, Outer           : Real;
      Inner_Name, Outer_Name : String;
      Positive_Inner         : Boolean := False) return Result
   is ((if Positive_Inner
        then Check_Positive (Inner_Name, Inner)
        else Check_Non_Negative (Inner_Name, Inner))
       and Check_Positive (Outer_Name, Outer)
       and Require
             (Outer > Inner,
              Outer_Name,
              "must be greater than " & Inner_Name));
   function Hypot (X, Y : Real) return Real is
      Hi : constant Real := Real'Max (abs X, abs Y);
      Lo : constant Real := Real'Min (abs X, abs Y);
   begin
      if Hi = Zero then
         return Zero;
      elsif not Is_Finite (Hi) then
         return Hi;
      end if;
      return Hi * Fn.Sqrt (One + (Lo / Hi) * (Lo / Hi));
   end Hypot;
   function Uncertain_Failure (Item : Result) return Uncertain_Result
   is (case Item.Kind is
         when Invalid_Input =>
           (Invalid_Input,
            Item.Name_Length,
            Item.Reason_Length,
            0,
            Item.Failure),
         when Success       => raise Program_Error,
         when No_Value      =>
           (No_Value,
            0,
            Item.Reason_Length,
            0,
            (No_Value, 0, Item.Reason_Length, Item.Failure.Reason)));
   function Bad_Std_Dev (U : Gradient_Array; Count : Natural) return Natural is
   begin
      for I in 1 .. Count loop
         if not Is_Finite (U (I)) or else U (I) < Zero then
            return I;
         end if;
      end loop;
      return 0;
   end Bad_Std_Dev;
   function Std_Dev_Failure (Index : Positive) return Uncertain_Result is
      Name   : constant String := "std_dev";
      Reason : constant String :=
        "of input" & Positive'Image (Index) & " must be finite and at least 0";
   begin
      return Uncertain_Failure (Invalid (Name, Reason));
   end Std_Dev_Failure;
   function Leaves
     (M : Measured; Lo, Hi : Real; Lo_Open, Hi_Open : Boolean) return Boolean
   is
      Low  : constant Real := M.Value - Two * M.Std_Dev;
      High : constant Real := M.Value + Two * M.Std_Dev;
   begin
      return
        (if Lo_Open then Low <= Lo else Low < Lo)
        or else (if Hi_Open then High >= Hi else High > Hi);
   end Leaves;
   function Make_Uncertain
     (Value : Real; Count : Natural; G, U : Gradient_Array; Near_Name : String)
      return Uncertain_Result
   is
      Sum : Real := Zero;
   begin
      for I in 1 .. Count loop
         if not Is_Finite (G (I)) then
            return Uncertain_Failure (Finite_Value (Nan));
         end if;
         Sum := Sum + (G (I) * U (I)) * (G (I) * U (I));
      end loop;
      if not Is_Finite (Sum) then
         return Uncertain_Failure (Finite_Value (Nan));
      end if;
      return
        (Kind          => Success,
         Name_Length   => 0,
         Reason_Length => 0,
         Note_Length   => Near_Name'Length,
         Value         => Value,
         Std_Dev       => Fn.Sqrt (Sum),
         Count         => Count,
         Gradient      => G,
         Note          =>
           (if Near_Name'Length > 0 then Near_Limit else No_Note),
         Note_Text     => Near_Name);
   end Make_Uncertain;
   function Image (Item : Uncertain_Result) return String
   is (case Item.Kind is
         when Success                  =>
           (case Item.Note is
              when No_Note     => "none",
              when Near_Limit  => "near_limit: " & Item.Note_Text,
              when Unavailable => "unavailable: " & Item.Note_Text),
         when Invalid_Input | No_Value => Display (Item.Failure));
   function Value (Item : Uncertain_Result) return Real is
   begin
      if Item.Kind /= Success then
         raise Uncertain_Error with Display (Item.Failure);
      elsif Item.Note = Unavailable then
         raise Uncertain_Error with "unavailable: " & Item.Note_Text;
      end if;
      return Item.Value;
   end Value;
end Ricemath_Viewfactor.Generic_Real;
