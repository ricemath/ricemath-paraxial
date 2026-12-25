with Ricemath_Paraxial.Dual;
with Ricemath_Paraxial.Matrix;

package body Ricemath_Paraxial.Seidel
  with SPARK_Mode => Off
is
   use Types;
   use Math;
   use type U.Real_Array;
   package M is new Ricemath_Paraxial.Matrix (Real, Types);
   Nonfinite : constant String :=
     "a field of the result is not a finite value of the type";
   function Check_Ray (Name : String; R : Ray) return Error
   is (if Is_Finite (R.Height) and then Is_Finite (R.Slope)
       then None ("")
       else Invalid (Name, "the height and the slope must be finite"));
   function Check_Lens_Index (N : Real) return Error
   is (if not Is_Finite (N)
       then Invalid ("lens_index", "must be finite")
       elsif N <= One
       then Invalid ("lens_index", "must be greater than 1")
       else None (""));
   function Finite (S : Seidel_Sums) return Boolean
   is (for all X of
         Real_Array'
           (S.Spherical, S.Coma, S.Astigmatism, S.Petzval, S.Distortion) =>
         Is_Finite (X));
   function Checked (S : Seidel_Sums) return Seidel_Results.Result
   is (if Finite (S)
       then (True, No_Value, 0, 0, S)
       else Seidel_Results.Fail (None (Nonfinite)));
   function Surface_Seidel
     (Curvature, Index_Before, Index_After : Real; Marginal, Chief : Ray)
      return Seidel_Results.Result
   is
      E   : constant Error :=
        Check ("curvature", Curvature, False)
        or Check ("index_before", Index_Before)
        or Check ("index_after", Index_After)
        or Check_Ray ("marginal", Marginal)
        or Check_Ray ("chief", Chief);
      C   : Real renames Curvature;
      N   : Real renames Index_Before;
      N2  : Real renames Index_After;
      H   : Real renames Marginal.Height;
      Hb  : Real renames Chief.Height;
      A   : constant Real := N * (H * C + Marginal.Slope);
      Ab  : constant Real := N * (Hb * C + Chief.Slope);
      Nn  : constant Real := N * N2;
      Dn  : constant Real := (N - N2) / Nn;
      Dn2 : constant Real := ((N - N2) * (N + N2)) / (Nn * Nn);
      Du  : constant Real := A * Dn2 - (H * C) * Dn;
      Lag : constant Real := Ab * H - A * Hb;
      Hab : constant Real := H * Ab;
      V5  : constant Real :=
        Ab * Hb * C * ((Hab + Hab) - Hb * A) * Dn - Ab * Ab * Ab * H * Dn2;
   begin
      if E.Reason_Length > 0 then
         return Seidel_Results.Fail (E);
      end if;
      return
        Checked
          ((-(A * A * H * Du),
            -(A * Ab * H * Du),
            -(Ab * Ab * H * Du),
            -(Lag * Lag * C * Dn),
            V5));
   end Surface_Seidel;
   --  Trace one ray through the interface matrix, then the gap matrix.
   function Advance
     (C, N, N2, Gap : Real; R : Ray) return M.Ray_Results.Result;
   function Advance (C, N, N2, Gap : Real; R : Ray) return M.Ray_Results.Result
   is
      I : constant M.Matrix_Results.Result := M.Curved_Interface (C, N, N2);
      P : constant M.Matrix_Results.Result := M.Propagation (Gap);
   begin
      if not I.Success then
         return M.Ray_Results.Fail (I.Failure);
      elsif not P.Success then
         return M.Ray_Results.Fail (P.Failure);
      end if;
      declare
         F : constant M.Ray_Results.Result := M.Trace_Ray (I.Value, R);
      begin
         return (if F.Success then M.Trace_Ray (P.Value, F.Value) else F);
      end;
   end Advance;
   function All_Finite (A : Real_Array; Name : String) return Error
   is (if (for all X of A => Is_Finite (X))
       then None ("")
       else Invalid (Name, "must be finite"));
   function Check_System
     (Curvatures, Indices, Gaps : Real_Array; Marginal, Chief : Ray)
      return Error;
   function Check_System
     (Curvatures, Indices, Gaps : Real_Array; Marginal, Chief : Ray)
      return Error is
   begin
      if not (for all C of Curvatures => Is_Finite (C)) then
         return All_Finite (Curvatures, "curvatures");
      elsif Indices'Length /= Curvatures'Length + 1 then
         return Invalid ("indices", "expected s + 1 indices");
      end if;
      for N of Indices loop
         if not Is_Finite (N) then
            return Invalid ("indices", "must be finite");
         elsif N <= Zero then
            return Invalid ("indices", "must be greater than 0");
         end if;
      end loop;
      if Gaps'Length /= Natural'Max (Curvatures'Length, 1) - 1 then
         return Invalid ("gaps", "expected s - 1 gaps, or none for s = 0");
      end if;
      return
        All_Finite (Gaps, "gaps")
        or Check_Ray ("marginal", Marginal)
        or Check_Ray ("chief", Chief);
   end Check_System;
   function System_Seidel
     (Curvatures, Indices, Gaps : Real_Array; Marginal, Chief : Ray)
      return Seidel_Results.Result
   is
      E     : constant Error :=
        Check_System (Curvatures, Indices, Gaps, Marginal, Chief);
      Total : Seidel_Sums := (others => Zero);
      Mg    : Ray := Marginal;
      Ch    : Ray := Chief;
   begin
      if E.Reason_Length > 0 then
         return Seidel_Results.Fail (E);
      end if;
      for K in 0 .. Curvatures'Length - 1 loop
         declare
            C  : constant Real := Curvatures (Curvatures'First + K);
            N  : constant Real := Indices (Indices'First + K);
            N2 : constant Real := Indices (Indices'First + K + 1);
            S  : constant Seidel_Results.Result :=
              Surface_Seidel (C, N, N2, Mg, Ch);
         begin
            if not S.Success then
               return S;
            end if;
            Total :=
              (Total.Spherical + S.Value.Spherical,
               Total.Coma + S.Value.Coma,
               Total.Astigmatism + S.Value.Astigmatism,
               Total.Petzval + S.Value.Petzval,
               Total.Distortion + S.Value.Distortion);
            if not Finite (Total) then
               return Seidel_Results.Fail (None (Nonfinite));
            end if;
            if K < Gaps'Length then
               declare
                  G  : constant Real := Gaps (Gaps'First + K);
                  MR : constant M.Ray_Results.Result :=
                    Advance (C, N, N2, G, Mg);
                  CR : constant M.Ray_Results.Result :=
                    (if MR.Success then Advance (C, N, N2, G, Ch) else MR);
               begin
                  if not CR.Success then
                     return Seidel_Results.Fail (CR.Failure);
                  end if;
                  Mg := MR.Value;
                  Ch := CR.Value;
               end;
            end if;
         end;
      end loop;
      return (True, No_Value, 0, 0, Total);
   end System_Seidel;
   function Stop_Shift_Seidel
     (Sums : Seidel_Sums; E : Real) return Seidel_Results.Result
   is
      S     : Seidel_Sums renames Sums;
      Three : constant Real := Two + One;
      E2    : constant Real := E * E;
   begin
      if not Finite (Sums) then
         return Seidel_Results.Fail (None (Nonfinite));
      elsif not Is_Finite (E) then
         return Seidel_Results.Fail (Invalid ("e", "must be finite"));
      end if;
      return
        Checked
          ((S.Spherical,
            S.Coma + E * S.Spherical,
            S.Astigmatism + Two * E * S.Coma + E2 * S.Spherical,
            S.Petzval,
            S.Distortion
            + E * (Three * S.Astigmatism + S.Petzval)
            + Three * E2 * S.Coma
            + E2 * E * S.Spherical));
   end Stop_Shift_Seidel;
   function Thin_Lens_Seidel
     (Power, Lens_Index, Shape, Position, Height, Lagrange : Real)
      return Seidel_Results.Result
   is
      E       : constant Error :=
        Check ("power", Power, False)
        or (if Is_Finite (Power) and then abs Power <= Zero
            then Invalid ("power", "must not be 0")
            else None (""))
        or Check_Lens_Index (Lens_Index)
        or Check ("shape", Shape, False)
        or Check ("position", Position, False)
        or Check ("height", Height, False)
        or Check ("lagrange", Lagrange, False);
      N       : Real renames Lens_Index;
      D       : constant Real := N - One;
      Ratio   : constant Real := N / D;
      Hp      : constant Real := Height * Height * Power;
      Bracket : constant Real :=
        Ratio
        * Ratio
        + (N + Two) / (N * D * D) * Shape * Shape
        + (Two * Two) * (N + One) / (N * D) * Shape * Position
        + ((Two + One) * N + Two) / N * Position * Position;
   begin
      if E.Reason_Length > 0 then
         return Seidel_Results.Fail (E);
      end if;
      return
        Checked
          ((Hp * Hp * Power * (Bracket / (Two * Two)),
            Hp
            * Power
            * Lagrange
            * Half
            * ((N + One) / (N * D) * Shape + (Two * N + One) / N * Position),
            Lagrange * Lagrange * Power,
            Lagrange * Lagrange * Power / N,
            Zero));
   end Thin_Lens_Seidel;
   function Best_Form_Shape
     (Lens_Index, Position : Real) return Scalar_Results.Result
   is
      E : constant Error :=
        Check_Lens_Index (Lens_Index) or Check ("position", Position, False);
   begin
      if E.Reason_Length > 0 then
         return Scalar_Results.Fail (E);
      end if;
      return
        Value
          (-((Lens_Index - One)
             * ((Lens_Index + One) / (Lens_Index + Two))
             * Position)
           * Two);
   end Best_Form_Shape;

   --  Uncertain overloads. The value is the plain result, so the bits agree.
   function Plain (R : Scalar_Results.Result) return Real;
   function Plain (R : Scalar_Results.Result) return Real is
   begin
      if not R.Success then
         U.Raise_Error (R.Failure);
      end if;
      return R.Value;
   end Plain;

   function Best_Form_Shape
     (Lens_Index, Position : U.Measured;
      Corr                 : U.Correlation := U.No_Correlation) return U.Output
   is
      In_2    : constant U.Measured_Array := [Lens_Index, Position];
      Names   : constant String := "lens_index,position";
      Shifted : constant U.Measured_Array :=
        [(Lens_Index.Value - One, Lens_Index.Std_Dev), Position];
      V       : Real;
      N       : constant Real := Lens_Index.Value;
      P       : constant Real := Position.Value;
      Q       : constant Real := (N + One) / (N + Two);
      DQ      : constant Real := One / ((N + Two) * (N + Two));
   begin
      U.Check_Inputs (In_2, Names, Corr);
      V := Plain (Best_Form_Shape (N, P));
      return
        U.Make
          (V,
           [-Two * P * (Q + (N - One) * DQ), -Two * (N - One) * Q],
           In_2,
           Corr,
           U.Limit_Note (Shifted, Names, "pn"));
   end Best_Form_Shape;

   package D7 is new Ricemath_Paraxial.Dual (Real, Types, 7);
   package D6 is new Ricemath_Paraxial.Dual (Real, Types, 6);

   function Five
     (V    : Seidel_Sums;
      G    : U.Real_Array;
      X    : U.Measured_Array;
      Corr : U.Correlation;
      Note : U.Note_Value) return Seidel_Output;
   --  G holds the five gradients one after the other, G'Length / 5 each.
   function Five
     (V    : Seidel_Sums;
      G    : U.Real_Array;
      X    : U.Measured_Array;
      Corr : U.Correlation;
      Note : U.Note_Value) return Seidel_Output
   is
      N : constant Natural := G'Length / 5;
      function Row (K : Positive) return U.Real_Array
      is (G (G'First + (K - 1) * N .. G'First + K * N - 1));
      S : constant U.Output := U.Field (V.Spherical, Row (1), X, Corr, Note);
      C : constant U.Output := U.Field (V.Coma, Row (2), X, Corr, Note);
      A : constant U.Output := U.Field (V.Astigmatism, Row (3), X, Corr, Note);
      P : constant U.Output := U.Field (V.Petzval, Row (4), X, Corr, Note);
      D : constant U.Output := U.Field (V.Distortion, Row (5), X, Corr, Note);
      use type U.Note_Kind;
   begin
      U.Check_Any
        (S.Note.Kind = U.Unavailable
         and then C.Note.Kind = U.Unavailable
         and then A.Note.Kind = U.Unavailable
         and then P.Note.Kind = U.Unavailable
         and then D.Note.Kind = U.Unavailable,
         D);
      return (N, S, C, A, P, D);
   end Five;

   function Plain_Sums (R : Seidel_Results.Result) return Seidel_Sums;
   function Plain_Sums (R : Seidel_Results.Result) return Seidel_Sums is
   begin
      if not R.Success then
         U.Raise_Error (R.Failure);
      end if;
      return R.Value;
   end Plain_Sums;

   function Surface_Seidel
     (Curvature, Index_Before, Index_After : U.Measured;
      Marginal_Height, Marginal_Slope      : U.Measured;
      Chief_Height, Chief_Slope            : U.Measured;
      Corr                                 : U.Correlation := U.No_Correlation)
      return Seidel_Output
   is
      use D7;
      In_7  : constant U.Measured_Array :=
        [Curvature,
         Index_Before,
         Index_After,
         Marginal_Height,
         Marginal_Slope,
         Chief_Height,
         Chief_Slope];
      Names : constant String :=
        "curvature,index_before,index_after,marginal_height,marginal_slope,"
        & "chief_height,chief_slope";
   begin
      U.Check_Inputs (In_7, Names, Corr);
      declare
         R   : constant Seidel_Sums :=
           Plain_Sums
             (Surface_Seidel
                (Curvature.Value,
                 Index_Before.Value,
                 Index_After.Value,
                 (Marginal_Height.Value, Marginal_Slope.Value),
                 (Chief_Height.Value, Chief_Slope.Value)));
         C   : constant D7.D := Input (Curvature.Value, 1);
         N   : constant D7.D := Input (Index_Before.Value, 2);
         N2  : constant D7.D := Input (Index_After.Value, 3);
         H   : constant D7.D := Input (Marginal_Height.Value, 4);
         Uu  : constant D7.D := Input (Marginal_Slope.Value, 5);
         Hb  : constant D7.D := Input (Chief_Height.Value, 6);
         Ub  : constant D7.D := Input (Chief_Slope.Value, 7);
         A   : constant D7.D := N * (H * C + Uu);
         Ab  : constant D7.D := N * (Hb * C + Ub);
         NN  : constant D7.D := N * N2;
         Dn  : constant D7.D := (N - N2) / NN;
         Dn2 : constant D7.D := (N - N2) * (N + N2) / (NN * NN);
         Du  : constant D7.D := A * Dn2 - H * C * Dn;
         Lag : constant D7.D := Ab * H - A * Hb;
         Hab : constant D7.D := H * Ab;
         S1  : constant D7.D := -(A * A * H * Du);
         S2  : constant D7.D := -(A * Ab * H * Du);
         S3  : constant D7.D := -(Ab * Ab * H * Du);
         S4  : constant D7.D := -(Lag * Lag * C * Dn);
         S5  : constant D7.D :=
           Ab * Hb * C * (Hab + Hab - Hb * A) * Dn - Ab * Ab * Ab * H * Dn2;
      begin
         return
           Five
             (R,
              U.Real_Array (S1.G)
              & U.Real_Array (S2.G)
              & U.Real_Array (S3.G)
              & U.Real_Array (S4.G)
              & U.Real_Array (S5.G),
              In_7,
              Corr,
              U.Limit_Note (In_7, Names, "nppnnnn"));
      end;
   end Surface_Seidel;

   function Stop_Shift_Seidel
     (Spherical, Coma, Astigmatism, Petzval, Distortion, E : U.Measured;
      Corr                                                 : U.Correlation :=
        U.No_Correlation) return Seidel_Output
   is
      use D6;
      In_6  : constant U.Measured_Array :=
        [Spherical, Coma, Astigmatism, Petzval, Distortion, E];
      Names : constant String :=
        "spherical,coma,astigmatism,petzval,distortion,e";
   begin
      U.Check_Inputs (In_6, Names, Corr);
      declare
         R       : constant Seidel_Sums :=
           Plain_Sums
             (Stop_Shift_Seidel
                ((Spherical.Value,
                  Coma.Value,
                  Astigmatism.Value,
                  Petzval.Value,
                  Distortion.Value),
                 E.Value));
         S0      : constant D6.D := Input (Spherical.Value, 1);
         S1      : constant D6.D := Input (Coma.Value, 2);
         S2      : constant D6.D := Input (Astigmatism.Value, 3);
         S3      : constant D6.D := Input (Petzval.Value, 4);
         S4      : constant D6.D := Input (Distortion.Value, 5);
         Ee      : constant D6.D := Input (E.Value, 6);
         Two_D   : constant D6.D := Constant_Of (Two);
         Three_D : constant D6.D := Constant_Of (3.0);
         E2      : constant D6.D := Ee * Ee;
         O2      : constant D6.D := S1 + Ee * S0;
         O3      : constant D6.D := S2 + Two_D * Ee * S1 + E2 * S0;
         O5      : constant D6.D :=
           S4 + Ee * (Three_D * S2 + S3) + Three_D * E2 * S1 + E2 * Ee * S0;
      begin
         return
           Five
             (R,
              U.Real_Array (S0.G)
              & U.Real_Array (O2.G)
              & U.Real_Array (O3.G)
              & U.Real_Array (S3.G)
              & U.Real_Array (O5.G),
              In_6,
              Corr,
              (others => <>));
      end;
   end Stop_Shift_Seidel;

   function Thin_Lens_Seidel
     (Power, Lens_Index, Shape, Position, Height, Lagrange : U.Measured;
      Corr                                                 : U.Correlation :=
        U.No_Correlation) return Seidel_Output
   is
      use D6;
      In_6    : constant U.Measured_Array :=
        [Power, Lens_Index, Shape, Position, Height, Lagrange];
      Shifted : constant U.Measured_Array :=
        [Power,
         (Lens_Index.Value - One, Lens_Index.Std_Dev),
         Shape,
         Position,
         Height,
         Lagrange];
      Names   : constant String :=
        "power,lens_index,shape,position,height,lagrange";
   begin
      U.Check_Inputs (In_6, Names, Corr);
      declare
         R       : constant Seidel_Sums :=
           Plain_Sums
             (Thin_Lens_Seidel
                (Power.Value,
                 Lens_Index.Value,
                 Shape.Value,
                 Position.Value,
                 Height.Value,
                 Lagrange.Value));
         P       : constant D6.D := Input (Power.Value, 1);
         N       : constant D6.D := Input (Lens_Index.Value, 2);
         Sh      : constant D6.D := Input (Shape.Value, 3);
         Pos     : constant D6.D := Input (Position.Value, 4);
         Ht      : constant D6.D := Input (Height.Value, 5);
         Lag     : constant D6.D := Input (Lagrange.Value, 6);
         One_D   : constant D6.D := Constant_Of (One);
         Two_D   : constant D6.D := Constant_Of (Two);
         Three_D : constant D6.D := Constant_Of (3.0);
         Four_D  : constant D6.D := Constant_Of (4.0);
         Dd      : constant D6.D := N - One_D;
         Ratio   : constant D6.D := N / Dd;
         HP      : constant D6.D := Ht * Ht * P;
         T1      : constant D6.D := Ratio * Ratio;
         T2      : constant D6.D := (N + Two_D) / (N * Dd * Dd) * Sh * Sh;
         T3      : constant D6.D := Four_D * (N + One_D) / (N * Dd) * Sh * Pos;
         T4      : constant D6.D := (Three_D * N + Two_D) / N * Pos * Pos;
         Brk     : constant D6.D := T1 + T2 + T3 + T4;
         Coma_In : constant D6.D :=
           (N + One_D) / (N * Dd) * Sh + (Two_D * N + One_D) / N * Pos;
         O1      : constant D6.D := HP * HP * P * (Brk / Four_D);
         O2      : constant D6.D := 0.5 * (HP * P * Lag) * Coma_In;
         O3      : constant D6.D := Lag * Lag * P;
         O4      : constant D6.D := Lag * Lag * P / N;
      begin
         return
           Five
             (R,
              U.Real_Array (O1.G)
              & U.Real_Array (O2.G)
              & U.Real_Array (O3.G)
              & U.Real_Array (O4.G)
              & U.Real_Array (Constant_Of (Zero).G),
              In_6,
              Corr,
              U.Limit_Note (Shifted, Names, "npnnnn"));
      end;
   end Thin_Lens_Seidel;
end Ricemath_Paraxial.Seidel;
