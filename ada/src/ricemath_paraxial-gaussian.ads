with Interfaces;

generic
   type Real is digits <>;
   with package Types is new Real_Types (Real);
   --  IEEE floating arithmetic is outside SPARK.
package Ricemath_Paraxial.Gaussian with SPARK_Mode => Off is
   --  Each function checks inputs first. Bad inputs give Invalid_Input;
   --  nonfinite results give No_Value. Lengths share one unit.
   package Scalar_Results is new Result_Types (Real);
   package Waist_Results is new Result_Types (Types.Waist);
   --  pi*n*w0**2/lambda: length. Inputs positive and finite.
   function Rayleigh_Range
     (Waist_Radius, Wavelength, Index : Real) return Scalar_Results.Result;
   --  w0*hypot(1,z/zR): length. Positive w0,zR; finite z.
   function Beam_Radius
     (Waist_Radius, Rayleigh_Range, Z : Real) return Scalar_Results.Result;
   --  z/(z**2+zR**2): inverse length. Positive zR; finite z.
   function Wavefront_Curvature
     (Rayleigh_Range, Z : Real) return Scalar_Results.Result;
   --  atan2(z,zR): radians. Positive zR; finite z.
   function Gouy_Phase (Rayleigh_Range, Z : Real) return Scalar_Results.Result;
   --  lambda/(pi*n*w0): radians. Lengths share a unit; n dimensionless.
   function Divergence_Half_Angle
     (Waist_Radius, Wavelength, Index : Real) return Scalar_Results.Result;
   --  1/q=curvature-i*lambda/(pi*n*w**2); w0=sqrt(lambda*Im(q)/(pi*n)).
   --  Radius, position=-Re(q): length; curvature: inverse length.
   function Waist_From_Beam
     (Beam_Radius, Curvature, Wavelength, Index : Real)
      return Waist_Results.Result;
   --  pi*n*w0**2/(m2*lambda): length; m2 and n dimensionless.
   --  Positive finite inputs; finite m2>=1. Errors follow the common rule.
   function Rayleigh_Range_M2
     (Waist_Radius, Wavelength, Index, M2 : Real) return Scalar_Results.Result;
   --  m2*lambda/(pi*n*w0): radians; lengths share a unit.
   --  Positive finite inputs; finite m2>=1. Errors follow the common rule.
   function Divergence_Half_Angle_M2
     (Waist_Radius, Wavelength, Index, M2 : Real) return Scalar_Results.Result;
   --  (m+n+1)*atan2(z,zR): radians; lengths share a unit.
   function Gouy_Phase_Hermite_Gauss
     (Rayleigh_Range, Z : Real; M, N : Interfaces.Unsigned_32)
      return Scalar_Results.Result;
   --  (2*p+abs(l)+1)*atan2(z,zR): radians; lengths share a unit.
   function Gouy_Phase_Laguerre_Gauss
     (Rayleigh_Range, Z : Real;
      P                 : Interfaces.Unsigned_32;
      L                 : Interfaces.Integer_32) return Scalar_Results.Result;
end Ricemath_Paraxial.Gaussian;
