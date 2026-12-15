generic
   type Real is digits <>;
   with package Types is new Real_Types (Real);
   --  IEEE floating arithmetic is outside SPARK.
package Ricemath_Paraxial.Beam with SPARK_Mode => Off is
   package Complex_Results is new Result_Types (Types.Complex);
   package Waist_Results is new Result_Types (Types.Waist);
   package Scalar_Results is new Result_Types (Real);
   type Distances is record
      First, Second : Real;
   end record;
   package Distance_Results is new Result_Types (Distances);
   --  q'=(Aq+B)/(Cq+D), Smith division. q and B: length; C: inverse
   --  length.
   --  Invalid_Input: nonfinite m/q or Im(q)<=0. No_Value: zero
   --  divisor/overflow.
   function Transform_Q
     (M : Types.Ray_Matrix; Q : Types.Complex) return Complex_Results.Result;
   --  q=-position+i*pi*n*w0**2/lambda;
   --  radius=sqrt(lambda*Im(q')/(pi*n_out)).
   --  Lengths share a unit; indices are dimensionless; lambda is in
   --  vacuum.
   --  Invalid_Input: bad m, waist, lambda, indices. No_Value: bad
   --  output q/waist.
   function Waist_After_System
     (M                               : Types.Ray_Matrix;
      W                               : Types.Waist;
      Wavelength, Index_In, Index_Out : Real) return Waist_Results.Result;
   --  4*Im(q1)*Im(q2)/|q1-conj(q2)|**2, dimensionless; q uses one
   --  length unit.
   --  Invalid_Input: nonfinite q or Im(q)<=0. No_Value: nonfinite
   --  result.
   function Mode_Overlap (Q1, Q2 : Types.Complex) return Scalar_Results.Result;
   --  (f+w1/w2*X,f+w2/w1*X), X=sqrt((f-f0)*(f+f0)),
   --  f0=pi*n*w1*w2/lambda.
   --  Distances share a length unit; vacuum wavelength; dimensionless
   --  index.
   --  Invalid_Input: nonpositive/nonfinite input. No_Value: f<f0 or
   --  overflow.
   function Mode_Matching_Distances
     (Waist_In, Waist_Out, Focal_Length, Wavelength, Index : Real)
      return Distance_Results.Result;
end Ricemath_Paraxial.Beam;
