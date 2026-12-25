with Ricemath_Paraxial.Real_Math;
with Ricemath_Paraxial.Uncertain;
with Interfaces;

generic
   type Real is digits <>;
   with package Types is new Real_Types (Real);
   --  IEEE floating arithmetic is outside SPARK.
package Ricemath_Paraxial.Gaussian with SPARK_Mode => Off is
   --  Each function checks inputs first. Bad inputs give Invalid_Input;
   --  Nonfinite results give No_Value; finite M2 must be at least one.
   package Math is new Real_Math (Real, Types);
   package Scalar_Results renames Math.Scalar_Results;
   package Waist_Results renames Math.Waist_Results;
   package U is new Ricemath_Paraxial.Uncertain (Real, Types);
   use Types;
   use Math;
   --  pi*n*w0**2/lambda: length. Inputs positive and finite.
   function Rayleigh_Range (W, Lambda, N : Real) return Scalar_Results.Result;
   --  w0*hypot(1,z/zR): length. Positive w0,zR; finite z.
   function Beam_Radius (W, ZR, Z : Real) return Scalar_Results.Result
   is ((declare
          E : constant Error :=
            Check ("waist_radius", W)
            or Check ("rayleigh_range", ZR)
            or Check ("z", Z, False);
        begin
          (if E.Reason_Length > 0
           then Scalar_Results.Fail (E)
           else Value (W * Hypot (One, Z / ZR)))));
   --  z/(z**2+zR**2): inverse length. Positive zR; finite z.
   function Wavefront_Curvature (ZR, Z : Real) return Scalar_Results.Result;
   --  atan2(z,zR): radians. Positive zR; finite z.
   function Gouy_Phase (ZR, Z : Real) return Scalar_Results.Result
   is ((declare
          E : constant Error :=
            Check ("rayleigh_range", ZR) or Check ("z", Z, False);
        begin
          (if E.Reason_Length > 0
           then Scalar_Results.Fail (E)
           else Value (Atan2 (Z, ZR)))));
   --  lambda/(pi*n*w0): radians. Lengths share a unit; n dimensionless.
   function Divergence_Half_Angle
     (W, Lambda, N : Real) return Scalar_Results.Result;
   --  1/q=curvature-i*lambda/(pi*n*w**2); w0=sqrt(lambda*Im(q)/(pi*n)).
   --  Radius, position=-Re(q): length; curvature: inverse length.
   function Waist_From_Beam
     (W, C, Lambda, N : Real) return Waist_Results.Result;
   --  pi*n*w0**2/(m2*lambda): length; m2 and n dimensionless.
   function Rayleigh_Range_M2
     (W, Lambda, N, M2 : Real) return Scalar_Results.Result;
   --  m2*lambda/(pi*n*w0): radians; lengths share a unit.
   function Divergence_Half_Angle_M2
     (W, Lambda, N, M2 : Real) return Scalar_Results.Result;
   --  (m+n+1)*atan2(z,zR): radians; lengths share a unit.
   function Gouy_Phase_Hermite_Gauss
     (ZR, Z : Real; M, N : Interfaces.Unsigned_32) return Scalar_Results.Result

      is ((declare
             Phase : constant Scalar_Results.Result := Gouy_Phase (ZR, Z);
           begin
             (if not Phase.Success
              then Phase
              else
                Value
                  (Real (Long_Float (M) + Long_Float (N) + 1.0)
                   * Phase.Value))));
   --  (2*p+abs(l)+1)*atan2(z,zR): radians; lengths share a unit.
   function Gouy_Phase_Laguerre_Gauss
     (ZR, Z : Real; P : Interfaces.Unsigned_32; L : Interfaces.Integer_32)
      return Scalar_Results.Result

      is ((declare
             Phase : constant Scalar_Results.Result := Gouy_Phase (ZR, Z);
           begin
             (if not Phase.Success
              then Phase
              else
                Value
                  (Real (2.0 * Long_Float (P) + abs Long_Float (L) + 1.0)
                   * Phase.Value))));

   --  Uncertain calls: same names. One U.Measured per real input, in the
   --  order of the plain function; integer arguments stay plain and exact,
   --  after the measured ones. Corr is the correlation matrix (none:
   --  independent). A failure of the plain call or a bad std_dev raises
   --  U.Uncertain_Error. The value is the plain result, bit for bit.
   --  Near_limit names a positive input within 2 std_dev of its limit.
   function Rayleigh_Range
     (W, Lambda, N : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Output;
   function Wavefront_Curvature
     (ZR, Z : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Output;
   function Rayleigh_Range_M2
     (W, Lambda, N, M2 : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Output;
   function Beam_Radius
     (W, ZR, Z : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Output;
   function Gouy_Phase
     (ZR, Z : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Output;
   function Divergence_Half_Angle
     (W, Lambda, N : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Output;
   function Divergence_Half_Angle_M2
     (W, Lambda, N, M2 : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Output;
   function Gouy_Phase_Hermite_Gauss
     (ZR, Z : U.Measured;
      M, N  : Interfaces.Unsigned_32;
      Corr  : U.Correlation := U.No_Correlation) return U.Output;
   function Gouy_Phase_Laguerre_Gauss
     (ZR, Z : U.Measured;
      P     : Interfaces.Unsigned_32;
      L     : Interfaces.Integer_32;
      Corr  : U.Correlation := U.No_Correlation) return U.Output;
   type Waist_Output (Count : Natural) is record
      Radius, Position : U.Output (Count);
   end record;
   --  Inputs: beam_radius, curvature, wavelength, index. Near_limit names a
   --  positive input within 2 std_dev of 0.
   function Waist_From_Beam
     (W, C, Lambda, N : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return Waist_Output;
end Ricemath_Paraxial.Gaussian;
