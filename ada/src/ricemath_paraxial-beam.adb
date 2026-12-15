with Ricemath_Paraxial.Real_Math;

package body Ricemath_Paraxial.Beam
  with SPARK_Mode => Off
is
   use Types;
   function Invalid (Name, Reason : String) return Error
   is ((Invalid_Input, Name'Length, Reason'Length, Reason, Name));
   function None (Reason : String) return Error
   is ((No_Value, 0, Reason'Length, Reason));
   Nonfinite : constant Error :=
     None ("a field of the result is not a finite value of the type");
   function Finite (M : Ray_Matrix) return Boolean
   is (Is_Finite (M.A)
       and Is_Finite (M.B)
       and Is_Finite (M.C)
       and Is_Finite (M.D));
   generic
      type Value is private;
      with package Results is new Result_Types (Value);
   function Failure (E : Error) return Results.Result;
   function Failure (E : Error) return Results.Result
   is ((False, E.Kind, E.Name_Length, E.Reason_Length, E));
   package Math is new Real_Math (Real, Types);
   function Bad_Q is new Failure (Complex, Complex_Results);
   function Bad_W is new Failure (Waist, Waist_Results);
   function Bad_S is new Failure (Real, Scalar_Results);
   function Bad_D is new Failure (Distances, Distance_Results);
   function Law (M : Ray_Matrix; Q : Complex) return Complex_Results.Result;
   function Law (M : Ray_Matrix; Q : Complex) return Complex_Results.Result is
      NR             : constant Real := M.A * Q.Re + M.B;
      NI             : constant Real := M.A * Q.Im;
      DR             : constant Real := M.C * Q.Re + M.D;
      DI             : constant Real := M.C * Q.Im;
      R, Den, Re, Im : Real;
   begin
      if abs DR <= Zero and abs DI <= Zero then
         return Bad_Q (None ("C q + D is zero"));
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
         return Bad_Q (Nonfinite);
      end if;
      return (True, No_Value, 0, 0, (Re, Im));
   end Law;
   function Transform_Q
     (M : Ray_Matrix; Q : Complex) return Complex_Results.Result is
   begin
      if not Finite (M) then
         return Bad_Q (Invalid ("m", "each element must be finite"));
      end if;
      if not (Is_Finite (Q.Re) and Is_Finite (Q.Im)) then
         return Bad_Q (Invalid ("q", "both parts must be finite"));
      end if;
      if Q.Im <= Zero then
         return
           Bad_Q (Invalid ("q", "the imaginary part must be greater than 0"));
      end if;
      return Law (M, Q);
   end Transform_Q;
   function Waist_After_System
     (M : Ray_Matrix; W : Waist; Wavelength, Index_In, Index_Out : Real)
      return Waist_Results.Result
   is
      ZR, Radius : Real;
   begin
      if not Finite (M) then
         return Bad_W (Invalid ("m", "each element must be finite"));
      end if;
      if not (Is_Finite (W.Radius) and W.Radius > Zero) then
         return
           Bad_W
             (Invalid
                ("waist", "the radius must be finite and greater than 0"));
      end if;
      if not Is_Finite (W.Position) then
         return Bad_W (Invalid ("waist", "the position must be finite"));
      end if;
      if not Is_Finite (Wavelength) then
         return Bad_W (Invalid ("wavelength", "must be finite"));
      end if;
      if Wavelength <= Zero then
         return Bad_W (Invalid ("wavelength", "must be greater than 0"));
      end if;
      if not Is_Finite (Index_In) then
         return Bad_W (Invalid ("index_in", "must be finite"));
      end if;
      if Index_In <= Zero then
         return Bad_W (Invalid ("index_in", "must be greater than 0"));
      end if;
      if not Is_Finite (Index_Out) then
         return Bad_W (Invalid ("index_out", "must be finite"));
      end if;
      if Index_Out <= Zero then
         return Bad_W (Invalid ("index_out", "must be greater than 0"));
      end if;
      ZR := ((Pi * Index_In) * W.Radius) * (W.Radius / Wavelength);
      declare
         Q : constant Complex_Results.Result := Law (M, (-W.Position, ZR));
      begin
         if not Q.Success then
            return Bad_W (Q.Failure);
         end if;
         if Q.Value.Im <= Zero then
            return
              Bad_W (None ("the output q has no positive imaginary part"));
         end if;
         Radius :=
           Math.Sqrt (Wavelength / (Pi * Index_Out)) * Math.Sqrt (Q.Value.Im);
         if not (Is_Finite (Radius) and Is_Finite (-Q.Value.Re)) then
            return Bad_W (Nonfinite);
         end if;
         return (True, No_Value, 0, 0, (Radius, -Q.Value.Re));
      end;
   end Waist_After_System;
   function Mode_Overlap (Q1, Q2 : Complex) return Scalar_Results.Result is
      Difference, Im1, Im2, Scale, X, A, B, Norm, V : Real;
   begin
      if not Is_Finite (Q1.Re) or not Is_Finite (Q1.Im) or Q1.Im <= Zero then
         return
           Bad_S
             (Invalid
                ("q1", "finite parts and positive imaginary part required"));
      end if;
      if not Is_Finite (Q2.Re) or not Is_Finite (Q2.Im) or Q2.Im <= Zero then
         return
           Bad_S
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
         return Bad_S (Nonfinite);
      end if;
      return (True, No_Value, 0, 0, Minimum (V, One));
   end Mode_Overlap;
   function Mode_Matching_Distances
     (Waist_In, Waist_Out, Focal_Length, Wavelength, Index : Real)
      return Distance_Results.Result
   is
      F0, X, D1, D2 : Real;
   begin
      if not Is_Finite (Waist_In) then
         return Bad_D (Invalid ("waist_in", "must be finite"));
      end if;
      if Waist_In <= Zero then
         return Bad_D (Invalid ("waist_in", "must be greater than 0"));
      end if;
      if not Is_Finite (Waist_Out) then
         return Bad_D (Invalid ("waist_out", "must be finite"));
      end if;
      if Waist_Out <= Zero then
         return Bad_D (Invalid ("waist_out", "must be greater than 0"));
      end if;
      if not Is_Finite (Focal_Length) then
         return Bad_D (Invalid ("focal_length", "must be finite"));
      end if;
      if Focal_Length <= Zero then
         return Bad_D (Invalid ("focal_length", "must be greater than 0"));
      end if;
      if not Is_Finite (Wavelength) then
         return Bad_D (Invalid ("wavelength", "must be finite"));
      end if;
      if Wavelength <= Zero then
         return Bad_D (Invalid ("wavelength", "must be greater than 0"));
      end if;
      if not Is_Finite (Index) then
         return Bad_D (Invalid ("index", "must be finite"));
      end if;
      if Index <= Zero then
         return Bad_D (Invalid ("index", "must be greater than 0"));
      end if;
      F0 := ((Pi * Index) * Waist_In) * (Waist_Out / Wavelength);
      if not Is_Finite (F0) then
         return Bad_D (Nonfinite);
      end if;
      if Focal_Length < F0 then
         return Bad_D (None ("focal length is below the matching threshold"));
      end if;
      X :=
        Math.Sqrt (Focal_Length - F0)
        * Math.Sqrt (Focal_Length)
        * Math.Sqrt (One + F0 / Focal_Length);
      D1 := Focal_Length + (Waist_In / Waist_Out) * X;
      D2 := Focal_Length + (Waist_Out / Waist_In) * X;
      if not (Is_Finite (D1) and Is_Finite (D2)) then
         return Bad_D (Nonfinite);
      end if;
      return (True, No_Value, 0, 0, (D1, D2));
   end Mode_Matching_Distances;
end Ricemath_Paraxial.Beam;
