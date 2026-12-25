with Ada.Numerics.Long_Elementary_Functions;

--  IEEE floating arithmetic is outside SPARK.

package body Ricemath_Paraxial.Modes
  with SPARK_Mode => Off
is
   use Types;
   use Math;
   package F renames Ada.Numerics.Long_Elementary_Functions;
   use type Interfaces.Unsigned_32;
   use type Interfaces.Integer_32;
   subtype LF is Long_Float;
   Pi_L : constant LF := 3.141592653589793;

   type Beam is record
      W, Curv, Psi, K : LF;
   end record;

   function Hyp (X, Y : LF) return LF;
   function Hyp (X, Y : LF) return LF is
      A          : constant LF := abs X;
      B          : constant LF := abs Y;
      Big, Small : LF;
   begin
      if A >= B then
         Big := A;
         Small := B;
      else
         Big := B;
         Small := A;
      end if;
      if Big = 0.0 then
         return 0.0;
      end if;
      return Big * F.Sqrt (1.0 + (Small / Big) * (Small / Big));
   end Hyp;

   function Fits (V : LF) return Boolean
   is (V >= -LF (Max) and then V <= LF (Max));

   function Make_Beam (W0, Wavelength, N, Z : LF; B : out Beam) return Error;
   function Make_Beam (W0, Wavelength, N, Z : LF; B : out Beam) return Error is
      ZR : constant LF := Pi_L * N * W0 * (W0 / Wavelength);
      H  : LF;
   begin
      B := (0.0, 0.0, 0.0, 0.0);
      if not (ZR > 0.0 and then ZR <= LF'Last) then
         return None ("the Rayleigh range is not a finite positive value");
      end if;
      H := Hyp (Z, ZR);
      B :=
        (W    => W0 * Hyp (1.0, Z / ZR),
         Curv => (Z / H) / H,
         Psi  => F.Arctan (Z, ZR),
         K    => 2.0 * Pi_L * N / Wavelength);
      return None ("");
   end Make_Beam;

   function Check_Order
     (Name : String; Order : Interfaces.Unsigned_32) return Error
   is (if Order > Max_Order
       then Invalid (Name, "must not be greater than MAX_ORDER (10000)")
       else None (""));

   --  (2/pi)^(1/4) / sqrt(2^j j!) H_j(s) exp(-s^2/2), last of j = 0..Order.
   function Hermite_Normalised
     (Order : Interfaces.Unsigned_32; S : LF) return LF;
   function Hermite_Normalised
     (Order : Interfaces.Unsigned_32; S : LF) return LF
   is
      F0 : LF := (2.0 / Pi_L)**0.25 * F.Exp (-0.5 * S * S);
      F1 : LF;
      Nx : LF;
      JF : LF;
   begin
      if Order = 0 then
         return F0;
      end if;
      F1 := F.Sqrt (2.0) * S * F0;
      for J in 1 .. Order - 1 loop
         JF := LF (J);
         Nx :=
           F.Sqrt (2.0 / (JF + 1.0)) * S * F1 - F.Sqrt (JF / (JF + 1.0)) * F0;
         F0 := F1;
         F1 := Nx;
      end loop;
      return F1;
   end Hermite_Normalised;

   --  sqrt(p!/(p+a)!) t^(a/2) exp(-t/2) L_p^a(t).
   function Laguerre_Normalised
     (P, A : Interfaces.Unsigned_32; T : LF) return LF;
   function Laguerre_Normalised
     (P, A : Interfaces.Unsigned_32; T : LF) return LF
   is
      G0 : LF := 0.0;
      G1 : LF;
      AF : constant LF := LF (A);
      E  : LF;
      NF : LF;
      Nx : LF;
   begin
      if A = 0 then
         G0 := F.Exp (-0.5 * T);
      elsif T > 0.0 then
         E := -0.5 * T;
         for K in 1 .. A loop
            E := E + 0.5 * F.Log (T / LF (K));
         end loop;
         G0 := F.Exp (E);
      end if;
      if P = 0 then
         return G0;
      end if;
      G1 := (1.0 + AF - T) * G0 / F.Sqrt (1.0 + AF);
      for N in 1 .. P - 1 loop
         NF := LF (N);
         Nx :=
           ((2.0 * NF + 1.0 + AF - T) * G1 - F.Sqrt (NF * (NF + AF)) * G0)
           / F.Sqrt ((NF + 1.0) * (NF + 1.0 + AF));
         G0 := G1;
         G1 := Nx;
      end loop;
      return G1;
   end Laguerre_Normalised;

   function To_Complex (Mag, Phase : LF) return Complex_Results.Result;
   function To_Complex (Mag, Phase : LF) return Complex_Results.Result is
      Re : constant LF := Mag * F.Cos (Phase);
      Im : constant LF := Mag * F.Sin (Phase);
   begin
      if Fits (Re) and then Fits (Im) then
         return (True, No_Value, 0, 0, (Real (Re), Real (Im)));
      end if;
      return
        Complex_Results.Fail
          (None ("the result is not a finite value of the type"));
   end To_Complex;

   function To_Square (Mag : LF) return Scalar_Results.Result;
   function To_Square (Mag : LF) return Scalar_Results.Result is
      V : constant LF := Mag * Mag;
   begin
      if Fits (V) then
         return Value (Real (V));
      end if;
      return
        Scalar_Results.Fail
          (None ("the result is not a finite value of the type"));
   end To_Square;

   function Check_Beam (W, Lambda, N : Real) return Error
   is (Check ("waist_radius", W)
       or Check ("wavelength", Lambda)
       or Check ("index", N));

   --  Magnitude and phase of the Hermite-Gauss field, or an error.
   procedure HG_Parts
     (L, M                                     : Interfaces.Unsigned_32;
      X, Y, Z, Waist_Radius, Wavelength, Index : Real;
      Mag, Phase                               : out LF;
      E                                        : out Error);
   procedure HG_Parts
     (L, M                                     : Interfaces.Unsigned_32;
      X, Y, Z, Waist_Radius, Wavelength, Index : Real;
      Mag, Phase                               : out LF;
      E                                        : out Error)
   is
      B      : Beam;
      S      : LF;
      XF, YF : LF;
   begin
      Mag := 0.0;
      Phase := 0.0;
      E :=
        Check_Order ("l", L)
        or Check_Order ("m", M)
        or Check ("x", X, False)
        or Check ("y", Y, False)
        or Check ("z", Z, False)
        or Check_Beam (Waist_Radius, Wavelength, Index);
      if E.Reason_Length > 0 then
         return;
      end if;
      E :=
        Make_Beam (LF (Waist_Radius), LF (Wavelength), LF (Index), LF (Z), B);
      if E.Reason_Length > 0 then
         return;
      end if;
      XF := LF (X);
      YF := LF (Y);
      S := F.Sqrt (2.0) / B.W;
      Mag :=
        Hermite_Normalised (L, S * XF) * Hermite_Normalised (M, S * YF) / B.W;
      Phase :=
        -0.5 * B.K * (XF * XF + YF * YF) * B.Curv
        + (LF (L) + LF (M) + 1.0) * B.Psi;
   end HG_Parts;

   function Hermite_Gauss_Amplitude
     (L, M                                     : Interfaces.Unsigned_32;
      X, Y, Z, Waist_Radius, Wavelength, Index : Real)
      return Complex_Results.Result
   is
      Mag, Phase : LF;
      E          : Error;
   begin
      HG_Parts (L, M, X, Y, Z, Waist_Radius, Wavelength, Index, Mag, Phase, E);
      if E.Reason_Length > 0 then
         return Complex_Results.Fail (E);
      end if;
      return To_Complex (Mag, Phase);
   end Hermite_Gauss_Amplitude;

   function Hermite_Gauss_Intensity
     (L, M                                     : Interfaces.Unsigned_32;
      X, Y, Z, Waist_Radius, Wavelength, Index : Real)
      return Scalar_Results.Result
   is
      Mag, Phase : LF;
      E          : Error;
   begin
      HG_Parts (L, M, X, Y, Z, Waist_Radius, Wavelength, Index, Mag, Phase, E);
      if E.Reason_Length > 0 then
         return Scalar_Results.Fail (E);
      end if;
      return To_Square (Mag);
   end Hermite_Gauss_Intensity;

   procedure LG_Parts
     (P                                          : Interfaces.Unsigned_32;
      L                                          : Interfaces.Integer_32;
      R, Phi, Z, Waist_Radius, Wavelength, Index : Real;
      Mag, Phase                                 : out LF;
      E                                          : out Error);
   procedure LG_Parts
     (P                                          : Interfaces.Unsigned_32;
      L                                          : Interfaces.Integer_32;
      R, Phi, Z, Waist_Radius, Wavelength, Index : Real;
      Mag, Phase                                 : out LF;
      E                                          : out Error)
   is
      A  : constant Interfaces.Unsigned_32 :=
        Interfaces.Unsigned_32 (abs Long_Long_Integer (L));
      B  : Beam;
      RF : LF;
      T  : LF;
   begin
      Mag := 0.0;
      Phase := 0.0;
      E :=
        Check_Order ("p", P)
        or Check_Order ("l", A)
        or Check ("r", R, False)
        or (if R < Zero
            then Invalid ("r", "must not be less than 0")
            else None (""))
        or Check ("phi", Phi, False)
        or Check ("z", Z, False)
        or Check_Beam (Waist_Radius, Wavelength, Index);
      if E.Reason_Length > 0 then
         return;
      end if;
      E :=
        Make_Beam (LF (Waist_Radius), LF (Wavelength), LF (Index), LF (Z), B);
      if E.Reason_Length > 0 then
         return;
      end if;
      RF := LF (R);
      T := 2.0 * (RF / B.W) * (RF / B.W);
      Mag := F.Sqrt (2.0 / Pi_L) / B.W * Laguerre_Normalised (P, A, T);
      Phase :=
        -0.5 * B.K * RF * RF * B.Curv
        - LF (L) * LF (Phi)
        + (2.0 * LF (P) + LF (A) + 1.0) * B.Psi;
   end LG_Parts;

   function Laguerre_Gauss_Amplitude
     (P                                          : Interfaces.Unsigned_32;
      L                                          : Interfaces.Integer_32;
      R, Phi, Z, Waist_Radius, Wavelength, Index : Real)
      return Complex_Results.Result
   is
      Mag, Phase : LF;
      E          : Error;
   begin
      LG_Parts
        (P, L, R, Phi, Z, Waist_Radius, Wavelength, Index, Mag, Phase, E);
      if E.Reason_Length > 0 then
         return Complex_Results.Fail (E);
      end if;
      return To_Complex (Mag, Phase);
   end Laguerre_Gauss_Amplitude;

   function Laguerre_Gauss_Intensity
     (P                                          : Interfaces.Unsigned_32;
      L                                          : Interfaces.Integer_32;
      R, Phi, Z, Waist_Radius, Wavelength, Index : Real)
      return Scalar_Results.Result
   is
      Mag, Phase : LF;
      E          : Error;
   begin
      LG_Parts
        (P, L, R, Phi, Z, Waist_Radius, Wavelength, Index, Mag, Phase, E);
      if E.Reason_Length > 0 then
         return Scalar_Results.Fail (E);
      end if;
      return To_Square (Mag);
   end Laguerre_Gauss_Intensity;

   function Elliptical_Gauss_Amplitude
     (X, Y, Z, Waist_X, Waist_Y, Z0_X, Z0_Y, Wavelength, Index : Real)
      return Complex_Results.Result
   is
      E                  : Error :=
        Check ("x", X, False)
        or Check ("y", Y, False)
        or Check ("z", Z, False)
        or Check ("waist_x", Waist_X)
        or Check ("waist_y", Waist_Y)
        or Check ("z0_x", Z0_X, False)
        or Check ("z0_y", Z0_Y, False)
        or Check ("wavelength", Wavelength)
        or Check ("index", Index);
      BX, BY             : Beam;
      XF, YF, Mag, Phase : LF;
   begin
      if E.Reason_Length > 0 then
         return Complex_Results.Fail (E);
      end if;
      E :=
        Make_Beam
          (LF (Waist_X), LF (Wavelength), LF (Index), LF (Z) - LF (Z0_X), BX);
      if E.Reason_Length = 0 then
         E :=
           Make_Beam
             (LF (Waist_Y),
              LF (Wavelength),
              LF (Index),
              LF (Z) - LF (Z0_Y),
              BY);
      end if;
      if E.Reason_Length > 0 then
         return Complex_Results.Fail (E);
      end if;
      XF := LF (X);
      YF := LF (Y);
      Mag :=
        F.Sqrt (2.0 / Pi_L)
        / F.Sqrt (BX.W * BY.W)
        * F.Exp (-(XF / BX.W) * (XF / BX.W) - (YF / BY.W) * (YF / BY.W));
      Phase :=
        -0.5 * BX.K * XF * XF * BX.Curv
        - 0.5 * BY.K * YF * YF * BY.Curv
        + (BX.Psi + BY.Psi) / 2.0;
      return To_Complex (Mag, Phase);
   end Elliptical_Gauss_Amplitude;
end Ricemath_Paraxial.Modes;
