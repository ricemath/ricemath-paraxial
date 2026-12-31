with Ricemath_Paraxial.Dual;

package body Ricemath_Paraxial.Cavity
  with SPARK_Mode => Off
is
   use Types;
   use type U.Note_Kind;
   package Dl is new Ricemath_Paraxial.Dual (Real, Types, 4);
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
         if not (Is_Finite (S1) and then Is_Finite (S2)) then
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
         if not (Is_Finite (Re) and then Is_Finite (Im)) then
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
     (Length, Curvature : U.Measured; Corr : U.Correlation := U.No_Correlation)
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

   Direction : constant String :=
     "the slope depends on the direction at the confocal point";

   --  The shared terms of a cavity as derivative numbers (4 inputs).
   type Geo is record
      L, G1, G2, P, Q, Den, U1 : Dl.D;
      Confocal, Trap           : Boolean;
      Std                      : Dl.Grad;
   end record;

   function Make_Geo (X : U.Measured_Array) return Geo;
   function Make_Geo (X : U.Measured_Array) return Geo is
      use Dl;
      Std    : Dl.Grad := [others => 0.0];
      One    : constant Dl.D := Constant_Of (Types.One);
      F      : constant Natural := X'First - 1;
      L      : constant Dl.D := Input (X (F + 1).Value, 1);
      C1     : constant Dl.D := Input (X (F + 2).Value, 2);
      C2     : constant Dl.D := Input (X (F + 3).Value, 3);
      U1     : constant Dl.D := L * C1;
      U2     : constant Dl.D := L * C2;
      G1     : constant Dl.D := One - U1;
      G2     : constant Dl.D := One - U2;
      S      : constant Dl.D := U1 + U2;
      M      : constant Dl.D := U1 * U2;
      Conf   : constant Boolean := G1.V = Zero and then G2.V = Zero;
      S1, S2 : Real;
      Trap   : Boolean;
   begin
      for I in X'Range loop
         Std (I - F) := X (I).Std_Dev;
      end loop;
      S1 := Sigma (G1, Std);
      S2 := Sigma (G2, Std);
      Trap :=
        (if Conf
         then S1 > Zero or else S2 > Zero
         else
           S1 > Zero
           and then S2 > Zero
           and then abs G1.V <= Two * S1
           and then abs G2.V <= Two * S2);
      return (L, G1, G2, G1 * G2, S - M, S - (M + M), U1, Conf, Trap, Std);
   end Make_Geo;

   --  The near_limit note: a positive input, else the stability edge.
   function Cavity_Note
     (X : U.Measured_Array; G : Geo; Mask : String) return U.Note_Value;
   function Cavity_Note
     (X : U.Measured_Array; G : Geo; Mask : String) return U.Note_Value
   is
      Names : constant String := "length,curvature_1,curvature_2,wavelength";
      Base  : constant U.Note_Value := U.Limit_Note (X, Names, Mask);
      SP    : constant Real := Dl.Sigma (G.P, G.Std);
      SQ    : constant Real := Dl.Sigma (G.Q, G.Std);
   begin
      if Base.Kind = U.Clear
        and then not G.Confocal
        and then (G.P.V - Two * SP <= Zero or else G.Q.V - Two * SQ <= Zero)
      then
         return U.Near_Limit_Note ("length");
      end if;
      return Base;
   end Cavity_Note;

   function Gouy_Phase_One_Pass
     (Length, Curvature_1, Curvature_2 : U.Measured;
      Corr                             : U.Correlation := U.No_Correlation)
      return U.Output
   is
      In_3  : constant U.Measured_Array := [Length, Curvature_1, Curvature_2];
      Names : constant String := "length,curvature_1,curvature_2";
      In_4  : constant U.Measured_Array :=
        [Length, Curvature_1, Curvature_2, (One, Zero)];
   begin
      U.Check_Inputs (In_3, Names, Corr);
      declare
         V      : constant Real :=
           Plain
             (Gouy_Phase_One_Pass
                (Length.Value, Curvature_1.Value, Curvature_2.Value));
         G      : constant Geo := Make_Geo (In_4);
         Root   : constant Dl.D := Dl.Sqrt (G.P);
         Signed : constant Dl.D :=
           (if G.G1.V < Zero then Dl."-" (Root) else Root);
         Theta  : constant Dl.D :=
           (if G.Confocal
            then Dl.Constant_Of (Half * Pi)
            else Dl.Atan2 (Dl.Sqrt (G.Q), Signed));
      begin
         if G.Trap then
            U.Raise_Error (None (Direction));
         end if;
         return
           U.Make
             (V,
              U.Real_Array (Theta.G (1 .. 3)),
              In_3,
              Corr,
              Cavity_Note (In_4, G, "pnnn"));
      end;
   end Gouy_Phase_One_Pass;

   --  One output of a cavity form: unavailable near the confocal point.
   function Field
     (V : Real; D : Dl.D; G : Geo; X : U.Measured_Array; Corr : U.Correlation)
      return U.Output;
   function Field
     (V : Real; D : Dl.D; G : Geo; X : U.Measured_Array; Corr : U.Correlation)
      return U.Output is
   begin
      if G.Trap then
         return U.Unavailable_Output (4, Direction);
      end if;
      return
        U.Make (V, U.Real_Array (D.G), X, Corr, Cavity_Note (X, G, "pnnp"));
   end Field;

   Names_4 : constant String := "length,curvature_1,curvature_2,wavelength";

   function Cavity_Waist
     (Length, Curvature_1, Curvature_2, Wavelength : U.Measured;
      Corr                                         : U.Correlation :=
        U.No_Correlation) return Waist_Outputs
   is
      In_4 : constant U.Measured_Array :=
        [Length, Curvature_1, Curvature_2, Wavelength];
   begin
      U.Check_Inputs (In_4, Names_4, Corr);
      declare
         use Dl;
         W : constant Waist_Results.Result :=
           Cavity_Waist
             (Length.Value,
              Curvature_1.Value,
              Curvature_2.Value,
              Wavelength.Value);
         G : constant Geo := Make_Geo (In_4);
         K : constant Dl.D :=
           (Input (Wavelength.Value, 4) * G.L) / Constant_Of (Pi);
         R : constant Dl.D :=
           (if G.Confocal
            then Sqrt (Half * K)
            else Sqrt (K * ((Sqrt (G.P) * Sqrt (G.Q)) / Abs_Of (G.Den))));
         P : constant Dl.D :=
           (if G.Confocal then Half * G.L else (G.L * (G.G2 * G.U1)) / G.Den);
      begin
         if not W.Success then
            U.Raise_Error (W.Failure);
         end if;
         return
           (4,
            Field (W.Value.Radius, R, G, In_4, Corr),
            Field (W.Value.Position, P, G, In_4, Corr));
      end;
   end Cavity_Waist;

   function Mirror_Spot_Radii
     (Length, Curvature_1, Curvature_2, Wavelength : U.Measured;
      Corr                                         : U.Correlation :=
        U.No_Correlation) return Spot_Outputs
   is
      In_4 : constant U.Measured_Array :=
        [Length, Curvature_1, Curvature_2, Wavelength];
   begin
      U.Check_Inputs (In_4, Names_4, Corr);
      declare
         use Dl;
         W  : constant Spot_Results.Result :=
           Mirror_Spot_Radii
             (Length.Value,
              Curvature_1.Value,
              Curvature_2.Value,
              Wavelength.Value);
         G  : constant Geo := Make_Geo (In_4);
         K  : constant Dl.D :=
           (Input (Wavelength.Value, 4) * G.L) / Constant_Of (Pi);
         S1 : constant Dl.D :=
           (if G.Confocal
            then Sqrt (K)
            else Sqrt (K * Sqrt (G.G2 / (G.G1 * G.Q))));
         S2 : constant Dl.D :=
           (if G.Confocal
            then Sqrt (K)
            else Sqrt (K * Sqrt (G.G1 / (G.G2 * G.Q))));
      begin
         if not W.Success then
            U.Raise_Error (W.Failure);
         end if;
         return
           (4,
            Field (W.Value.Mirror_1, S1, G, In_4, Corr),
            Field (W.Value.Mirror_2, S2, G, In_4, Corr));
      end;
   end Mirror_Spot_Radii;

   --  The checks that the three round-trip forms share: inputs, the plain
   --  failure, then the pole b = 0. Returns the stability note.
   function Round_Trip_Note
     (M : U.Measured_Matrix; In_4 : U.Measured_Array; Corr : U.Correlation)
      return U.Note_Value;
   function Round_Trip_Note
     (M : U.Measured_Matrix; In_4 : U.Measured_Array; Corr : U.Correlation)
      return U.Note_Value
   is
      T : constant Real := (M.A.Value + M.D.Value) / Two;
   begin
      U.Check_Inputs (In_4, "a,b,c,d", Corr);
      declare
         S : constant Real :=
           U.Make (T, [Half, Zero, Zero, Half], In_4, Corr, (others => <>))
             .Std_Dev;
      begin
         if S > Zero and then abs T + Two * S >= One then
            return U.Near_Limit_Note ("a");
         end if;
         return (others => <>);
      end;
   end Round_Trip_Note;

   procedure Check_B_Pole
     (M : U.Measured_Matrix; In_4 : U.Measured_Array; Corr : U.Correlation);
   procedure Check_B_Pole
     (M : U.Measured_Matrix; In_4 : U.Measured_Array; Corr : U.Correlation) is
   begin
      U.Check_Pole
        ((M.B.Value,
          U.Make
            (M.B.Value, [Zero, One, Zero, Zero], In_4, Corr, (others => <>))
            .Std_Dev),
         "b");
   end Check_B_Pole;

   function Matrix_Of (M : U.Measured_Matrix) return Ray_Matrix
   is ((M.A.Value, M.B.Value, M.C.Value, M.D.Value));

   function Round_Trip_Stability
     (M : U.Measured_Matrix; Corr : U.Correlation := U.No_Correlation)
      return U.Output
   is
      In_4 : constant U.Measured_Array := [M.A, M.B, M.C, M.D];
      Note : constant U.Note_Value := Round_Trip_Note (M, In_4, Corr);
      R    : constant Scalar_Results.Result :=
        Round_Trip_Stability (Matrix_Of (M));
   begin
      if not R.Success then
         U.Raise_Error (R.Failure);
      end if;
      Check_B_Pole (M, In_4, Corr);
      return U.Field (R.Value, [Half, Zero, Zero, Half], In_4, Corr, Note);
   end Round_Trip_Stability;

   function Round_Trip_Gouy
     (M : U.Measured_Matrix; Corr : U.Correlation := U.No_Correlation)
      return U.Output
   is
      In_4 : constant U.Measured_Array := [M.A, M.B, M.C, M.D];
      Note : constant U.Note_Value := Round_Trip_Note (M, In_4, Corr);
      R    : constant Scalar_Results.Result := Round_Trip_Gouy (Matrix_Of (M));
      T    : constant Real := (M.A.Value + M.D.Value) / Two;
   begin
      if not R.Success then
         U.Raise_Error (R.Failure);
      end if;
      Check_B_Pole (M, In_4, Corr);
      declare
         Sq : constant Real := Math.Sqrt ((One - T) * (One + T));
         K  : constant Real :=
           (if M.B.Value > Zero then -Half / Sq else Half / Sq);
      begin
         return U.Field (R.Value, [K, Zero, Zero, K], In_4, Corr, Note);
      end;
   end Round_Trip_Gouy;

   function Round_Trip_Q
     (M : U.Measured_Matrix; Corr : U.Correlation := U.No_Correlation)
      return Complex_Output
   is
      use Dl;
      In_4 : constant U.Measured_Array := [M.A, M.B, M.C, M.D];
      Note : constant U.Note_Value := Round_Trip_Note (M, In_4, Corr);
      R    : constant Complex_Results.Result := Round_Trip_Q (Matrix_Of (M));
   begin
      if not R.Success then
         U.Raise_Error (R.Failure);
      end if;
      Check_B_Pole (M, In_4, Corr);
      declare
         A      : constant Dl.D := Input (M.A.Value, 1);
         B      : constant Dl.D := Input (M.B.Value, 2);
         Dd     : constant Dl.D := Input (M.D.Value, 4);
         Half_D : constant Dl.D := Constant_Of (Half);
         T      : constant Dl.D := (A + Dd) * Half_D;
         Sq     : constant Dl.D := Constant_Of (One) - T * T;
         H      : constant Dl.D := (Dd - A) * Half_D;
         Den    : constant Dl.D := H * H + Sq;
         Sign   : constant Real := (if M.B.Value < Zero then -One else One);
         Re     : constant Dl.D := B * H / Den;
         Im     : constant Dl.D := B * Constant_Of (Sign) * Sqrt (Sq) / Den;
         RO     : constant U.Output :=
           U.Field (R.Value.Re, U.Real_Array (Re.G), In_4, Corr, Note);
         IO     : constant U.Output :=
           U.Field (R.Value.Im, U.Real_Array (Im.G), In_4, Corr, Note);
      begin
         U.Check_Any
           (RO.Note.Kind = U.Unavailable and then IO.Note.Kind = U.Unavailable,
            IO);
         return (4, RO, IO);
      end;
   end Round_Trip_Q;
end Ricemath_Paraxial.Cavity;
