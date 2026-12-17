--  Float helpers of the Rust Float trait (sqrt, atan2, hypot).
--  They use IEEE floating arithmetic outside SPARK.

generic
   type Real is digits <>;
   with package Types is new Real_Types (Real);
package Ricemath_Paraxial.Real_Math with SPARK_Mode => Off is
   function Invalid (Name, Reason : String) return Error
   is ((Invalid_Input, Name'Length, Reason'Length, Reason, Name));
   function None (Reason : String) return Error
   is ((No_Value, 0, Reason'Length, Reason));
   --  An empty reason marks a successful validation. Keep the first fault.
   function "or" (Left, Right : Error) return Error
   is (if Left.Reason_Length > 0 then Left else Right);
   package Scalar_Results is new Result_Types (Real);
   package Waist_Results is new Result_Types (Types.Waist);
   function Value (V : Real) return Scalar_Results.Result;
   function Value (V : Types.Waist) return Waist_Results.Result;
   function Finite (M : Types.Ray_Matrix) return Boolean;
   function Check_Matrix (M : Types.Ray_Matrix) return Error;
   function Check
     (Name : String; V : Real; Positive : Boolean := True) return Error;
   function Check_Waist (W : Types.Waist) return Error;
   function Sqrt (Value : Real) return Real;
   function Atan2 (Y, X : Real) return Real;
   function Hypot (X, Y : Real) return Real;
end Ricemath_Paraxial.Real_Math;
