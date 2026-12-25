--  Copyright (c) 2026 Kevin J. Rice
--  SPARK is off for floating-point arithmetic.

generic
package Ricemath_Viewfactor.Generic_Real.Relations with SPARK_Mode => Off is
   type Values is array (Positive range <>) of Real;
   type Shield_Count is range 0 .. 2**32 - 1;
   --  F21=f12*(a1/a2), dimensionless; areas use one area unit.
   --  Invalid_Input: f12 in [0,1], positive areas, all finite, in order.
   --  No_Value: F21>1+2*eps. Rounding excess gives 1; zero f12 gives 0.
   function Reciprocity (F12, A1, A2 : Real) return Result;
   --  F=1-sum(known), dimensionless. Empty input gives 1.
   --  Invalid_Input: known not finite or outside [0,1].
   --  No_Value: sum>1+n*eps. Smaller rounding excess gives 0.
   function Summation_Remainder (Known : Values) return Result;
   --  F=1/((1-e1)/e1+1/f12+(1-e2)/e2*(a1/a2)), dimensionless.
   --  Areas use one area unit. Invalid_Input: e1,e2,a1,a2,f12 in order;
   --  finite positive areas and fractions in (0,1]. No_Value: F21>1
   --  or nonfinite arithmetic. Heat flow=sigma*a1*F*(T1**4-T2**4).
   function Two_Surface_Exchange (E1, E2, A1, A2, F12 : Real) return Result;
   --  Same units and errors. Replace f12 by space=f12+L*R/(L*a1/a2+R),
   --  L=1-f12, R=1-F21; a missing path adds zero.
   function Reradiating_Exchange (E1, E2, A1, A2, F12 : Real) return Result;
   --  F=1/(1/e1+1/e2-1+shields*(2/e_shield-1)), dimensionless.
   --  Invalid_Input: finite e1,e2,e_shield in (0,1], in order, also
   --  with zero shields. No_Value: nonfinite arithmetic.
   function Shielded_Plates_Exchange
     (E1, E2, E_Shield : Real; Shields : Shield_Count) return Result;
   --  Gray enclosure. N is Area'Length; F is row-major N*N, the same
   --  checks as the Rust function. Q(I) = A(I)*(J(I) - sum F(I,J)*J(J)),
   --  W. Q must have N entries; Q is set only on success. The result
   --  Value is zero on success. No_Value: zero pivot or nonfinite value.
   --  Invalid_Input names n, f, area, emissivity, eb, q, in order.
   function Gray_Enclosure_Heat_Flows
     (F, Area, Emissivity, Eb : Values; Q : out Values) return Result;

   --  Uncertain forms: one Measured for each input, in the plain order.
   function Reciprocity (F12, A1, A2 : Measured) return Uncertain_Result;
   function Two_Surface_Exchange
     (E1, E2, A1, A2, F12 : Measured) return Uncertain_Result;
   function Reradiating_Exchange
     (E1, E2, A1, A2, F12 : Measured) return Uncertain_Result;
   --  The shield count is exact; it has no standard deviation.
   function Shielded_Plates_Exchange
     (E1, E2, E_Shield : Measured; Shields : Shield_Count)
      return Uncertain_Result;
end Ricemath_Viewfactor.Generic_Real.Relations;
