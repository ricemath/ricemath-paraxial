with Ricemath_Paraxial.Uncertain;

generic
   type Real is digits <>;
   with package Types is new Real_Types (Real);
   --  IEEE floating arithmetic is outside SPARK.
package Ricemath_Paraxial.Beam with SPARK_Mode => Off is
   package Complex_Results is new Result_Types (Types.Complex);
   package Waist_Results is new Result_Types (Types.Waist);
   package U is new Ricemath_Paraxial.Uncertain (Real, Types);
   package Scalar_Results is new Result_Types (Real);
   type Distances is record
      First, Second : Real;
   end record;
   package Distance_Results is new Result_Types (Distances);
   --  q'=(Aq+B)/(Cq+D), Smith division; q,B: length; C: inverse length.
   --  Invalid_Input: bad m/q. No_Value: zero denominator or nonfinite output.
   function Transform_Q
     (M : Types.Ray_Matrix; Q : Types.Complex) return Complex_Results.Result;
   --  q=-position+i*pi*n*w0**2/lambda; w'=sqrt(lambda*Im(q')/(pi*n_out)).
   --  Length units, vacuum lambda, dimensionless n. Invalid_Input: bad inputs.
   --  No_Value: zero denominator, nonpositive Im(q') or nonfinite output.
   function Waist_After_System
     (M                               : Types.Ray_Matrix;
      W                               : Types.Waist;
      Wavelength, Index_In, Index_Out : Real) return Waist_Results.Result;
   --  4*Im(q1)*Im(q2)/|q1-conj(q2)|**2; dimensionless, q in length units.
   --  Invalid_Input: nonfinite q or Im(q)<=0. No_Value: nonfinite output.
   function Mode_Overlap (Q1, Q2 : Types.Complex) return Scalar_Results.Result;
   --  (f+w1/w2*X,f+w2/w1*X); X=sqrt((f-f0)*(f+f0)); f0=pi*n*w1*w2/lambda.
   --  Length units, vacuum lambda, dimensionless n. Invalid_Input: bad inputs.
   --  No_Value: f<f0 or nonfinite output.
   function Mode_Matching_Distances
     (Waist_In, Waist_Out, Focal_Length, Wavelength, Index : Real)
      return Distance_Results.Result;

   --  Uncertain calls: same names. One U.Measured per real input, in the
   --  order of the plain function; Corr none means independent. The value is
   --  the plain result, bit for bit.
   --  Inputs: q1.re, q1.im, q2.re, q2.im. Near_limit names an imaginary part
   --  within 2 std_dev of 0.
   function Mode_Overlap
     (Q1_Re, Q1_Im, Q2_Re, Q2_Im : U.Measured;
      Corr                       : U.Correlation := U.No_Correlation)
      return U.Output;
   type Distance_Outputs (Count : Natural) is record
      Distance_In, Distance_Out : U.Output (Count);
   end record;
   --  Inputs: waist_in, waist_out, focal_length, wavelength, index. An output
   --  is unavailable when its slope is infinite for an input with std_dev > 0.
   function Mode_Matching_Distances
     (Waist_In, Waist_Out, Focal_Length, Wavelength, Index : U.Measured;
      Corr                                                 : U.Correlation :=
        U.No_Correlation) return Distance_Outputs;
   type Complex_Output (Count : Natural) is record
      Re, Im : U.Output (Count);
   end record;
   --  Inputs: m.a, m.b, m.c, m.d, q.re, q.im. Near_limit names q.im within
   --  2 std_dev of 0. The call raises within 2 std_dev of the pole
   --  C q + D = 0.
   function Transform_Q
     (M    : U.Measured_Matrix;
      Q_Re : U.Measured;
      Q_Im : U.Measured;
      Corr : U.Correlation := U.No_Correlation) return Complex_Output;
   type Waist_Outputs (Count : Natural) is record
      Radius, Position : U.Output (Count);
   end record;
   --  Inputs: m.a, m.b, m.c, m.d, waist_radius, waist_position, wavelength,
   --  index_in, index_out. Near_limit names m.a when Im(q') is within 2
   --  std_dev of 0.
   function Waist_After_System
     (M                               : U.Measured_Matrix;
      Waist_Radius, Waist_Position    : U.Measured;
      Wavelength, Index_In, Index_Out : U.Measured;
      Corr                            : U.Correlation := U.No_Correlation)
      return Waist_Outputs;
end Ricemath_Paraxial.Beam;
