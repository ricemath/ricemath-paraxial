package body Ricemath_Paraxial.Cavity
  with SPARK_Mode => Off
is
   use Types;
   use Math;
   type Terms is record
      U1, G1, G2, P, Q, Den : Real;
      Confocal              : Boolean;
   end record;
   Nonfinite_Text : constant String :=
     "a field of the result is not a finite value of the type";
   Unstable       : constant Error := None ("the cavity is not stable");
   function Cavity_Terms
     (Length, C1, C2 : Real; Stable : out Boolean) return Terms;
   function Cavity_Terms
     (Length, C1, C2 : Real; Stable : out Boolean) return Terms
   is
      U1 : constant Real := Length * C1;
      U2 : constant Real := Length * C2;
      G1 : constant Real := One - U1;
      G2 : constant Real := One - U2;
      P  : constant Real := G1 * G2;
      S  : constant Real := U1 + U2;
      M  : constant Real := U1 * U2;
      Q  : constant Real := S - M;
      C  : constant Boolean := abs G1 <= Zero and then abs G2 <= Zero;
   begin
      Stable := C or else (P > Zero and then Q > Zero);
      return (U1, G1, G2, P, Q, S - (M + M), C);
   end Cavity_Terms;
   function Check_Cavity
     (Length, C1, C2, Wavelength : Real; Use_Wavelength : Boolean) return Error
   is (Check ("length", Length)
       or Check ("curvature_1", C1, False)
       or Check ("curvature_2", C2, False)
       or (if Use_Wavelength
           then Check ("wavelength", Wavelength)
           else None ("")));
   function G_Parameter (Length, Curvature : Real) return Scalar_Results.Result
   is
      E : constant Error :=
        Check ("length", Length) or Check ("curvature", Curvature, False);
   begin
      if E.Reason_Length > 0 then
         return Scalar_Results.Fail (E);
      end if;
      return Value (One - Length * Curvature);
   end G_Parameter;
   function Cavity_Waist
     (Length, Curvature_1, Curvature_2, Wavelength : Real)
      return Waist_Results.Result
   is
      E      : constant Error :=
        Check_Cavity (Length, Curvature_1, Curvature_2, Wavelength, True);
      Stable : Boolean;
   begin
      if E.Reason_Length > 0 then
         return Waist_Results.Fail (E);
      end if;
      declare
         T : constant Terms :=
           Cavity_Terms (Length, Curvature_1, Curvature_2, Stable);
         K : constant Real := (Wavelength * Length) / Pi;
      begin
         if not Stable then
            return Waist_Results.Fail (Unstable);
         end if;
         if T.Confocal then
            return Value (Waist'(Sqrt (K * Half), Length * Half));
         end if;
         return
           Value
             (Waist'
                (Sqrt (K * ((Sqrt (T.P) * Sqrt (T.Q)) / abs T.Den)),
                 (Length * (T.G2 * T.U1)) / T.Den));
      end;
   end Cavity_Waist;
   function Mirror_Spot_Radii
     (Length, Curvature_1, Curvature_2, Wavelength : Real)
      return Spot_Results.Result
   is
      E      : constant Error :=
        Check_Cavity (Length, Curvature_1, Curvature_2, Wavelength, True);
      Stable : Boolean;
   begin
      if E.Reason_Length > 0 then
         return Spot_Results.Fail (E);
      end if;
      declare
         T      : constant Terms :=
           Cavity_Terms (Length, Curvature_1, Curvature_2, Stable);
         K      : constant Real := (Wavelength * Length) / Pi;
         S1, S2 : Real;
      begin
         if not Stable then
            return Spot_Results.Fail (Unstable);
         end if;
         if T.Confocal then
            S1 := Sqrt (K);
            S2 := S1;
         else
            S1 := Sqrt (K * Sqrt (T.G2 / (T.G1 * T.Q)));
            S2 := Sqrt (K * Sqrt (T.G1 / (T.G2 * T.Q)));
         end if;
         if not (Is_Finite (S1) and Is_Finite (S2)) then
            return Spot_Results.Fail (None (Nonfinite_Text));
         end if;
         return (True, No_Value, 0, 0, (S1, S2));
      end;
   end Mirror_Spot_Radii;
   function Gouy_Phase_One_Pass
     (Length, Curvature_1, Curvature_2 : Real) return Scalar_Results.Result
   is
      E      : constant Error :=
        Check_Cavity (Length, Curvature_1, Curvature_2, One, False);
      Stable : Boolean;
   begin
      if E.Reason_Length > 0 then
         return Scalar_Results.Fail (E);
      end if;
      declare
         T    : constant Terms :=
           Cavity_Terms (Length, Curvature_1, Curvature_2, Stable);
         Root : constant Real := Sqrt (T.P);
      begin
         if not Stable then
            return Scalar_Results.Fail (Unstable);
         end if;
         return
           Value (Atan2 (Sqrt (T.Q), (if T.G1 < Zero then -Root else Root)));
      end;
   end Gouy_Phase_One_Pass;
   function Round_Trip_Stability
     (M : Types.Ray_Matrix) return Scalar_Results.Result
   is
      E     : constant Error := Check_Matrix (M);
      Trace : Real;
   begin
      if E.Reason_Length > 0 then
         return Scalar_Results.Fail (E);
      end if;
      Trace := M.A * Half + M.D * Half;
      if abs Trace >= One or else abs M.B <= Zero then
         return
           Scalar_Results.Fail
             (None ("the round-trip matrix has no stable mode"));
      end if;
      return Value (Trace);
   end Round_Trip_Stability;
   function Round_Trip_Q (M : Types.Ray_Matrix) return Complex_Results.Result
   is
      T : constant Scalar_Results.Result := Round_Trip_Stability (M);
   begin
      if not T.Success then
         return Complex_Results.Fail (T.Failure);
      end if;
      declare
         S    : constant Real := Sqrt ((One - T.Value) * (One + T.Value));
         H    : constant Real := M.D * Half - M.A * Half;
         Norm : constant Real := Hypot (H, S);
         Re   : constant Real := (M.B / Norm) * (H / Norm);
         Im   : constant Real := (abs M.B / Norm) * (S / Norm);
      begin
         if not (Is_Finite (Re) and Is_Finite (Im)) then
            return Complex_Results.Fail (None (Nonfinite_Text));
         end if;
         if Im <= Zero then
            return
              Complex_Results.Fail
                (None
                   ("the mode has no representable positive imaginary part"));
         end if;
         return (True, No_Value, 0, 0, (Re, Im));
      end;
   end Round_Trip_Q;
   function Round_Trip_Gouy (M : Types.Ray_Matrix) return Scalar_Results.Result
   is
      T : constant Scalar_Results.Result := Round_Trip_Stability (M);
   begin
      if not T.Success then
         return T;
      end if;
      declare
         Phase : constant Real :=
           Atan2 (Sqrt ((One - T.Value) * (One + T.Value)), T.Value);
      begin
         return Value (if M.B > Zero then Phase else Two * Pi - Phase);
      end;
   end Round_Trip_Gouy;

   --  Uncertain overloads. The value is the plain result, so the bits agree.
   function Plain (R : Scalar_Results.Result) return Real;
   function Plain (R : Scalar_Results.Result) return Real is
   begin
      if not R.Success then
         U.Raise_Error (R.Failure);
      end if;
      return R.Value;
   end Plain;

   function G_Parameter
     (Length, Curvature : U.Measured;
      Corr              : U.Correlation := U.No_Correlation)
      return U.Output
   is
      In_2  : constant U.Measured_Array := [Length, Curvature];
      Names : constant String := "length,curvature";
      V     : Real;
   begin
      U.Check_Inputs (In_2, Names, Corr);
      V := Plain (G_Parameter (Length.Value, Curvature.Value));
      return
        U.Make
          (V,
           [-Curvature.Value, -Length.Value],
           In_2,
           Corr,
           U.Limit_Note (In_2, Names, "pn"));
   end G_Parameter;
end Ricemath_Paraxial.Cavity;
