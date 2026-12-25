with Ricemath_Paraxial.Real_Math;
with Interfaces;

generic
   type Real is digits <>;
   with package Types is new Real_Types (Real);
   --  IEEE floating arithmetic is outside SPARK.
package Ricemath_Paraxial.Modes with SPARK_Mode => Off is
   --  Complex field and intensity of Hermite-Gauss, Laguerre-Gauss and
   --  elliptical Gaussian laser modes. Lengths share one unit; the field
   --  has the inverse unit (total power 1), the intensity its square.
   --  Time factor exp(-i k z) with the plane wave left out; Gouy phase
   --  is plus. Bad inputs give Invalid_Input; a nonfinite result gives
   --  No_Value. The inner calculation uses Long_Float.
   package Math is new Real_Math (Real, Types);
   package Scalar_Results renames Math.Scalar_Results;
   package Complex_Results is new Result_Types (Types.Complex);
   Max_Order : constant Interfaces.Unsigned_32 := 10_000;
   --  Orders L and M at most Max_Order; X, Y, Z finite; waist radius,
   --  wavelength and index finite and above 0.
   function Hermite_Gauss_Amplitude
     (L, M                                     : Interfaces.Unsigned_32;
      X, Y, Z, Waist_Radius, Wavelength, Index : Real)
      return Complex_Results.Result;
   function Hermite_Gauss_Intensity
     (L, M                                     : Interfaces.Unsigned_32;
      X, Y, Z, Waist_Radius, Wavelength, Index : Real)
      return Scalar_Results.Result;
   --  P and abs L at most Max_Order; R finite and not negative (length);
   --  Phi in radians; others as for Hermite_Gauss_Amplitude.
   function Laguerre_Gauss_Amplitude
     (P                                          : Interfaces.Unsigned_32;
      L                                          : Interfaces.Integer_32;
      R, Phi, Z, Waist_Radius, Wavelength, Index : Real)
      return Complex_Results.Result;
   function Laguerre_Gauss_Intensity
     (P                                          : Interfaces.Unsigned_32;
      L                                          : Interfaces.Integer_32;
      R, Phi, Z, Waist_Radius, Wavelength, Index : Real)
      return Scalar_Results.Result;
   --  Waist radius and focus position on each axis; each axis carries
   --  half of the Gouy phase.
   function Elliptical_Gauss_Amplitude
     (X, Y, Z, Waist_X, Waist_Y, Z0_X, Z0_Y, Wavelength, Index : Real)
      return Complex_Results.Result;
end Ricemath_Paraxial.Modes;
