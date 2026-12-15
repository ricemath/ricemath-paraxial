--  Float helpers of the Rust Float trait (sqrt, atan2, hypot).
--  They use IEEE floating arithmetic outside SPARK.

generic
   type Real is digits <>;
   with package Types is new Real_Types (Real);
package Ricemath_Paraxial.Real_Math with SPARK_Mode => Off is
   function Finite (M : Types.Ray_Matrix) return Boolean;
   function Check_Matrix (M : Types.Ray_Matrix) return Error;
   function Check
     (Name : String; V : Real; Positive : Boolean := True) return Error;
   function Check_Waist (W : Types.Waist) return Error;
   function Sqrt (Value : Real) return Real;
   function Atan2 (Y, X : Real) return Real;
   function Hypot (X, Y : Real) return Real;
end Ricemath_Paraxial.Real_Math;
