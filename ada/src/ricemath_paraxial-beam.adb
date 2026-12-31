with Ricemath_Paraxial.Dual;
with Ricemath_Paraxial.Real_Math;

package body Ricemath_Paraxial.Beam
  with SPARK_Mode => Off
is
   use Types;
   use type U.Note_Kind;
   use Complex_Results, Waist_Results, Scalar_Results, Distance_Results;
   package Math is new Real_Math (Real, Types);
   use Math;
   Nonfinite : constant Error :=
     None ("a field of the result is not a finite value of the type");
   function Law (M : Ray_Matrix; Q : Complex) return Complex_Results.Result;
   function Law (M : Ray_Matrix; Q : Complex) return Complex_Results.Result is
      NR             : constant Real := M.A * Q.Re + M.B;
      NI             : constant Real := M.A * Q.Im;
      DR             : constant Real := M.C * Q.Re + M.D;
      DI             : constant Real := M.C * Q.Im;
      R, Den, Re, Im : Real;
   begin
      if abs DR <= Zero and then abs DI <= Zero then
         return Fail (None ("C q + D is zero"));
      end if;
      if abs DR >= abs DI then
         R := DI / DR;
         Den := DR + DI * R;
         Re := (NR + NI * R) / Den;
         Im := (NI - NR * R) / Den;
      else
         R := DR / DI;
         Den := DR * R + DI;
         Re := (NR * R + NI) / Den;
         Im := (NI * R - NR) / Den;
      end if;
      if not (Is_Finite (Re) and then Is_Finite (Im)) then
         return Fail (Nonfinite);
      end if;
      return (True, No_Value, 0, 0, (Re, Im));
   end Law;
   function Transform_Q
     (M : Ray_Matrix; Q : Complex) return Complex_Results.Result
   is
      E : constant Error := Check_Matrix (M);
   begin
      if E.Reason_Length > 0 then
         return Fail (E);
      end if;
      if not (Is_Finite (Q.Re) and then Is_Finite (Q.Im)) then
         return Fail (Invalid ("q", "both parts must be finite"));
      end if;
      if Q.Im <= Zero then
         return
           Fail (Invalid ("q", "the imaginary part must be greater than 0"));
      end if;
      return Law (M, Q);
   end Transform_Q;
   function Waist_After_System
     (M : Ray_Matrix; W : Waist; Wavelength, Index_In, Index_Out : Real)
      return Waist_Results.Result
   is
      ZR, Radius : Real;
      E          : constant Error :=
        Check_Matrix (M)
        or Check_Waist (W)
        or Check ("wavelength", Wavelength)
        or Check ("index_in", Index_In)
        or Check ("index_out", Index_Out);
   begin
      if E.Reason_Length > 0 then
         return Fail (E);
      end if;
      ZR := ((Pi * Index_In) * W.Radius) * (W.Radius / Wavelength);
      declare
         Q : constant Complex_Results.Result := Law (M, (-W.Position, ZR));
      begin
         if not Q.Success then
            return Fail (Q.Failure);
         end if;
         if Q.Value.Im <= Zero then
            return Fail (None ("the output q has no positive imaginary part"));
         end if;
         Radius :=
           Math.Sqrt (Wavelength / (Pi * Index_Out)) * Math.Sqrt (Q.Value.Im);
         if not (Is_Finite (Radius) and then Is_Finite (-Q.Value.Re)) then
            return Fail (Nonfinite);
         end if;
         return (True, No_Value, 0, 0, (Radius, -Q.Value.Re));
      end;
   end Waist_After_System;
   function Mode_Overlap (Q1, Q2 : Complex) return Scalar_Results.Result is
      Difference, Im1, Im2, Scale, X, A, B, Norm, V : Real;
   begin
      if not Is_Finite (Q1.Re)
        or else not Is_Finite (Q1.Im)
        or else Q1.Im <= Zero
      then
         return
           Fail
             (Invalid
                ("q1", "finite parts and positive imaginary part required"));
      end if;
      if not Is_Finite (Q2.Re)
        or else not Is_Finite (Q2.Im)
        or else Q2.Im <= Zero
      then
         return
           Fail
             (Invalid
                ("q2", "finite parts and positive imaginary part required"));
      end if;
      Difference := Q1.Re - Q2.Re;
      Im1 := Q1.Im;
      Im2 := Q2.Im;
      if not Is_Finite (Difference) then
         Difference := Q1.Re * Half - Q2.Re * Half;
         Im1 := Q1.Im * Half;
         Im2 := Q2.Im * Half;
      end if;
      Scale := Maximum (Maximum (abs Difference, Im1), Im2);
      X := Difference / Scale;
      A := Im1 / Scale;
      B := Im2 / Scale;
      Norm := Math.Hypot (X, A + B);
      V := (Two * A / Norm) * (Two * B / Norm);
      if not Is_Finite (V) then
         return Fail (Nonfinite);
      end if;
      return (True, No_Value, 0, 0, Minimum (V, One));
   end Mode_Overlap;
   function Mode_Matching_Distances
     (Waist_In, Waist_Out, Focal_Length, Wavelength, Index : Real)
      return Distance_Results.Result
   is
      F0, X, D1, D2 : Real;
      E             : constant Error :=
        Check ("waist_in", Waist_In)
        or Check ("waist_out", Waist_Out)
        or Check ("focal_length", Focal_Length)
        or Check ("wavelength", Wavelength)
        or Check ("index", Index);
   begin
      if E.Reason_Length > 0 then
         return Fail (E);
      end if;
      F0 := ((Pi * Index) * Waist_In) * (Waist_Out / Wavelength);
      if not Is_Finite (F0) then
         return Fail (Nonfinite);
      end if;
      if Focal_Length < F0 then
         return Fail (None ("focal length is below the matching threshold"));
      end if;
      X :=
        Math.Sqrt (Focal_Length - F0)
        * Math.Sqrt (Focal_Length)
        * Math.Sqrt (One + F0 / Focal_Length);
      D1 := Focal_Length + (Waist_In / Waist_Out) * X;
      D2 := Focal_Length + (Waist_Out / Waist_In) * X;
      if not (Is_Finite (D1) and then Is_Finite (D2)) then
         return Fail (Nonfinite);
      end if;
      return (True, No_Value, 0, 0, (D1, D2));
   end Mode_Matching_Distances;

   package D5 is new Ricemath_Paraxial.Dual (Real, Types, 5);

   function Mode_Overlap
     (Q1_Re, Q1_Im, Q2_Re, Q2_Im : U.Measured;
      Corr                       : U.Correlation := U.No_Correlation)
      return U.Output
   is
      In_4  : constant U.Measured_Array := [Q1_Re, Q1_Im, Q2_Re, Q2_Im];
      Names : constant String := "q1.re,q1.im,q2.re,q2.im";
   begin
      U.Check_Inputs (In_4, Names, Corr);
      declare
         R  : constant Scalar_Results.Result :=
           Mode_Overlap
             ((Q1_Re.Value, Q1_Im.Value), (Q2_Re.Value, Q2_Im.Value));
         DX : constant Real := Q1_Re.Value - Q2_Re.Value;
         SM : constant Real := Q1_Im.Value + Q2_Im.Value;
         Dn : constant Real := DX * DX + SM * SM;
         W  : constant Real := 4.0 * Q1_Im.Value * Q2_Im.Value / Dn;
         K  : constant Real := Two * W / Dn;
      begin
         if not R.Success then
            U.Raise_Error (R.Failure);
         end if;
         return
           U.Make
             (R.Value,
              [-K * DX,
               4.0 * Q2_Im.Value / Dn - K * SM,
               K * DX,
               4.0 * Q1_Im.Value / Dn - K * SM],
              In_4,
              Corr,
              U.Limit_Note (In_4, Names, "npnp"));
      end;
   end Mode_Overlap;

   --  One distance: unavailable when a slope is not finite for an input with
   --  a positive std_dev; near_limit when focal_length - f0 is near 0.
   function Distance_Field
     (V    : Real;
      D    : D5.D;
      Gap  : D5.D;
      X    : U.Measured_Array;
      Corr : U.Correlation) return U.Output;
   function Distance_Field
     (V    : Real;
      D    : D5.D;
      Gap  : D5.D;
      X    : U.Measured_Array;
      Corr : U.Correlation) return U.Output
   is
      Std  : D5.Grad;
      Note : U.Note_Value;
   begin
      for I in Std'Range loop
         Std (I) := X (X'First + I - 1).Std_Dev;
         if Std (I) > Zero and then not Is_Finite (D.G (I)) then
            return U.Unavailable_Output (5, "the derivative is not finite");
         end if;
      end loop;
      Note :=
        U.Limit_Note
          (X, "waist_in,waist_out,focal_length,wavelength,index", "ppppp");
      if Note.Kind = U.Clear and then Gap.V - Two * D5.Sigma (Gap, Std) <= Zero
      then
         Note := U.Near_Limit_Note ("focal_length");
      end if;
      return U.Make (V, U.Real_Array (D.G), X, Corr, Note);
   end Distance_Field;

   function Mode_Matching_Distances
     (Waist_In, Waist_Out, Focal_Length, Wavelength, Index : U.Measured;
      Corr                                                 : U.Correlation :=
        U.No_Correlation) return Distance_Outputs
   is
      In_5  : constant U.Measured_Array :=
        [Waist_In, Waist_Out, Focal_Length, Wavelength, Index];
      Names : constant String :=
        "waist_in,waist_out,focal_length,wavelength,index";
   begin
      U.Check_Inputs (In_5, Names, Corr);
      declare
         use D5;
         R   : constant Distance_Results.Result :=
           Mode_Matching_Distances
             (Waist_In.Value,
              Waist_Out.Value,
              Focal_Length.Value,
              Wavelength.Value,
              Index.Value);
         W1  : constant D5.D := Input (Waist_In.Value, 1);
         W2  : constant D5.D := Input (Waist_Out.Value, 2);
         F   : constant D5.D := Input (Focal_Length.Value, 3);
         Lam : constant D5.D := Input (Wavelength.Value, 4);
         N   : constant D5.D := Input (Index.Value, 5);
         F0  : constant D5.D := ((Constant_Of (Pi) * N) * W1) * (W2 / Lam);
         Gap : constant D5.D := F - F0;
         XX  : constant D5.D :=
           Sqrt (Gap) * Sqrt (F) * Sqrt (Constant_Of (One) + F0 / F);
         D1  : constant D5.D := F + (W1 / W2) * XX;
         D2  : constant D5.D := F + (W2 / W1) * XX;
      begin
         if not R.Success then
            U.Raise_Error (R.Failure);
         end if;
         return
           (5,
            Distance_Field (R.Value.First, D1, Gap, In_5, Corr),
            Distance_Field (R.Value.Second, D2, Gap, In_5, Corr));
      end;
   end Mode_Matching_Distances;

   package D6 is new Ricemath_Paraxial.Dual (Real, Types, 6);
   package D9 is new Ricemath_Paraxial.Dual (Real, Types, 9);

   function Transform_Q
     (M    : U.Measured_Matrix;
      Q_Re : U.Measured;
      Q_Im : U.Measured;
      Corr : U.Correlation := U.No_Correlation) return Complex_Output
   is
      use D6;
      In_6  : constant U.Measured_Array := [M.A, M.B, M.C, M.D, Q_Re, Q_Im];
      Names : constant String := "m.a,m.b,m.c,m.d,q.re,q.im";
      R     : constant Complex_Results.Result :=
        Transform_Q
          ((M.A.Value, M.B.Value, M.C.Value, M.D.Value),
           (Q_Re.Value, Q_Im.Value));
   begin
      U.Check_Inputs (In_6, Names, Corr);
      if not R.Success then
         U.Raise_Error (R.Failure);
      end if;
      declare
         A    : constant D6.D := Input (M.A.Value, 1);
         B    : constant D6.D := Input (M.B.Value, 2);
         C    : constant D6.D := Input (M.C.Value, 3);
         Dd   : constant D6.D := Input (M.D.Value, 4);
         Qr   : constant D6.D := Input (Q_Re.Value, 5);
         Qi   : constant D6.D := Input (Q_Im.Value, 6);
         NR   : constant D6.D := A * Qr + B;
         NI   : constant D6.D := A * Qi;
         DR   : constant D6.D := C * Qr + Dd;
         DI   : constant D6.D := C * Qi;
         Den  : constant D6.D := DR * DR + DI * DI;
         Re   : constant D6.D := (NR * DR + NI * DI) / Den;
         Im   : constant D6.D := (NI * DR - NR * DI) / Den;
         H    : constant Real := Hypot (DR.V, DI.V);
         GR   : constant Real := (if H > Zero then DR.V / H else Zero);
         GI   : constant Real := (if H > Zero then DI.V / H else Zero);
         PG   : constant U.Real_Array (1 .. 6) :=
           [Zero,
            Zero,
            GR * Q_Re.Value + GI * Q_Im.Value,
            GR,
            GR * M.C.Value,
            GI * M.C.Value];
         Note : constant U.Note_Value := U.Limit_Note (In_6, Names, "nnnnnp");
         RO   : U.Output (6);
         IO   : U.Output (6);
      begin
         U.Check_Pole
           ((H, U.Make (H, PG, In_6, Corr, (others => <>)).Std_Dev),
            "c q + d");
         RO := U.Field (R.Value.Re, U.Real_Array (Re.G), In_6, Corr, Note);
         IO := U.Field (R.Value.Im, U.Real_Array (Im.G), In_6, Corr, Note);
         U.Check_Any
           (RO.Note.Kind = U.Unavailable and then IO.Note.Kind = U.Unavailable,
            IO);
         return (6, RO, IO);
      end;
   end Transform_Q;

   function Waist_After_System
     (M                               : U.Measured_Matrix;
      Waist_Radius, Waist_Position    : U.Measured;
      Wavelength, Index_In, Index_Out : U.Measured;
      Corr                            : U.Correlation := U.No_Correlation)
      return Waist_Outputs
   is
      use D9;
      In_9  : constant U.Measured_Array :=
        [M.A,
         M.B,
         M.C,
         M.D,
         Waist_Radius,
         Waist_Position,
         Wavelength,
         Index_In,
         Index_Out];
      Names : constant String :=
        "m.a,m.b,m.c,m.d,waist_radius,waist_position,wavelength,"
        & "index_in,index_out";
      R     : constant Waist_Results.Result :=
        Waist_After_System
          ((M.A.Value, M.B.Value, M.C.Value, M.D.Value),
           (Waist_Radius.Value, Waist_Position.Value),
           Wavelength.Value,
           Index_In.Value,
           Index_Out.Value);
   begin
      U.Check_Inputs (In_9, Names, Corr);
      if not R.Success then
         U.Raise_Error (R.Failure);
      end if;
      declare
         A     : constant D9.D := Input (M.A.Value, 1);
         B     : constant D9.D := Input (M.B.Value, 2);
         C     : constant D9.D := Input (M.C.Value, 3);
         Dd    : constant D9.D := Input (M.D.Value, 4);
         W0    : constant D9.D := Input (Waist_Radius.Value, 5);
         Pos   : constant D9.D := Input (Waist_Position.Value, 6);
         Lam   : constant D9.D := Input (Wavelength.Value, 7);
         N_In  : constant D9.D := Input (Index_In.Value, 8);
         N_Out : constant D9.D := Input (Index_Out.Value, 9);
         Pi_D  : constant D9.D := Constant_Of (Pi);
         ZR1   : constant D9.D := ((Pi_D * N_In) * W0) * (W0 / Lam);
         Q1R   : constant D9.D := -Pos;
         NR    : constant D9.D := A * Q1R + B;
         NI    : constant D9.D := A * ZR1;
         DR    : constant D9.D := C * Q1R + Dd;
         DI    : constant D9.D := C * ZR1;
         Den   : constant D9.D := DR * DR + DI * DI;
         Re    : constant D9.D := (NR * DR + NI * DI) / Den;
         Im    : constant D9.D := (NI * DR - NR * DI) / Den;
         Rad   : constant D9.D := Sqrt (Lam / (Pi_D * N_Out)) * Sqrt (Im);
         Posn  : constant D9.D := -Re;
         Std   : D9.Grad;
         Note  : U.Note_Value := U.Limit_Note (In_9, Names, "nnnnpnppp");
      begin
         for I in Std'Range loop
            Std (I) := In_9 (In_9'First + I - 1).Std_Dev;
         end loop;
         if Note.Kind = U.Clear
           and then Im.V - Two * D9.Sigma (Im, Std) <= Zero
         then
            Note := U.Near_Limit_Note ("m.a");
         end if;
         declare
            RO : constant U.Output :=
              U.Field (R.Value.Radius, U.Real_Array (Rad.G), In_9, Corr, Note);
            PO : constant U.Output :=
              U.Field
                (R.Value.Position, U.Real_Array (Posn.G), In_9, Corr, Note);
         begin
            U.Check_Any
              (RO.Note.Kind = U.Unavailable
               and then PO.Note.Kind = U.Unavailable,
               PO);
            return (9, RO, PO);
         end;
      end;
   end Waist_After_System;
end Ricemath_Paraxial.Beam;
