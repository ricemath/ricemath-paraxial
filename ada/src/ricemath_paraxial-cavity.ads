generic
   type Real is digits <>;
   with package Types is new Real_Types (Real);
   --  IEEE floating arithmetic is outside SPARK.
package Ricemath_Paraxial.Cavity with SPARK_Mode => Off is
   package Scalar_Results is new Result_Types (Real);
   package Waist_Results is new Result_Types (Types.Waist);
   package Complex_Results is new Result_Types (Types.Complex);
   type Spots is record
      First, Second : Real;
   end record;
   package Spot_Results is new Result_Types (Spots);
   --  g=1-L*c: dimensionless; L positive, c finite in inverse length.
   --  Invalid_Input for bad inputs; No_Value for nonfinite output.
   function G_Parameter
     (Length, Curvature : Real) return Scalar_Results.Result;
   --  w0=sqrt((lambda*L/pi)*sqrt(p*q)/abs(den)); z=L*g2*u1/den.
   --  p=g1*g2; q=1-p; den=g1+g2-2*p; u1=L*c1. Outputs: length.
   --  Invalid_Input for bad L,c1,c2,lambda; No_Value if unstable/nonfinite.
   function Cavity_Waist
     (Length, Curvature_1, Curvature_2, Wavelength : Real)
      return Waist_Results.Result;
   --  w1=sqrt((lambda*L/pi)*sqrt(g2/(g1*q))); w2 swaps g1,g2.
   --  Radii: length; curvatures: inverse length; g=1-L*c; q=1-g1*g2.
   --  Invalid_Input for bad L,c1,c2,lambda; No_Value if unstable/nonfinite.
   function Mirror_Spot_Radii
     (Length, Curvature_1, Curvature_2, Wavelength : Real)
      return Spot_Results.Result;
   --  atan2(sqrt(1-g1*g2),sign(g1)*sqrt(g1*g2)): radians.
   --  L positive; curvatures finite in inverse length; g=1-L*c.
   --  Invalid_Input for bad inputs; No_Value if unstable/nonfinite.
   function Gouy_Phase_One_Pass
     (Length, Curvature_1, Curvature_2 : Real) return Scalar_Results.Result;
   --  t=(A+D)/2: dimensionless. Caller supplies determinant one.
   --  B: length; C: inverse length. Invalid_Input for nonfinite m.
   --  No_Value if abs(t)>=1 or B=0.
   function Round_Trip_Stability
     (M : Types.Ray_Matrix) return Scalar_Results.Result;
   --  1/q=(D-A)/(2*B)-i*sqrt(1-t*t)/abs(B): inverse length.
   --  Invalid_Input for nonfinite m; No_Value if unstable or q not finite
   --  with positive Im(q). Caller supplies determinant one.
   function Round_Trip_Q (M : Types.Ray_Matrix) return Complex_Results.Result;
   --  theta=atan2(sqrt((1-t)*(1+t)),t); theta if B>0 else 2*pi-theta.
   --  Radians; determinant one. Invalid_Input for nonfinite m;
   --  No_Value if unstable or B=0.
   function Round_Trip_Gouy
     (M : Types.Ray_Matrix) return Scalar_Results.Result;
end Ricemath_Paraxial.Cavity;
