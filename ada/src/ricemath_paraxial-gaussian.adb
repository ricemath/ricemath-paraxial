--  IEEE floating arithmetic is outside SPARK.

package body Ricemath_Paraxial.Gaussian
  with SPARK_Mode => Off
is
   use Types;
   use Math;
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
   function Rayleigh_Range (W, Lambda, N : Real) return Scalar_Results.Result
   is
      E : constant Error := Inputs (W, Lambda, N);
      K : Real;
   begin
      if E.Reason_Length > 0 then
         return Scalar_Results.Fail (E);
      end if;
      K := Pi * N;
      return Value ((K * W) * (W / Lambda));
   end Rayleigh_Range;
   function Beam_Radius (W, ZR, Z : Real) return Scalar_Results.Result is
      E : constant Error :=
        Check ("waist_radius", W)
        or Check ("rayleigh_range", ZR)
        or Check ("z", Z, False);
   begin
      if E.Reason_Length > 0 then
         return Scalar_Results.Fail (E);
      end if;
      return Value (W * Hypot (One, Z / ZR));
   end Beam_Radius;
   function Wavefront_Curvature (ZR, Z : Real) return Scalar_Results.Result is
      E : constant Error :=
        Check ("rayleigh_range", ZR) or Check ("z", Z, False);
      H : Real;
   begin
      if E.Reason_Length > 0 then
         return Scalar_Results.Fail (E);
      end if;
      H := Hypot (Z, ZR);
      return Value ((Z / H) / H);
   end Wavefront_Curvature;
   function Gouy_Phase (ZR, Z : Real) return Scalar_Results.Result is
      E : constant Error :=
        Check ("rayleigh_range", ZR) or Check ("z", Z, False);
   begin
      if E.Reason_Length > 0 then
         return Scalar_Results.Fail (E);
      end if;
      return Value (Atan2 (Z, ZR));
   end Gouy_Phase;
   function Divergence_Half_Angle
     (W, Lambda, N : Real) return Scalar_Results.Result
   is
      E : constant Error := Inputs (W, Lambda, N);
      K : Real;
   begin
      if E.Reason_Length > 0 then
         return Scalar_Results.Fail (E);
      end if;
      K := Pi * N;
      return Value (Lambda / (K * W));
   end Divergence_Half_Angle;
   function Waist_From_Beam
     (W, C, Lambda, N : Real) return Waist_Results.Result
   is
      E                                 : constant Error :=
        Check ("beam_radius", W)
        or Check ("curvature", C, False)
        or Check ("wavelength", Lambda)
        or Check ("index", N);
      K, B, H, ZQ, ZR, Radius, Position : Real;
   begin
      if E.Reason_Length > 0 then
         return Waist_Results.Fail (E);
      end if;
      K := Pi * N;
      B := (Lambda / (K * W)) / W;
      H := Hypot (C, B);
      ZQ := (C / H) / H;
      ZR := (B / H) / H;
      Radius := Sqrt (Lambda / K) * Sqrt (ZR);
      Position := -ZQ;
      return Value (Waist'(Radius, Position));
   end Waist_From_Beam;
   function Rayleigh_Range_M2
     (W, Lambda, N, M2 : Real) return Scalar_Results.Result
   is
      E : constant Error := Inputs_M2 (W, Lambda, N, M2);
      K : Real;
   begin
      if E.Reason_Length > 0 then
         return Scalar_Results.Fail (E);
      end if;
      K := Pi * N;
      return Value (((K * W) * (W / Lambda)) / M2);
   end Rayleigh_Range_M2;
   function Divergence_Half_Angle_M2
     (W, Lambda, N, M2 : Real) return Scalar_Results.Result
   is
      E : constant Error := Inputs_M2 (W, Lambda, N, M2);
      K : Real;
   begin
      if E.Reason_Length > 0 then
         return Scalar_Results.Fail (E);
      end if;
      K := Pi * N;
      return Value ((M2 * Lambda) / (K * W));
   end Divergence_Half_Angle_M2;
   function Gouy_Phase_Hermite_Gauss
     (ZR, Z : Real; M, N : Interfaces.Unsigned_32) return Scalar_Results.Result
   is
      Phase : constant Scalar_Results.Result := Gouy_Phase (ZR, Z);
   begin
      if not Phase.Success then
         return Phase;
      end if;
      return
        Value (Real (Long_Float (M) + Long_Float (N) + 1.0) * Phase.Value);
   end Gouy_Phase_Hermite_Gauss;
   function Gouy_Phase_Laguerre_Gauss
     (ZR, Z : Real; P : Interfaces.Unsigned_32; L : Interfaces.Integer_32)
      return Scalar_Results.Result
   is
      Phase : constant Scalar_Results.Result := Gouy_Phase (ZR, Z);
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
