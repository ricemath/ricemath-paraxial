with Ricemath_Paraxial.Real_Math;
--  IEEE floating arithmetic is outside SPARK.

package body Ricemath_Paraxial.Gaussian
  with SPARK_Mode => Off
is
   use Types;
   package Math is new Real_Math (Real, Types);
   use Math;
   function Value (V : Real) return Scalar_Results.Result
   is (if Is_Finite (V)
       then (True, No_Value, 0, 0, V)
       else
         Scalar_Results.Fail
           (None ("the result is not a finite value of the type")));
   function Inputs (W, Lambda, N : Real) return Error
   is (Check ("waist_radius", W)
       or Check ("wavelength", Lambda)
       or Check ("index", N));
   function Inputs_M2 (W, Lambda, N, M2 : Real) return Error
   is (Inputs (W, Lambda, N)
       or Check ("m2", M2, False)
       or (if M2 < One
           then Invalid ("m2", "must be at least 1")
           else None ("")));
   function Rayleigh_Range
     (Waist_Radius, Wavelength, Index : Real) return Scalar_Results.Result
   is
      E : constant Error := Inputs (Waist_Radius, Wavelength, Index);
      K : Real;
   begin
      if E.Reason_Length > 0 then
         return Scalar_Results.Fail (E);
      end if;
      K := Pi * Index;
      return Value ((K * Waist_Radius) * (Waist_Radius / Wavelength));
   end Rayleigh_Range;
   function Beam_Radius
     (Waist_Radius, Rayleigh_Range, Z : Real) return Scalar_Results.Result
   is
      E : constant Error :=
        Check ("waist_radius", Waist_Radius)
        or Check ("rayleigh_range", Rayleigh_Range)
        or Check ("z", Z, False);
   begin
      if E.Reason_Length > 0 then
         return Scalar_Results.Fail (E);
      end if;
      return Value (Waist_Radius * Hypot (One, Z / Rayleigh_Range));
   end Beam_Radius;
   function Wavefront_Curvature
     (Rayleigh_Range, Z : Real) return Scalar_Results.Result
   is
      E : constant Error :=
        Check ("rayleigh_range", Rayleigh_Range) or Check ("z", Z, False);
      H : Real;
   begin
      if E.Reason_Length > 0 then
         return Scalar_Results.Fail (E);
      end if;
      H := Hypot (Z, Rayleigh_Range);
      return Value ((Z / H) / H);
   end Wavefront_Curvature;
   function Gouy_Phase (Rayleigh_Range, Z : Real) return Scalar_Results.Result
   is
      E : constant Error :=
        Check ("rayleigh_range", Rayleigh_Range) or Check ("z", Z, False);
   begin
      if E.Reason_Length > 0 then
         return Scalar_Results.Fail (E);
      end if;
      return Value (Atan2 (Z, Rayleigh_Range));
   end Gouy_Phase;
   function Divergence_Half_Angle
     (Waist_Radius, Wavelength, Index : Real) return Scalar_Results.Result
   is
      E : constant Error := Inputs (Waist_Radius, Wavelength, Index);
      K : Real;
   begin
      if E.Reason_Length > 0 then
         return Scalar_Results.Fail (E);
      end if;
      K := Pi * Index;
      return Value (Wavelength / (K * Waist_Radius));
   end Divergence_Half_Angle;
   function Waist_From_Beam
     (Beam_Radius, Curvature, Wavelength, Index : Real)
      return Waist_Results.Result
   is
      E                                 : constant Error :=
        Check ("beam_radius", Beam_Radius)
        or Check ("curvature", Curvature, False)
        or Check ("wavelength", Wavelength)
        or Check ("index", Index);
      K, B, H, ZQ, ZR, Radius, Position : Real;
   begin
      if E.Reason_Length > 0 then
         return Waist_Results.Fail (E);
      end if;
      K := Pi * Index;
      B := (Wavelength / (K * Beam_Radius)) / Beam_Radius;
      H := Hypot (Curvature, B);
      ZQ := (Curvature / H) / H;
      ZR := (B / H) / H;
      Radius := Sqrt (Wavelength / K) * Sqrt (ZR);
      Position := -ZQ;
      if not (Is_Finite (Radius) and Is_Finite (Position)) then
         return
           Waist_Results.Fail
             (None
                ("a field of the result is not a finite value of the type"));
      end if;
      return (True, No_Value, 0, 0, (Radius, Position));
   end Waist_From_Beam;
   function Rayleigh_Range_M2
     (Waist_Radius, Wavelength, Index, M2 : Real) return Scalar_Results.Result
   is
      E : constant Error := Inputs_M2 (Waist_Radius, Wavelength, Index, M2);
      K : Real;
   begin
      if E.Reason_Length > 0 then
         return Scalar_Results.Fail (E);
      end if;
      K := Pi * Index;
      return Value (((K * Waist_Radius) * (Waist_Radius / Wavelength)) / M2);
   end Rayleigh_Range_M2;
   function Divergence_Half_Angle_M2
     (Waist_Radius, Wavelength, Index, M2 : Real) return Scalar_Results.Result
   is
      E : constant Error := Inputs_M2 (Waist_Radius, Wavelength, Index, M2);
      K : Real;
   begin
      if E.Reason_Length > 0 then
         return Scalar_Results.Fail (E);
      end if;
      K := Pi * Index;
      return Value ((M2 * Wavelength) / (K * Waist_Radius));
   end Divergence_Half_Angle_M2;
   function Gouy_Phase_Hermite_Gauss
     (Rayleigh_Range, Z : Real; M, N : Interfaces.Unsigned_32)
      return Scalar_Results.Result
   is
      Phase : constant Scalar_Results.Result := Gouy_Phase (Rayleigh_Range, Z);
   begin
      if not Phase.Success then
         return Phase;
      end if;
      return
        Value (Real (Long_Float (M) + Long_Float (N) + 1.0) * Phase.Value);
   end Gouy_Phase_Hermite_Gauss;
   function Gouy_Phase_Laguerre_Gauss
     (Rayleigh_Range, Z : Real;
      P                 : Interfaces.Unsigned_32;
      L                 : Interfaces.Integer_32) return Scalar_Results.Result
   is
      Phase : constant Scalar_Results.Result := Gouy_Phase (Rayleigh_Range, Z);
   begin
      if not Phase.Success then
         return Phase;
      end if;
      return
        Value
          (Real (2.0 * Long_Float (P) + abs Long_Float (L) + 1.0)
           * Phase.Value);
   end Gouy_Phase_Laguerre_Gauss;
end Ricemath_Paraxial.Gaussian;
