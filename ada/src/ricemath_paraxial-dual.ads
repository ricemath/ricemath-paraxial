with Ricemath_Paraxial.Real_Math;

--  Forward-mode derivative numbers: a value and its gradient over N inputs.
--  They give the exact gradients of the uncertain forms.

generic
   --  IEEE floating arithmetic is outside SPARK.
   type Real is digits <>;
   with package Types is new Real_Types (Real);
   N : Positive;
package Ricemath_Paraxial.Dual with SPARK_Mode => Off is
   package Math is new Real_Math (Real, Types);
   type Grad is array (1 .. N) of Real;
   type D is record
      V : Real;
      G : Grad;
   end record;
   function Constant_Of (V : Real) return D;
   --  Input I of N with value V.
   function Input (V : Real; I : Positive) return D;
   function "+" (A, B : D) return D;
   function "-" (A, B : D) return D;
   function "-" (A : D) return D;
   function "*" (A, B : D) return D;
   function "/" (A, B : D) return D;
   function "*" (A : Real; B : D) return D;
   function Sqrt (A : D) return D;
   function Abs_Of (A : D) return D;
   function Atan2 (Y, X : D) return D;
   function Sigma (A : D; Std : Grad) return Real;
end Ricemath_Paraxial.Dual;
