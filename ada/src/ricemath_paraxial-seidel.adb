with Ricemath_Paraxial.Matrix;

package body Ricemath_Paraxial.Seidel
  with SPARK_Mode => Off
is
   use Types;
   use Math;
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
   is (Is_Finite (S.Spherical)
       and then Is_Finite (S.Coma)
       and then Is_Finite (S.Astigmatism)
       and then Is_Finite (S.Petzval)
       and then Is_Finite (S.Distortion));

   --  Return the sums when all are finite, else No_Value.
   function Checked (S : Seidel_Sums) return Seidel_Results.Result
   is (if Finite (S)
       then (True, No_Value, 0, 0, S)
       else Seidel_Results.Fail (None (Nonfinite)));

   function Surface_Seidel
     (Curvature, Index_Before, Index_After : Real; Marginal, Chief : Ray)
      return Seidel_Results.Result
   is
      E : constant Error :=
        Check ("curvature", Curvature, False)
        or Check ("index_before", Index_Before)
        or Check ("index_after", Index_After)
        or Check_Ray ("marginal", Marginal)
        or Check_Ray ("chief", Chief);
   begin
      if E.Reason_Length > 0 then
         return Seidel_Results.Fail (E);
      end if;
      declare
         C   : constant Real := Curvature;
         N   : constant Real := Index_Before;
         N2  : constant Real := Index_After;
         H   : constant Real := Marginal.Height;
         U   : constant Real := Marginal.Slope;
         Hb  : constant Real := Chief.Height;
         Ub  : constant Real := Chief.Slope;
         A   : constant Real := N * (H * C + U);
         Ab  : constant Real := N * (Hb * C + Ub);
         Nn  : constant Real := N * N2;
         Dn  : constant Real := (N - N2) / Nn;
         Dn2 : constant Real := ((N - N2) * (N + N2)) / (Nn * Nn);
         Du  : constant Real := A * Dn2 - (H * C) * Dn;
         Lag : constant Real := Ab * H - A * Hb;
         Hab : constant Real := H * Ab;
      begin
         return
           Checked
             ((-(A * A * H * Du),
               -(A * Ab * H * Du),
               -(Ab * Ab * H * Du),
               -(Lag * Lag * C * Dn),
               Ab
               * Hb
               * C
               * ((Hab + Hab) - Hb * A)
               * Dn
               - Ab * Ab * Ab * H * Dn2));
      end;
   end Surface_Seidel;

   --  Trace one ray through the interface matrix, then the gap matrix.
   function Advance
     (Interface_Matrix, Space : Ray_Matrix; R : Ray)
      return M.Ray_Results.Result;
   function Advance
     (Interface_Matrix, Space : Ray_Matrix; R : Ray)
      return M.Ray_Results.Result
   is
      First : constant M.Ray_Results.Result :=
        M.Trace_Ray (Interface_Matrix, R);
   begin
      return
        (if First.Success then M.Trace_Ray (Space, First.Value) else First);
   end Advance;

   function Check_System
     (Curvatures, Indices, Gaps : Real_Array; Marginal, Chief : Ray)
      return Error;
   function Check_System
     (Curvatures, Indices, Gaps : Real_Array; Marginal, Chief : Ray)
      return Error is
   begin
      for C of Curvatures loop
         if not Is_Finite (C) then
            return Invalid ("curvatures", "must be finite");
         end if;
      end loop;
      if Indices'Length /= Curvatures'Length + 1 then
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
      for G of Gaps loop
         if not Is_Finite (G) then
            return Invalid ("gaps", "must be finite");
         end if;
      end loop;
      return Check_Ray ("marginal", Marginal) or Check_Ray ("chief", Chief);
   end Check_System;

   function System_Seidel
     (Curvatures, Indices, Gaps : Real_Array; Marginal, Chief : Ray)
      return Seidel_Results.Result
   is
      E     : constant Error :=
        Check_System (Curvatures, Indices, Gaps, Marginal, Chief);
      Total : Seidel_Sums := (Zero, Zero, Zero, Zero, Zero);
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
                  I  : constant M.Matrix_Results.Result :=
                    M.Curved_Interface (C, N, N2);
                  Sp : constant M.Matrix_Results.Result :=
                    M.Propagation (Gaps (Gaps'First + K));
               begin
                  if not I.Success then
                     return Seidel_Results.Fail (I.Failure);
                  elsif not Sp.Success then
                     return Seidel_Results.Fail (Sp.Failure);
                  end if;
                  declare
                     MR : constant M.Ray_Results.Result :=
                       Advance (I.Value, Sp.Value, Mg);
                     CR : constant M.Ray_Results.Result :=
                       (if MR.Success
                        then Advance (I.Value, Sp.Value, Ch)
                        else MR);
                  begin
                     if not CR.Success then
                        return Seidel_Results.Fail (CR.Failure);
                     end if;
                     Mg := MR.Value;
                     Ch := CR.Value;
                  end;
               end;
            end if;
         end;
      end loop;
      return (True, No_Value, 0, 0, Total);
   end System_Seidel;

   function Stop_Shift_Seidel
     (Sums : Seidel_Sums; E : Real) return Seidel_Results.Result is
   begin
      if not Finite (Sums) then
         return Seidel_Results.Fail (None (Nonfinite));
      elsif not Is_Finite (E) then
         return Seidel_Results.Fail (Invalid ("e", "must be finite"));
      end if;
      declare
         S     : Seidel_Sums renames Sums;
         Three : constant Real := Two + One;
         E2    : constant Real := E * E;
      begin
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
      end;
   end Stop_Shift_Seidel;

   function Thin_Lens_Seidel
     (Power, Lens_Index, Shape, Position, Height, Lagrange : Real)
      return Seidel_Results.Result
   is
      E : constant Error :=
        Check ("power", Power, False)
        or (if Is_Finite (Power) and then abs Power <= Zero
            then Invalid ("power", "must not be 0")
            else None (""))
        or Check_Lens_Index (Lens_Index)
        or Check ("shape", Shape, False)
        or Check ("position", Position, False)
        or Check ("height", Height, False)
        or Check ("lagrange", Lagrange, False);
   begin
      if E.Reason_Length > 0 then
         return Seidel_Results.Fail (E);
      end if;
      declare
         N       : constant Real := Lens_Index;
         D       : constant Real := N - One;
         Three   : constant Real := Two + One;
         Four    : constant Real := Two * Two;
         Ratio   : constant Real := N / D;
         Hp      : constant Real := Height * Height * Power;
         Bracket : constant Real :=
           Ratio
           * Ratio
           + (N + Two) / (N * D * D) * Shape * Shape
           + Four * (N + One) / (N * D) * Shape * Position
           + (Three * N + Two) / N * Position * Position;
      begin
         return
           Checked
             ((Hp * Hp * Power * (Bracket / Four),
               Hp
               * Power
               * Lagrange
               * Half
               * ((N + One)
                  / (N * D)
                  * Shape
                  + (Two * N + One) / N * Position),
               Lagrange * Lagrange * Power,
               Lagrange * Lagrange * Power / N,
               Zero));
      end;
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
end Ricemath_Paraxial.Seidel;
