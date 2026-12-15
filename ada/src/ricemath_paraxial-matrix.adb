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
end Ricemath_Paraxial.Matrix;
