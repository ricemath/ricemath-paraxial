--  IEEE floating arithmetic is outside SPARK.

package body Ricemath_Paraxial.Gaussian
  with SPARK_Mode => Off
is
   use Types;
   use Math;
   function Scale
     (W, Lambda, N, M2 : Real; Divergence : Boolean)
      return Scalar_Results.Result;
   function Scale
     (W, Lambda, N, M2 : Real; Divergence : Boolean)
      return Scalar_Results.Result
   is
      E : constant Error :=
        Check ("waist_radius", W)
        or Check ("wavelength", Lambda)
        or Check ("index", N)
        or Check ("m2", M2, False)
        or (if M2 < One
            then Invalid ("m2", "must be at least 1")
            else None (""));
      K : Real;
   begin
      if E.Reason_Length > 0 then
         return Scalar_Results.Fail (E);
      end if;
      K := Pi * N;
      return
        Value
          (if Divergence
           then (M2 * Lambda) / (K * W)
           else ((K * W) * (W / Lambda)) / M2);
   end Scale;
   function Rayleigh_Range (W, Lambda, N : Real) return Scalar_Results.Result
   is (Scale (W, Lambda, N, One, False));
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
   function Divergence_Half_Angle
     (W, Lambda, N : Real) return Scalar_Results.Result
   is (Scale (W, Lambda, N, One, True));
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
   is (Scale (W, Lambda, N, M2, False));
   function Divergence_Half_Angle_M2
     (W, Lambda, N, M2 : Real) return Scalar_Results.Result
   is (Scale (W, Lambda, N, M2, True));
end Ricemath_Paraxial.Gaussian;
