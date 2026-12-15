--  Float helpers of the Rust Float trait (sqrt, atan2, hypot).
--  They use IEEE floating arithmetic outside SPARK.

generic
   type Real is digits <>;
   with package Types is new Real_Types (Real);
package Ricemath_Paraxial.Real_Math
  with SPARK_Mode => Off
is
   function Sqrt (Value : Real) return Real;
   function Atan2 (Y, X : Real) return Real;
   function Hypot (X, Y : Real) return Real;
end Ricemath_Paraxial.Real_Math;
