with Interfaces;
with Ricemath_Paraxial.Real_Math;
with Ricemath_Paraxial.Uncertain;

generic
   --  IEEE floating arithmetic is outside SPARK.
   type Real is digits <>;
   with package Types is new Real_Types (Real);
package Ricemath_Paraxial.Matrix with SPARK_Mode => Off is
   package Math is new Real_Math (Real, Types);
   package Scalar_Results renames Math.Scalar_Results;
   package U is new Ricemath_Paraxial.Uncertain (Real, Types);
   package Matrix_Results is new Result_Types (Types.Ray_Matrix);
   package Ray_Results is new Result_Types (Types.Ray);
   type Matrix_Array is array (Positive range <>) of Types.Ray_Matrix;
   --  [[1,d],[0,1]]; d: length, any finite value. Invalid_Input: distance.
   function Propagation (Distance : Real) return Matrix_Results.Result;
   --  [[1,0],[-1/f,1]]; f: length. Invalid_Input: focal_length (0, nonfinite).
   --  No_Value: nonfinite field.
   function Thin_Lens (Focal_Length : Real) return Matrix_Results.Result;
   --  [[1,0],[-2c,1]]; c: inverse length. Invalid_Input: curvature.
   --  No_Value: nonfinite field.
   function Curved_Mirror (Curvature : Real) return Matrix_Results.Result;
   --  [[1,0],[(n1-n2)c/n2,n1/n2]]; c: inverse length; n: unitless, positive.
   --  Invalid_Input: curvature, index_before, index_after. No_Value: field.
   function Curved_Interface
     (Curvature, Index_Before, Index_After : Real)
      return Matrix_Results.Result;
   --  second*first; unitless/length mix as in the ABCD convention.
   --  Invalid_Input: second, first. No_Value: nonfinite field.
   function Compose
     (Second, First : Types.Ray_Matrix) return Matrix_Results.Result;
   --  [[cos x,L sin(x)/x],[-g sin x,cos x]], x=g*L; L: length; g: 1/length.
   --  Invalid_Input: length, gradient (negative). No_Value: x or field.
   function Grin_Medium (Length, Gradient : Real) return Matrix_Results.Result;
   --  m**n by squaring; n=0 gives the identity. Invalid_Input: m.
   --  No_Value: nonfinite product.
   function Matrix_Power
     (M : Types.Ray_Matrix; N : Interfaces.Unsigned_32)
      return Matrix_Results.Result;
   --  e(k)*...*e(1); empty list gives the identity. Invalid_Input: elements.
   --  No_Value: nonfinite product.
   function System_Matrix
     (Elements : Matrix_Array) return Matrix_Results.Result;
   --  (A*y+B*u, C*y+D*u); y: length, u: slope. Invalid_Input: m, ray.
   --  No_Value: nonfinite field.
   function Trace_Ray
     (M : Types.Ray_Matrix; R : Types.Ray) return Ray_Results.Result;
   --  Exact refraction at a sphere; c: inverse length, n: positive, unitless.
   --  Invalid_Input: curvature, index_before, index_after, ray.
   --  No_Value: missed sphere, total internal reflection, backward ray.
   function Real_Refract
     (Curvature, Index_Before, Index_After : Real; R : Types.Ray)
      return Ray_Results.Result;
   --  (y+d*u, u); d, y: length. Invalid_Input: distance, ray.
   --  No_Value: nonfinite field.
   function Real_Transfer
     (Distance : Real; R : Types.Ray) return Ray_Results.Result;
   --  A*D-B*C; unitless. Invalid_Input: m. No_Value: nonfinite result.
   function Determinant (M : Types.Ray_Matrix) return Scalar_Results.Result;

   --  The two outputs of a ray call, each with its uncertainty.
   type Ray_Output (Count : Natural) is record
      Height, Slope : U.Output (Count);
   end record;

   --  Uncertain calls: same names. One U.Measured per input, in the order of
   --  the plain function. Corr is the correlation matrix (none: independent).
   --  A failure of the plain call or a bad std_dev raises U.Uncertain_Error.
   function Propagation
     (Distance : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Matrix_Output;
   function Thin_Lens
     (Focal_Length : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Matrix_Output;
   function Curved_Mirror
     (Curvature : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Matrix_Output;
   function Curved_Interface
     (Curvature, Index_Before, Index_After : U.Measured;
      Corr                                 : U.Correlation := U.No_Correlation)
      return U.Matrix_Output;
   --  Inputs in field order: second (a, b, c, d), then first.
   function Compose
     (Second, First : U.Measured_Matrix;
      Corr          : U.Correlation := U.No_Correlation)
      return U.Matrix_Output;
   function Determinant
     (M : U.Measured_Matrix; Corr : U.Correlation := U.No_Correlation)
      return U.Output;
   --  m**n with measured elements a, b, c, d; n is exact. No seam, no limit.
   function Matrix_Power
     (M    : U.Measured_Matrix;
      N    : Interfaces.Unsigned_32;
      Corr : U.Correlation := U.No_Correlation) return U.Matrix_Output;
   --  Inputs: length, gradient. A gradient within 2 std_dev of 0 gives
   --  near_limit. The value is the plain result, bit for bit.
   function Grin_Medium
     (Length, Gradient : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Matrix_Output;
   --  Inputs: distance, height, slope. No seam, no limit.
   function Real_Transfer
     (Distance, Height, Slope : U.Measured;
      Corr                    : U.Correlation := U.No_Correlation)
      return Ray_Output;
   --  Inputs: curvature, index_before, index_after, height, slope. Near_limit
   --  names an index within 2 std_dev of 0.
   function Real_Refract
     (Curvature, Index_Before, Index_After, Height, Slope : U.Measured;
      Corr                                                : U.Correlation :=
        U.No_Correlation) return Ray_Output;
   --  Inputs: m.a, m.b, m.c, m.d, ray.height, ray.slope.
   function Trace_Ray
     (M     : U.Measured_Matrix;
      Ray_H : U.Measured;
      Ray_S : U.Measured;
      Corr  : U.Correlation := U.No_Correlation) return Ray_Output;
end Ricemath_Paraxial.Matrix;
