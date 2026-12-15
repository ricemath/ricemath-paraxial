with Ricemath_Paraxial.Real_Math;
--  IEEE floating arithmetic is outside SPARK.

package body Ricemath_Paraxial.Lens
  with SPARK_Mode => Off
is
   use Types;
   use Scalar_Results, Matrix_Results, Image_Results, Power_Results;
   package Math is new Real_Math (Real, Types);
   use Math;
   Nonfinite : constant Error :=
     None ("a field of the result is not a finite value of the type");
   function Nonzero (Name : String; V : Real) return Error;
   function Nonzero (Name : String; V : Real) return Error
   is (Check (Name, V, False)
       or (if abs V <= Zero
           then Invalid (Name, "must not be 0")
           else None ("")));
   function Check_Lens (C1, C2, Thickness, N, N0 : Real) return Error;
   function Check_Lens (C1, C2, Thickness, N, N0 : Real) return Error
   is (Check ("curvature_1", C1, False)
       or Check ("curvature_2", C2, False)
       or Check ("thickness", Thickness, False)
       or (if Thickness < Zero
           then Invalid ("thickness", "must be at least 0")
           else None (""))
       or Check ("lens_index", N)
       or Check ("medium_index", N0));
   function Scalar (E : Error; V : Real) return Scalar_Results.Result;
   function Scalar (E : Error; V : Real) return Scalar_Results.Result
   is (if E.Reason_Length > 0
       then Fail (E)
       elsif Is_Finite (V)
       then (True, No_Value, 0, 0, V)
       else Fail (None ("the result is not a finite value of the type")));
   function Thick_Lens_Matrix
     (Curvature_1, Curvature_2, Thickness, Lens_Index, Medium_Index : Real)
      return Matrix_Results.Result
   is
      E         : constant Error :=
        Check_Lens
          (Curvature_1, Curvature_2, Thickness, Lens_Index, Medium_Index);
      P1, P2, P : Real;
      M         : Ray_Matrix;
   begin
      if E.Reason_Length > 0 then
         return Fail (E);
      end if;
      P1 := (Lens_Index - Medium_Index) * Curvature_1;
      P2 := (Medium_Index - Lens_Index) * Curvature_2;
      P := (P1 + P2) - ((Thickness * P1) * P2) / Lens_Index;
      M :=
        (One - (Thickness * P1) / Lens_Index,
         (Thickness * Medium_Index) / Lens_Index,
         -(P / Medium_Index),
         One - (Thickness * P2) / Lens_Index);
      if not Finite (M) then
         return Fail (Nonfinite);
      end if;
      return (True, No_Value, 0, 0, M);
   end Thick_Lens_Matrix;
   function Thick_Lens_Focal_Length
     (Curvature_1, Curvature_2, Thickness, Lens_Index, Medium_Index : Real)
      return Scalar_Results.Result
   is
      E         : constant Error :=
        Check_Lens
          (Curvature_1, Curvature_2, Thickness, Lens_Index, Medium_Index);
      P1, P2, P : Real;
   begin
      if E.Reason_Length > 0 then
         return Fail (E);
      end if;
      P1 := (Lens_Index - Medium_Index) * Curvature_1;
      P2 := (Medium_Index - Lens_Index) * Curvature_2;
      P := (P1 + P2) - ((Thickness * P1) * P2) / Lens_Index;
      return Scalar (E, Medium_Index / P);
   end Thick_Lens_Focal_Length;
   function Thin_Lens_Image
     (Focal_Length, Object_Distance : Real) return Image_Results.Result
   is
      E : constant Error :=
        Nonzero ("focal_length", Focal_Length)
        or Check ("object_distance", Object_Distance, False);
      V : Image;
   begin
      if E.Reason_Length > 0 then
         return Fail (E);
      end if;
      V.Distance :=
        (if abs Object_Distance >= abs Focal_Length
         then Focal_Length / (One - Focal_Length / Object_Distance)
         else Object_Distance / (Object_Distance / Focal_Length - One));
      V.Magnification := Focal_Length / (Focal_Length - Object_Distance);
      if not (Is_Finite (V.Distance) and Is_Finite (V.Magnification)) then
         return Fail (Nonfinite);
      end if;
      return (True, No_Value, 0, 0, V);
   end Thin_Lens_Image;
   function Abbe_Number
     (Index_D, Index_F, Index_C : Real) return Scalar_Results.Result
   is
      E : constant Error :=
        Check ("index_d", Index_D)
        or Check ("index_f", Index_F)
        or Check ("index_c", Index_C);
   begin
      if E.Reason_Length > 0 then
         return Fail (E);
      end if;
      return
        Scalar
          (Nonzero ("index_c", Index_F - Index_C),
           (Index_D - One) / (Index_F - Index_C));
   end Abbe_Number;
   function Partial_Dispersion
     (Index_Short, Index_Long, Index_F, Index_C : Real)
      return Scalar_Results.Result
   is
      E : constant Error :=
        Check ("index_short", Index_Short)
        or Check ("index_long", Index_Long)
        or Check ("index_f", Index_F)
        or Check ("index_c", Index_C);
   begin
      if E.Reason_Length > 0 then
         return Fail (E);
      end if;
      return
        Scalar
          (Nonzero ("index_c", Index_F - Index_C),
           (Index_Short - Index_Long) / (Index_F - Index_C));
   end Partial_Dispersion;
   function Axial_Colour
     (Focal_Length, Abbe : Real) return Scalar_Results.Result
   is
      E : constant Error :=
        Nonzero ("focal_length", Focal_Length) or Nonzero ("abbe", Abbe);
   begin
      if E.Reason_Length > 0 then
         return Fail (E);
      end if;
      return Scalar (E, Focal_Length / Abbe);
   end Axial_Colour;
   function Different (V1, V2 : Real) return Error;
   function Different (V1, V2 : Real) return Error
   is (if abs (V1 - V2) <= Zero
       then Invalid ("abbe_2", "must differ from abbe_1")
       else None (""));
   function Achromat_Powers
     (Power, Abbe_1, Abbe_2 : Real) return Power_Results.Result
   is
      E : constant Error :=
        Nonzero ("power", Power)
        or Nonzero ("abbe_1", Abbe_1)
        or Nonzero ("abbe_2", Abbe_2)
        or Different (Abbe_1, Abbe_2);
      V : Powers;
   begin
      if E.Reason_Length > 0 then
         return Fail (E);
      end if;
      V :=
        (Power * Abbe_1 / (Abbe_1 - Abbe_2),
         -Power * Abbe_2 / (Abbe_1 - Abbe_2));
      if not (Is_Finite (V.First) and Is_Finite (V.Second)) then
         return Fail (Nonfinite);
      end if;
      return (True, No_Value, 0, 0, V);
   end Achromat_Powers;
   function Secondary_Spectrum
     (Focal_Length, Partial_1, Abbe_1, Partial_2, Abbe_2 : Real)
      return Scalar_Results.Result
   is
      E : constant Error :=
        Nonzero ("focal_length", Focal_Length)
        or Check ("partial_1", Partial_1, False)
        or Nonzero ("abbe_1", Abbe_1)
        or Check ("partial_2", Partial_2, False)
        or Nonzero ("abbe_2", Abbe_2)
        or Different (Abbe_1, Abbe_2);
   begin
      if E.Reason_Length > 0 then
         return Fail (E);
      end if;
      return
        Scalar (E, Focal_Length * (Partial_1 - Partial_2) / (Abbe_1 - Abbe_2));
   end Secondary_Spectrum;
end Ricemath_Paraxial.Lens;
