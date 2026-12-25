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
      if abs DR <= Zero and abs DI <= Zero then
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
      if not (Is_Finite (Re) and Is_Finite (Im)) then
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
      if not (Is_Finite (Q.Re) and Is_Finite (Q.Im)) then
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
         if not (Is_Finite (Radius) and Is_Finite (-Q.Value.Re)) then
            return Fail (Nonfinite);
         end if;
         return (True, No_Value, 0, 0, (Radius, -Q.Value.Re));
      end;
   end Waist_After_System;
   function Mode_Overlap (Q1, Q2 : Complex) return Scalar_Results.Result is
      Difference, Im1, Im2, Scale, X, A, B, Norm, V : Real;
   begin
      if not Is_Finite (Q1.Re) or not Is_Finite (Q1.Im) or Q1.Im <= Zero then
         return
           Fail
             (Invalid
                ("q1", "finite parts and positive imaginary part required"));
      end if;
      if not Is_Finite (Q2.Re) or not Is_Finite (Q2.Im) or Q2.Im <= Zero then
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
      if not (Is_Finite (D1) and Is_Finite (D2)) then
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
end Ricemath_Paraxial.Beam;
