with Ricemath_Paraxial.Real_Math;

generic
   type Real is digits <>;
   with package Types is new Real_Types (Real);
   --  IEEE floating arithmetic is outside SPARK.
package Ricemath_Paraxial.Cavity with SPARK_Mode => Off is
   --  All inputs are finite. L and wavelength are positive.
   --  Bad inputs give Invalid_Input; nonfinite results give No_Value.
   --  An unstable cavity gives No_Value, except symmetric confocal mirrors.
   package Math is new Real_Math (Real, Types);
   package Scalar_Results renames Math.Scalar_Results;
   package Waist_Results renames Math.Waist_Results;
   use Types;
   use Math;
   package Complex_Results is new Result_Types (Types.Complex);
   type Spots is record
      First, Second : Real;
   end record;
   package Spot_Results is new Result_Types (Spots);
   --  g=1-L*c: dimensionless; L positive, c finite in inverse length.
   function G_Parameter (L, C : Real) return Scalar_Results.Result
   is ((declare
          E : constant Error :=
            Check ("length", L) or Check ("curvature", C, False);
        begin
          (if E.Reason_Length > 0
           then Scalar_Results.Fail (E)
           else Value (One - L * C))));
   --  w0=sqrt((lambda*L/pi)*sqrt(p*q)/abs(den)); z=L*g2*u1/den.
   --  p=g1*g2; q=1-p; den=g1+g2-2*p; u1=L*c1. Units: length.
   function Cavity_Waist
     (L, C1, C2, Lambda : Real) return Waist_Results.Result;
   --  w1=sqrt((lambda*L/pi)*sqrt(g2/(g1*q))); w2 swaps g1,g2.
   --  Radii: length; curvatures: inverse length; g=1-L*c; q=1-g1*g2.
   function Mirror_Spot_Radii
     (L, C1, C2, Lambda : Real) return Spot_Results.Result;
   --  atan2(sqrt(1-g1*g2),sign(g1)*sqrt(g1*g2)): radians.
   --  L positive; curvatures finite in inverse length; g=1-L*c.
   function Gouy_Phase_One_Pass
     (L, C1, C2 : Real) return Scalar_Results.Result;
   --  t=(A+D)/2: dimensionless; B: length; C: inverse length; det=1.
   --  Invalid_Input: nonfinite m; No_Value: abs(t)>=1 or B=0.
   function Round_Trip_Stability
     (M : Types.Ray_Matrix) return Scalar_Results.Result;
   --  1/q=(D-A)/(2*B)-i*sqrt(1-t*t)/abs(B): inverse length.
   --  Invalid_Input for nonfinite m; No_Value if unstable or q not finite
   --  with positive Im(q). Caller supplies determinant one.
   function Round_Trip_Q (M : Types.Ray_Matrix) return Complex_Results.Result;
   --  theta=atan2(sqrt((1-t)*(1+t)),t); theta if B>0 else 2*pi-theta.
   --  Radians. Invalid_Input: nonfinite m; No_Value: unstable or B=0.
   function Round_Trip_Gouy
     (M : Types.Ray_Matrix) return Scalar_Results.Result;
end Ricemath_Paraxial.Cavity;
