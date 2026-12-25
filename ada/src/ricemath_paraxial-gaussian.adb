with Ricemath_Paraxial.Dual;
--  IEEE floating arithmetic is outside SPARK.

package body Ricemath_Paraxial.Gaussian
  with SPARK_Mode => Off
is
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

   --  Uncertain overloads. The value is the plain result, so the bits agree.
   function Plain (R : Scalar_Results.Result) return Real;
   function Plain (R : Scalar_Results.Result) return Real is
   begin
      if not R.Success then
         U.Raise_Error (R.Failure);
      end if;
      return R.Value;
   end Plain;

   function Beam_Radius
     (W, ZR, Z : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Output
   is
      In_3  : constant U.Measured_Array := [W, ZR, Z];
      Names : constant String := "waist_radius,rayleigh_range,z";
      V     : Real;
   begin
      U.Check_Inputs (In_3, Names, Corr);
      V := Plain (Beam_Radius (W.Value, ZR.Value, Z.Value));
      declare
         T : constant Real := Z.Value / ZR.Value;
         Q : constant Real := Hypot (One, T);
      begin
         return
           U.Make
             (V,
              [V / W.Value,
               -W.Value * T * T / (ZR.Value * Q),
               W.Value * T / (ZR.Value * Q)],
              In_3,
              Corr,
              U.Limit_Note (In_3, Names, "ppn"));
      end;
   end Beam_Radius;

   function Gouy_Gradient (ZR, Z, K : Real) return U.Real_Array;
   function Gouy_Gradient (ZR, Z, K : Real) return U.Real_Array is
      H2 : constant Real := Z * Z + ZR * ZR;
   begin
      return [-K * Z / H2, K * ZR / H2];
   end Gouy_Gradient;

   function Gouy_Phase
     (ZR, Z : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Output
   is
      In_2  : constant U.Measured_Array := [ZR, Z];
      Names : constant String := "rayleigh_range,z";
   begin
      U.Check_Inputs (In_2, Names, Corr);
      return
        U.Make
          (Plain (Gouy_Phase (ZR.Value, Z.Value)),
           Gouy_Gradient (ZR.Value, Z.Value, One),
           In_2,
           Corr,
           U.Limit_Note (In_2, Names, "pn"));
   end Gouy_Phase;

   function Gouy_Phase_Hermite_Gauss
     (ZR, Z : U.Measured;
      M, N  : Interfaces.Unsigned_32;
      Corr  : U.Correlation := U.No_Correlation) return U.Output
   is
      In_2  : constant U.Measured_Array := [ZR, Z];
      Names : constant String := "rayleigh_range,z";
      K     : constant Real := Real (Long_Float (M) + Long_Float (N) + 1.0);
   begin
      U.Check_Inputs (In_2, Names, Corr);
      return
        U.Make
          (Plain (Gouy_Phase_Hermite_Gauss (ZR.Value, Z.Value, M, N)),
           Gouy_Gradient (ZR.Value, Z.Value, K),
           In_2,
           Corr,
           U.Limit_Note (In_2, Names, "pn"));
   end Gouy_Phase_Hermite_Gauss;

   function Gouy_Phase_Laguerre_Gauss
     (ZR, Z : U.Measured;
      P     : Interfaces.Unsigned_32;
      L     : Interfaces.Integer_32;
      Corr  : U.Correlation := U.No_Correlation) return U.Output
   is
      In_2  : constant U.Measured_Array := [ZR, Z];
      Names : constant String := "rayleigh_range,z";
      K     : constant Real :=
        Real (2.0 * Long_Float (P) + abs Long_Float (L) + 1.0);
   begin
      U.Check_Inputs (In_2, Names, Corr);
      return
        U.Make
          (Plain (Gouy_Phase_Laguerre_Gauss (ZR.Value, Z.Value, P, L)),
           Gouy_Gradient (ZR.Value, Z.Value, K),
           In_2,
           Corr,
           U.Limit_Note (In_2, Names, "pn"));
   end Gouy_Phase_Laguerre_Gauss;

   function Divergence_Half_Angle
     (W, Lambda, N : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Output
   is
      In_3  : constant U.Measured_Array := [W, Lambda, N];
      Names : constant String := "waist_radius,wavelength,index";
      V     : Real;
   begin
      U.Check_Inputs (In_3, Names, Corr);
      V := Plain (Divergence_Half_Angle (W.Value, Lambda.Value, N.Value));
      return
        U.Make
          (V,
           [-V / W.Value, V / Lambda.Value, -V / N.Value],
           In_3,
           Corr,
           U.Limit_Note (In_3, Names, "ppp"));
   end Divergence_Half_Angle;

   function Divergence_Half_Angle_M2
     (W, Lambda, N, M2 : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Output
   is
      In_4    : constant U.Measured_Array := [W, Lambda, N, M2];
      Names   : constant String := "waist_radius,wavelength,index,m2";
      Shifted : constant U.Measured_Array :=
        [W, Lambda, N, (M2.Value - One, M2.Std_Dev)];
      V       : Real;
   begin
      U.Check_Inputs (In_4, Names, Corr);
      V :=
        Plain
          (Divergence_Half_Angle_M2
             (W.Value, Lambda.Value, N.Value, M2.Value));
      --  The limit of m2 is 1, so the note tests m2 - 1.
      return
        U.Make
          (V,
           [-V / W.Value, V / Lambda.Value, -V / N.Value, V / M2.Value],
           In_4,
           Corr,
           U.Limit_Note (Shifted, Names, "pppp"));
   end Divergence_Half_Angle_M2;

   function Rayleigh_Range
     (W, Lambda, N : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Output
   is
      In_3  : constant U.Measured_Array := [W, Lambda, N];
      Names : constant String := "waist_radius,wavelength,index";
      V     : Real;
   begin
      U.Check_Inputs (In_3, Names, Corr);
      V := Plain (Rayleigh_Range (W.Value, Lambda.Value, N.Value));
      return
        U.Make
          (V,
           [Two * V / W.Value, -V / Lambda.Value, V / N.Value],
           In_3,
           Corr,
           U.Limit_Note (In_3, Names, "ppp"));
   end Rayleigh_Range;

   function Wavefront_Curvature
     (ZR, Z : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Output
   is
      In_2  : constant U.Measured_Array := [ZR, Z];
      Names : constant String := "rayleigh_range,z";
      V     : Real;
      H2    : constant Real := Z.Value * Z.Value + ZR.Value * ZR.Value;
   begin
      U.Check_Inputs (In_2, Names, Corr);
      V := Plain (Wavefront_Curvature (ZR.Value, Z.Value));
      return
        U.Make
          (V,
           [-Two * Z.Value * ZR.Value / (H2 * H2),
            (ZR.Value * ZR.Value - Z.Value * Z.Value) / (H2 * H2)],
           In_2,
           Corr,
           U.Limit_Note (In_2, Names, "pn"));
   end Wavefront_Curvature;

   function Rayleigh_Range_M2
     (W, Lambda, N, M2 : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Output
   is
      In_4    : constant U.Measured_Array := [W, Lambda, N, M2];
      Names   : constant String := "waist_radius,wavelength,index,m2";
      Shifted : constant U.Measured_Array :=
        [W, Lambda, N, (M2.Value - One, M2.Std_Dev)];
      V       : Real;
   begin
      U.Check_Inputs (In_4, Names, Corr);
      V :=
        Plain (Rayleigh_Range_M2 (W.Value, Lambda.Value, N.Value, M2.Value));
      return
        U.Make
          (V,
           [Two * V / W.Value, -V / Lambda.Value, V / N.Value, -V / M2.Value],
           In_4,
           Corr,
           U.Limit_Note (Shifted, Names, "pppp"));
   end Rayleigh_Range_M2;

   package D4 is new Ricemath_Paraxial.Dual (Real, Types, 4);

   function Waist_From_Beam
     (W, C, Lambda, N : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return Waist_Output
   is
      use D4;
      In_4  : constant U.Measured_Array := [W, C, Lambda, N];
      Names : constant String := "beam_radius,curvature,wavelength,index";
   begin
      U.Check_Inputs (In_4, Names, Corr);
      declare
         R   : constant Waist_Results.Result :=
           Waist_From_Beam (W.Value, C.Value, Lambda.Value, N.Value);
         Wd  : constant D4.D := Input (W.Value, 1);
         Cd  : constant D4.D := Input (C.Value, 2);
         Ld  : constant D4.D := Input (Lambda.Value, 3);
         Nd  : constant D4.D := Input (N.Value, 4);
         K   : constant D4.D := Ld / (Constant_Of (Pi) * Nd);
         B   : constant D4.D := K / (Wd * Wd);
         H2  : constant D4.D := Cd * Cd + B * B;
         ZR  : constant D4.D := B / H2;
         Rad : constant D4.D := Sqrt (K * ZR);
         Pos : constant D4.D := -(Cd / H2);
         Note : constant U.Note_Value := U.Limit_Note (In_4, Names, "pnpp");
      begin
         if not R.Success then
            U.Raise_Error (R.Failure);
         end if;
         declare
            RO : constant U.Output :=
              U.Field
                (R.Value.Radius, U.Real_Array (Rad.G), In_4, Corr, Note);
            PO : constant U.Output :=
              U.Field
                (R.Value.Position, U.Real_Array (Pos.G), In_4, Corr, Note);
            use type U.Note_Kind;
         begin
            U.Check_Any
              (RO.Note.Kind = U.Unavailable
               and then PO.Note.Kind = U.Unavailable,
               PO);
            return (4, RO, PO);
         end;
      end;
   end Waist_From_Beam;
end Ricemath_Paraxial.Gaussian;
