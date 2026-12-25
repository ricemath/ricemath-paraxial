with Ricemath_Paraxial.Dual;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Paraxial.Matrix
  with SPARK_Mode => Off
is
   --  IEEE floating arithmetic is outside SPARK.
   use Types;
   use type Interfaces.Unsigned_32;
   use Matrix_Results, Ray_Results;
   use Math;
   package LF is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   Nonfinite  : constant Error :=
     None ("a field of the result is not a finite value of the type");
   Not_Finite : constant Error :=
     None ("the result is not a finite value of the type");
   Identity   : constant Ray_Matrix := (One, Zero, Zero, One);

   function Ok (M : Ray_Matrix) return Matrix_Results.Result
   is (if Finite (M) then (True, No_Value, 0, 0, M) else Fail (Nonfinite));
   function Ok (R : Ray) return Ray_Results.Result
   is (if Is_Finite (R.Height) and then Is_Finite (R.Slope)
       then (True, No_Value, 0, 0, R)
       else Fail (Nonfinite));
   function Check_Ray (R : Ray) return Error
   is (if Is_Finite (R.Height) and then Is_Finite (R.Slope)
       then None ("")
       else Invalid ("ray", "the height and the slope must be finite"));
   function Nonzero (Name : String; V : Real) return Error
   is (Check (Name, V, False)
       or (if abs V <= Zero
           then Invalid (Name, "must not be 0")
           else None ("")));
   function Product (S, F : Ray_Matrix) return Ray_Matrix
   is ((S.A * F.A + S.B * F.C,
        S.A * F.B + S.B * F.D,
        S.C * F.A + S.D * F.C,
        S.C * F.B + S.D * F.D));

   function Propagation (Distance : Real) return Matrix_Results.Result is
      E : constant Error := Check ("distance", Distance, False);
   begin
      return
        (if E.Reason_Length > 0
         then Fail (E)
         else (True, No_Value, 0, 0, (One, Distance, Zero, One)));
   end Propagation;

   function Thin_Lens (Focal_Length : Real) return Matrix_Results.Result is
      E : constant Error := Nonzero ("focal_length", Focal_Length);
   begin
      return
        (if E.Reason_Length > 0
         then Fail (E)
         else Ok ((One, Zero, -(One / Focal_Length), One)));
   end Thin_Lens;

   function Curved_Mirror (Curvature : Real) return Matrix_Results.Result is
      E : constant Error := Check ("curvature", Curvature, False);
   begin
      return
        (if E.Reason_Length > 0
         then Fail (E)
         else Ok ((One, Zero, -(Curvature * Two), One)));
   end Curved_Mirror;

   function Curved_Interface
     (Curvature, Index_Before, Index_After : Real) return Matrix_Results.Result
   is
      E : constant Error :=
        Check ("curvature", Curvature, False)
        or Check ("index_before", Index_Before)
        or Check ("index_after", Index_After);
   begin
      return
        (if E.Reason_Length > 0
         then Fail (E)
         else
           Ok
             ((One,
               Zero,
               ((Index_Before - Index_After) * Curvature) / Index_After,
               Index_Before / Index_After)));
   end Curved_Interface;

   function Compose (Second, First : Ray_Matrix) return Matrix_Results.Result
   is
      E : constant Error :=
        (if Finite (Second)
         then None ("")
         else Invalid ("second", "each element must be finite"))
        or (if Finite (First)
            then None ("")
            else Invalid ("first", "each element must be finite"));
   begin
      return
        (if E.Reason_Length > 0
         then Fail (E)
         else Ok (Product (Second, First)));
   end Compose;

   function Grin_Medium (Length, Gradient : Real) return Matrix_Results.Result
   is
      E             : constant Error :=
        Check ("length", Length, False)
        or Check ("gradient", Gradient, False)
        or (if Gradient < Zero
            then Invalid ("gradient", "must be nonnegative")
            else None (""));
      X, S, C, Sinc : Real;
   begin
      if E.Reason_Length > 0 then
         return Fail (E);
      elsif abs Gradient <= Zero then
         return Propagation (Length);
      end if;
      X := Gradient * Length;
      if not Is_Finite (X) then
         return Fail (Not_Finite);
      end if;
      --  The Rust code takes sin and cos in f64, then rounds to Real.
      S := From_F64 (LF.Sin (To_F64 (X)));
      C := From_F64 (LF.Cos (To_F64 (X)));
      Sinc :=
        (if abs X < From_F64 (1.0E-4)
         then One - X * X / From_F64 (6.0)
         else S / X);
      return Ok ((C, Length * Sinc, -Gradient * S, C));
   end Grin_Medium;

   function Matrix_Power
     (M : Ray_Matrix; N : Interfaces.Unsigned_32) return Matrix_Results.Result
   is
      Result    : Ray_Matrix := Identity;
      Power     : Ray_Matrix := M;
      Remaining : Interfaces.Unsigned_32 := N;
   begin
      if not Finite (M) then
         return Fail (Invalid ("m", "each element must be finite"));
      elsif N = 1 then
         return (True, No_Value, 0, 0, M);
      end if;
      while Remaining > 0 loop
         if (Remaining mod 2) /= 0 then
            Result := Product (Power, Result);
            if not Finite (Result) then
               return Fail (Nonfinite);
            end if;
         end if;
         Remaining := Remaining / 2;
         if Remaining > 0 then
            Power := Product (Power, Power);
            if not Finite (Power) then
               return Fail (Nonfinite);
            end if;
         end if;
      end loop;
      return (True, No_Value, 0, 0, Result);
   end Matrix_Power;

   function System_Matrix
     (Elements : Matrix_Array) return Matrix_Results.Result
   is
      M : Ray_Matrix := Identity;
   begin
      for E of Elements loop
         if not Finite (E) then
            return Fail (Invalid ("elements", "each element must be finite"));
         end if;
      end loop;
      for E of Elements loop
         M := Product (E, M);
      end loop;
      return Ok (M);
   end System_Matrix;

   function Trace_Ray (M : Ray_Matrix; R : Ray) return Ray_Results.Result is
      E : constant Error :=
        (if Finite (M)
         then None ("")
         else Invalid ("m", "each element must be finite"))
        or Check_Ray (R);
   begin
      return
        (if E.Reason_Length > 0
         then Fail (E)
         else
           Ok
             ((M.A * R.Height + M.B * R.Slope,
               M.C * R.Height + M.D * R.Slope)));
   end Trace_Ray;

   function Real_Refract
     (Curvature, Index_Before, Index_After : Real; R : Ray)
      return Ray_Results.Result
   is
      E     : constant Error :=
        Check ("curvature", Curvature, False)
        or Check ("index_before", Index_Before)
        or Check ("index_after", Index_After)
        or Check_Ray (R);
      C     : constant Real := Curvature;
      Y     : constant Real := R.Height;
      T     : constant Real := R.Slope;
      Mm,
      L,
      B,
      Disc,
      S,
      PY,
      PZ,
      NY,
      NZ,
      Cos_I,
      Sin_I,
      Mu,
      K,
      Cos_R,
      G,
      DY,
      DZ,
      Slope : Real;
   begin
      if E.Reason_Length > 0 then
         return Fail (E);
      end if;
      Mm := One / Sqrt (One + T * T);
      L := T * Mm;
      B := Mm - C * Y * L;
      Disc := B * B - C * Y * (C * Y);
      if Disc < Zero or else B <= Zero then
         return
           Fail (None ("the ray does not meet the near branch of the sphere"));
      end if;
      S := C * Y * Y / (B + Sqrt (Disc));
      PY := Y + S * L;
      PZ := S * Mm;
      NY := Zero - C * PY;
      NZ := One - C * PZ;
      Cos_I := L * NY + Mm * NZ;
      Sin_I := L * NZ - Mm * NY;
      Mu := Index_Before / Index_After;
      K := One - Mu * Mu * (Sin_I * Sin_I);
      if Cos_I <= Zero or else K < Zero then
         return
           Fail (None ("total internal reflection or no forward incidence"));
      end if;
      Cos_R := Sqrt (K);
      G :=
        ((Index_After - Index_Before)
         * (Index_After + Index_Before)
         / (Index_After * Index_After))
        / (Cos_R + Mu * Cos_I);
      DY := Mu * L + G * NY;
      DZ := Mu * Mm + G * NZ;
      if DZ <= Zero then
         return Fail (None ("the refracted ray is not travelling forward"));
      end if;
      Slope := DY / DZ;
      return Ok ((PY - PZ * Slope, Slope));
   end Real_Refract;

   function Real_Transfer (Distance : Real; R : Ray) return Ray_Results.Result
   is
      E : constant Error :=
        Check ("distance", Distance, False) or Check_Ray (R);
   begin
      return
        (if E.Reason_Length > 0
         then Fail (E)
         else Ok ((R.Height + Distance * R.Slope, R.Slope)));
   end Real_Transfer;

   function Determinant (M : Ray_Matrix) return Scalar_Results.Result is
   begin
      return
        (if Finite (M)
         then Value (M.A * M.D - M.B * M.C)
         else
           Scalar_Results.Fail (Invalid ("m", "each element must be finite")));
   end Determinant;

   --  Uncertain overloads. The value is the plain result, so the bits agree.
   function Plain (R : Matrix_Results.Result) return Ray_Matrix;
   function Plain (R : Matrix_Results.Result) return Ray_Matrix is
   begin
      if not R.Success then
         U.Raise_Error (R.Failure);
      end if;
      return R.Value;
   end Plain;

   function Flat (S, F : U.Measured_Matrix) return U.Measured_Array
   is ([S.A, S.B, S.C, S.D, F.A, F.B, F.C, F.D]);

   function Plain_Matrix (M : U.Measured_Matrix) return Ray_Matrix
   is ((M.A.Value, M.B.Value, M.C.Value, M.D.Value));

   Zeros : constant U.Real_Array (1 .. 1) := [Zero];

   function Propagation
     (Distance : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Matrix_Output
   is
      In_1 : constant U.Measured_Array := [Distance];
   begin
      U.Check_Inputs (In_1, "distance", Corr);
      return
        U.Make_Matrix
          (Plain (Propagation (Distance.Value)),
           Zeros,
           [One],
           Zeros,
           Zeros,
           In_1,
           Corr,
           (others => <>));
   end Propagation;

   function Thin_Lens
     (Focal_Length : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Matrix_Output
   is
      In_1 : constant U.Measured_Array := [Focal_Length];
      M    : Ray_Matrix;
   begin
      U.Check_Inputs (In_1, "focal_length", Corr);
      M := Plain (Thin_Lens (Focal_Length.Value));
      U.Check_Pole (Focal_Length, "focal_length");
      return
        U.Make_Matrix
          (M,
           Zeros,
           Zeros,
           [One / (Focal_Length.Value * Focal_Length.Value)],
           Zeros,
           In_1,
           Corr,
           (others => <>));
   end Thin_Lens;

   function Curved_Mirror
     (Curvature : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Matrix_Output
   is
      In_1 : constant U.Measured_Array := [Curvature];
   begin
      U.Check_Inputs (In_1, "curvature", Corr);
      return
        U.Make_Matrix
          (Plain (Curved_Mirror (Curvature.Value)),
           Zeros,
           Zeros,
           [-Two],
           Zeros,
           In_1,
           Corr,
           (others => <>));
   end Curved_Mirror;

   function Curved_Interface
     (Curvature, Index_Before, Index_After : U.Measured;
      Corr                                 : U.Correlation := U.No_Correlation)
      return U.Matrix_Output
   is
      In_3  : constant U.Measured_Array :=
        [Curvature, Index_Before, Index_After];
      Names : constant String := "curvature,index_before,index_after";
      C     : constant Real := Curvature.Value;
      N1    : constant Real := Index_Before.Value;
      N2    : constant Real := Index_After.Value;
      M     : Ray_Matrix;
   begin
      U.Check_Inputs (In_3, Names, Corr);
      M := Plain (Curved_Interface (C, N1, N2));
      return
        U.Make_Matrix
          (M,
           [Zero, Zero, Zero],
           [Zero, Zero, Zero],
           [(N1 - N2) / N2, C / N2, -(C * N1) / (N2 * N2)],
           [Zero, One / N2, -N1 / (N2 * N2)],
           In_3,
           Corr,
           U.Limit_Note (In_3, Names, "npp"));
   end Curved_Interface;

   function Compose
     (Second, First : U.Measured_Matrix;
      Corr          : U.Correlation := U.No_Correlation) return U.Matrix_Output
   is
      Inputs : constant U.Measured_Array := Flat (Second, First);
      S      : constant Ray_Matrix := Plain_Matrix (Second);
      F      : constant Ray_Matrix := Plain_Matrix (First);
   begin
      U.Check_Inputs
        (Inputs,
         "second.a,second.b,second.c,second.d,first.a,first.b,"
         & "first.c,first.d",
         Corr);
      return
        U.Make_Matrix
          (Plain (Compose (S, F)),
           [F.A, F.C, Zero, Zero, S.A, Zero, S.B, Zero],
           [F.B, F.D, Zero, Zero, Zero, S.A, Zero, S.B],
           [Zero, Zero, F.A, F.C, S.C, Zero, S.D, Zero],
           [Zero, Zero, F.B, F.D, Zero, S.C, Zero, S.D],
           Inputs,
           Corr,
           (others => <>));
   end Compose;

   function Determinant
     (M : U.Measured_Matrix; Corr : U.Correlation := U.No_Correlation)
      return U.Output
   is
      Inputs  : constant U.Measured_Array := [M.A, M.B, M.C, M.D];
      Plain_M : constant Ray_Matrix := Plain_Matrix (M);
      R       : constant Scalar_Results.Result := Determinant (Plain_M);
   begin
      U.Check_Inputs (Inputs, "a,b,c,d", Corr);
      if not R.Success then
         U.Raise_Error (R.Failure);
      end if;
      return
        U.Make
          (R.Value,
           [Plain_M.D, -Plain_M.C, -Plain_M.B, Plain_M.A],
           Inputs,
           Corr,
           (others => <>));
   end Determinant;

   --  Derivatives of m**n by the same squaring steps as the plain call.
   type Dual is record
      V : Real;
      G : U.Real_Array (1 .. 4);
   end record;
   type Dual_Matrix is array (1 .. 4) of Dual;

   function "*" (X, Y : Dual) return Dual
   is ((X.V * Y.V, [for I in 1 .. 4 => X.G (I) * Y.V + X.V * Y.G (I)]));
   function "+" (X, Y : Dual) return Dual
   is ((X.V + Y.V, [for I in 1 .. 4 => X.G (I) + Y.G (I)]));

   function Dual_Product (S, F : Dual_Matrix) return Dual_Matrix
   is ([S (1) * F (1) + S (2) * F (3),
        S (1) * F (2) + S (2) * F (4),
        S (3) * F (1) + S (4) * F (3),
        S (3) * F (2) + S (4) * F (4)]);

   function Matrix_Power
     (M    : U.Measured_Matrix;
      N    : Interfaces.Unsigned_32;
      Corr : U.Correlation := U.No_Correlation) return U.Matrix_Output
   is
      Inputs    : constant U.Measured_Array := [M.A, M.B, M.C, M.D];
      Plain_M   : constant Ray_Matrix := Plain_Matrix (M);
      Zero_G    : constant U.Real_Array (1 .. 4) := [others => Zero];
      Zero_D    : constant Dual := (Zero, Zero_G);
      One_D     : constant Dual := (One, Zero_G);
      Result    : Dual_Matrix := [One_D, Zero_D, Zero_D, One_D];
      Power     : Dual_Matrix :=
        [(Plain_M.A, [One, Zero, Zero, Zero]),
         (Plain_M.B, [Zero, One, Zero, Zero]),
         (Plain_M.C, [Zero, Zero, One, Zero]),
         (Plain_M.D, [Zero, Zero, Zero, One])];
      Remaining : Interfaces.Unsigned_32 := N;
      Value     : constant Ray_Matrix := Plain (Matrix_Power (Plain_M, N));
   begin
      U.Check_Inputs (Inputs, "a,b,c,d", Corr);
      if N = 1 then
         Result := Power;
      else
         while Remaining > 0 loop
            if (Remaining mod 2) /= 0 then
               Result := Dual_Product (Power, Result);
            end if;
            Remaining := Remaining / 2;
            if Remaining > 0 then
               Power := Dual_Product (Power, Power);
            end if;
         end loop;
      end if;
      return
        U.Make_Matrix
          (Value,
           Result (1).G,
           Result (2).G,
           Result (3).G,
           Result (4).G,
           Inputs,
           Corr,
           (others => <>));
   end Matrix_Power;

   function Grin_Medium
     (Length, Gradient : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Matrix_Output
   is
      In_2  : constant U.Measured_Array := [Length, Gradient];
      Names : constant String := "length,gradient";
      L     : constant Real := Length.Value;
      G     : constant Real := Gradient.Value;
      Z     : constant Real := G * L;
      Sn    : constant Real := From_F64 (LF.Sin (To_F64 (Z)));
      Cs    : constant Real := From_F64 (LF.Cos (To_F64 (Z)));
      Db    : constant Real :=
        (if abs Z < 1.0E-3
         then L * L * Z * (-1.0 / 3.0 + Z * Z / 30.0)
         else (Z * Cs - Sn) / (G * G));
   begin
      U.Check_Inputs (In_2, Names, Corr);
      return
        U.Make_Matrix
          (Plain (Grin_Medium (L, G)),
           [-G * Sn, -L * Sn],
           [Cs, Db],
           [-G * G * Cs, -Sn - Z * Cs],
           [-G * Sn, -L * Sn],
           In_2,
           Corr,
           U.Limit_Note (In_2, Names, "np"));
   end Grin_Medium;

   package D5 is new Ricemath_Paraxial.Dual (Real, Types, 5);

   function Plain_Ray (R : Ray_Results.Result) return Ray;
   function Plain_Ray (R : Ray_Results.Result) return Ray is
   begin
      if not R.Success then
         U.Raise_Error (R.Failure);
      end if;
      return R.Value;
   end Plain_Ray;

   function Ray_Pair
     (V      : Ray;
      GH, GS : U.Real_Array;
      X      : U.Measured_Array;
      Corr   : U.Correlation;
      Note   : U.Note_Value) return Ray_Output;
   function Ray_Pair
     (V      : Ray;
      GH, GS : U.Real_Array;
      X      : U.Measured_Array;
      Corr   : U.Correlation;
      Note   : U.Note_Value) return Ray_Output
   is
      H : constant U.Output := U.Field (V.Height, GH, X, Corr, Note);
      S : constant U.Output := U.Field (V.Slope, GS, X, Corr, Note);
      use type U.Note_Kind;
   begin
      U.Check_Any
        (H.Note.Kind = U.Unavailable and then S.Note.Kind = U.Unavailable, S);
      return (X'Length, H, S);
   end Ray_Pair;

   function Real_Transfer
     (Distance, Height, Slope : U.Measured;
      Corr                    : U.Correlation := U.No_Correlation)
      return Ray_Output
   is
      In_3 : constant U.Measured_Array := [Distance, Height, Slope];
      R    : Ray;
   begin
      U.Check_Inputs (In_3, "distance,height,slope", Corr);
      R :=
        Plain_Ray
          (Real_Transfer (Distance.Value, (Height.Value, Slope.Value)));
      return
        Ray_Pair
          (R,
           [Slope.Value, One, Distance.Value],
           [Zero, Zero, One],
           In_3,
           Corr,
           (others => <>));
   end Real_Transfer;

   function Real_Refract
     (Curvature, Index_Before, Index_After, Height, Slope : U.Measured;
      Corr                                                : U.Correlation :=
        U.No_Correlation) return Ray_Output
   is
      use D5;
      In_5  : constant U.Measured_Array :=
        [Curvature, Index_Before, Index_After, Height, Slope];
      Names : constant String :=
        "curvature,index_before,index_after,height,slope";
      R     : Ray;
   begin
      U.Check_Inputs (In_5, Names, Corr);
      R :=
        Plain_Ray
          (Real_Refract
             (Curvature.Value,
              Index_Before.Value,
              Index_After.Value,
              (Height.Value, Slope.Value)));
      declare
         One_D : constant D5.D := Constant_Of (One);
         C     : constant D5.D := Input (Curvature.Value, 1);
         N1    : constant D5.D := Input (Index_Before.Value, 2);
         N2    : constant D5.D := Input (Index_After.Value, 3);
         Y     : constant D5.D := Input (Height.Value, 4);
         T     : constant D5.D := Input (Slope.Value, 5);
         M     : constant D5.D := One_D / Sqrt (One_D + T * T);
         L     : constant D5.D := T * M;
         CY    : constant D5.D := C * Y;
         B     : constant D5.D := M - CY * L;
         Disc  : constant D5.D := B * B - CY * CY;
         S     : constant D5.D := CY * Y / (B + Sqrt (Disc));
         PY    : constant D5.D := Y + S * L;
         PZ    : constant D5.D := S * M;
         NY    : constant D5.D := Constant_Of (Zero) - C * PY;
         NZ    : constant D5.D := One_D - C * PZ;
         Cos_I : constant D5.D := L * NY + M * NZ;
         Sin_I : constant D5.D := L * NZ - M * NY;
         Mu    : constant D5.D := N1 / N2;
         K     : constant D5.D := One_D - Mu * Mu * (Sin_I * Sin_I);
         Cos_R : constant D5.D := Sqrt (K);
         G     : constant D5.D :=
           (N2 - N1) * (N2 + N1) / (N2 * N2) / (Cos_R + Mu * Cos_I);
         DY    : constant D5.D := Mu * L + G * NY;
         DZ    : constant D5.D := Mu * M + G * NZ;
         Slp   : constant D5.D := DY / DZ;
         H     : constant D5.D := PY - PZ * Slp;
      begin
         return
           Ray_Pair
             (R,
              U.Real_Array (H.G),
              U.Real_Array (Slp.G),
              In_5,
              Corr,
              U.Limit_Note (In_5, Names, "nppnn"));
      end;
   end Real_Refract;

   function Trace_Ray
     (M     : U.Measured_Matrix;
      Ray_H : U.Measured;
      Ray_S : U.Measured;
      Corr  : U.Correlation := U.No_Correlation) return Ray_Output
   is
      In_6 : constant U.Measured_Array := [M.A, M.B, M.C, M.D, Ray_H, Ray_S];
      Y    : constant Real := Ray_H.Value;
      T    : constant Real := Ray_S.Value;
      R    : Ray;
   begin
      U.Check_Inputs (In_6, "m.a,m.b,m.c,m.d,ray.height,ray.slope", Corr);
      R := Plain_Ray (Trace_Ray (Plain_Matrix (M), (Y, T)));
      return
        Ray_Pair
          (R,
           [Y, T, Zero, Zero, M.A.Value, M.B.Value],
           [Zero, Zero, Y, T, M.C.Value, M.D.Value],
           In_6,
           Corr,
           (others => <>));
   end Trace_Ray;
end Ricemath_Paraxial.Matrix;
