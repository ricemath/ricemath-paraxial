with Ricemath_Paraxial.Real_Math;
--  IEEE floating arithmetic is outside SPARK.

package body Ricemath_Paraxial.Cavity
  with SPARK_Mode => Off
is
   use Types;
   package Math is new Real_Math (Real, Types);
   use Math;
   Nonfinite : constant Error :=
     None ("a field of the result is not a finite value of the type");
   function Value (V : Real) return Scalar_Results.Result
   is (if Is_Finite (V)
       then (True, No_Value, 0, 0, V)
       else
         Scalar_Results.Fail
           (None ("the result is not a finite value of the type")));
   type Terms is record
      U1, G1, G2, P, Q, Den : Real;
      Confocal              : Boolean;
   end record;
   package Term_Results is new Result_Types (Terms);
   function Factors (L, C1, C2, Lambda : Real) return Term_Results.Result;
   function Factors (L, C1, C2, Lambda : Real) return Term_Results.Result is
      E                               : constant Error :=
        Check ("length", L)
        or Check ("curvature_1", C1, False)
        or Check ("curvature_2", C2, False)
        or Check ("wavelength", Lambda);
      U1, U2, G1, G2, P, S, M, Q, Den : Real;
      Confocal                        : Boolean;
   begin
      if E.Reason_Length > 0 then
         return Term_Results.Fail (E);
      end if;
      U1 := L * C1;
      U2 := L * C2;
      G1 := One - U1;
      G2 := One - U2;
      P := G1 * G2;
      S := U1 + U2;
      M := U1 * U2;
      Q := S - M;
      Den := S - (M + M);
      Confocal := abs G1 <= Zero and abs G2 <= Zero;
      if not (Confocal or (P > Zero and Q > Zero)) then
         return Term_Results.Fail (None ("the cavity is not stable"));
      end if;
      return (True, No_Value, 0, 0, (U1, G1, G2, P, Q, Den, Confocal));
   end Factors;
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
      R                : constant Term_Results.Result :=
        Factors (Length, Curvature_1, Curvature_2, Wavelength);
      Radius, Position : Real;
   begin
      if not R.Success then
         return Waist_Results.Fail (R.Failure);
      end if;
      declare
         T : constant Terms := R.Value;
      begin
         if T.Confocal then
            Radius := Sqrt (((Wavelength * Length) / Pi) * Half);
            Position := Length * Half;
         else
            Radius :=
              Sqrt
                (((Wavelength * Length) / Pi)
                 * ((Sqrt (T.P) * Sqrt (T.Q)) / abs T.Den));
            Position := (Length * (T.G2 * T.U1)) / T.Den;
         end if;
      end;
      if not (Is_Finite (Radius) and Is_Finite (Position)) then
         return Waist_Results.Fail (Nonfinite);
      end if;
      return (True, No_Value, 0, 0, (Radius, Position));
   end Cavity_Waist;
   function Mirror_Spot_Radii
     (Length, Curvature_1, Curvature_2, Wavelength : Real)
      return Spot_Results.Result
   is
      R                : constant Term_Results.Result :=
        Factors (Length, Curvature_1, Curvature_2, Wavelength);
      K, First, Second : Real;
   begin
      if not R.Success then
         return Spot_Results.Fail (R.Failure);
      end if;
      K := (Wavelength * Length) / Pi;
      declare
         T : constant Terms := R.Value;
      begin
         if T.Confocal then
            First := Sqrt (K);
            Second := First;
         else
            First := Sqrt (K * Sqrt (T.G2 / (T.G1 * T.Q)));
            Second := Sqrt (K * Sqrt (T.G1 / (T.G2 * T.Q)));
         end if;
      end;
      if not (Is_Finite (First) and Is_Finite (Second)) then
         return Spot_Results.Fail (Nonfinite);
      end if;
      return (True, No_Value, 0, 0, (First, Second));
   end Mirror_Spot_Radii;
   function Gouy_Phase_One_Pass
     (Length, Curvature_1, Curvature_2 : Real) return Scalar_Results.Result
   is
      R    : constant Term_Results.Result :=
        Factors (Length, Curvature_1, Curvature_2, One);
      Root : Real;
   begin
      if not R.Success then
         return Scalar_Results.Fail (R.Failure);
      end if;
      Root := Sqrt (R.Value.P);
      if R.Value.G1 < Zero then
         Root := -Root;
      end if;
      return Value (Atan2 (Sqrt (R.Value.Q), Root));
   end Gouy_Phase_One_Pass;
   function Round_Trip_Stability (M : Ray_Matrix) return Scalar_Results.Result
   is
      E     : constant Error := Check_Matrix (M);
      Trace : Real;
   begin
      if E.Reason_Length > 0 then
         return Scalar_Results.Fail (E);
      end if;
      Trace := M.A * Half + M.D * Half;
      if abs Trace >= One or abs M.B <= Zero then
         return
           Scalar_Results.Fail
             (None ("the round-trip matrix has no stable mode"));
      end if;
      return (True, No_Value, 0, 0, Trace);
   end Round_Trip_Stability;
   function Round_Trip_Q (M : Ray_Matrix) return Complex_Results.Result is
      T                  : constant Scalar_Results.Result :=
        Round_Trip_Stability (M);
      S, H, Norm, Re, Im : Real;
   begin
      if not T.Success then
         return Complex_Results.Fail (T.Failure);
      end if;
      S := Sqrt ((One - T.Value) * (One + T.Value));
      H := M.D * Half - M.A * Half;
      Norm := Hypot (H, S);
      Re := (M.B / Norm) * (H / Norm);
      Im := (abs M.B / Norm) * (S / Norm);
      if not (Is_Finite (Re) and Is_Finite (Im)) then
         return Complex_Results.Fail (Nonfinite);
      end if;
      if Im <= Zero then
         return
           Complex_Results.Fail
             (None ("the mode has no representable positive imaginary part"));
      end if;
      return (True, No_Value, 0, 0, (Re, Im));
   end Round_Trip_Q;
   function Round_Trip_Gouy (M : Ray_Matrix) return Scalar_Results.Result is
      T     : constant Scalar_Results.Result := Round_Trip_Stability (M);
      Phase : Real;
   begin
      if not T.Success then
         return T;
      end if;
      Phase := Atan2 (Sqrt ((One - T.Value) * (One + T.Value)), T.Value);
      return
        (True,
         No_Value,
         0,
         0,
         (if M.B > Zero then Phase else Two * Pi - Phase));
   end Round_Trip_Gouy;
end Ricemath_Paraxial.Cavity;
