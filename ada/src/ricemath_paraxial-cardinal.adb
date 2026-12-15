with Ricemath_Paraxial.Real_Math;

package body Ricemath_Paraxial.Cardinal
  with SPARK_Mode => Off
is
   use Types;
   package Math is new Real_Math (Real, Types);
   use Math;
   Nonfinite : constant Error :=
     None ("a field of the result is not a finite value of the type");
   function Cardinal_Points
     (M : Ray_Matrix; Index_In, Index_Out : Real)
      return Cardinal_Results.Result
   is
      R : Real;
      V : Types.Cardinal_Points;
      E : constant Error :=
        Check_Matrix (M)
        or Check ("index_in", Index_In)
        or Check ("index_out", Index_Out);
   begin
      if E.Reason_Length > 0 then
         return Cardinal_Results.Fail (E);
      end if;
      if abs M.C <= Zero then
         return
           Cardinal_Results.Fail
             (None ("an afocal system has no finite cardinal points"));
      end if;
      R := Index_In / Index_Out;
      V :=
        (-(Index_Out * M.C),
         M.D / M.C,
         -(M.A / M.C),
         (M.D - R) / M.C,
         (One - M.A) / M.C,
         (M.D - One) / M.C,
         (R - M.A) / M.C);
      if not (Is_Finite (V.Power)
              and Is_Finite (V.Front_Focal_Point)
              and Is_Finite (V.Back_Focal_Point)
              and Is_Finite (V.Front_Principal_Point)
              and Is_Finite (V.Back_Principal_Point)
              and Is_Finite (V.Front_Nodal_Point)
              and Is_Finite (V.Back_Nodal_Point))
      then
         return Cardinal_Results.Fail (Nonfinite);
      end if;
      return (True, No_Value, 0, 0, V);
   end Cardinal_Points;
   function System_Image
     (M : Ray_Matrix; Object_Distance : Real) return Image_Results.Result
   is
      Den : Real;
      V   : Image;
      E   : constant Error :=
        Check_Matrix (M) or Check ("object_distance", Object_Distance, False);
   begin
      if E.Reason_Length > 0 then
         return Image_Results.Fail (E);
      end if;
      Den := M.C * Object_Distance + M.D;
      if abs Den <= Zero then
         return Image_Results.Fail (None ("the image is at infinity"));
      end if;
      V :=
        (-(M.A * Object_Distance + M.B) / Den, (M.A * M.D - M.B * M.C) / Den);
      if not (Is_Finite (V.Distance) and Is_Finite (V.Magnification)) then
         return Image_Results.Fail (Nonfinite);
      end if;
      return (True, No_Value, 0, 0, V);
   end System_Image;
   function Matrix_From_Cardinal
     (Power, Front_Principal_Point, Back_Principal_Point, Index_In, Index_Out :
        Real) return Matrix_Results.Result
   is
      R, C, A, D : Real;
      M          : Ray_Matrix;
      E          : constant Error :=
        Check ("power", Power, False)
        or Check ("front_principal_point", Front_Principal_Point, False)
        or Check ("back_principal_point", Back_Principal_Point, False)
        or Check ("index_in", Index_In)
        or Check ("index_out", Index_Out);
   begin
      if E.Reason_Length > 0 then
         return Matrix_Results.Fail (E);
      end if;
      if abs Power <= Zero then
         return
           Matrix_Results.Fail
             (None ("zero power does not determine a finite matrix"));
      end if;
      R := Index_In / Index_Out;
      C := -Power / Index_Out;
      A := One - C * Back_Principal_Point;
      D := R + C * Front_Principal_Point;
      M := (A, (A * D - R) / C, C, D);
      if not Finite (M) then
         return Matrix_Results.Fail (Nonfinite);
      end if;
      return (True, No_Value, 0, 0, M);
   end Matrix_From_Cardinal;
end Ricemath_Paraxial.Cardinal;
