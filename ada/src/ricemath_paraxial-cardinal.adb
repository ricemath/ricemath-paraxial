package body Ricemath_Paraxial.Cardinal
  with SPARK_Mode => Off
is
   use Types;
   function Invalid (Name, Reason : String) return Error
   is ((Invalid_Input, Name'Length, Reason'Length, Reason, Name));
   function Positive_Fault (Name : String; V : Real) return Error
   is (Invalid
         (Name,
          (if Is_Finite (V)
           then "must be greater than 0"
           else "must be finite")));
   function None (Reason : String) return Error
   is ((No_Value, 0, Reason'Length, Reason));
   Nonfinite : constant Error :=
     None ("a field of the result is not a finite value of the type");
   function Finite (M : Ray_Matrix) return Boolean
   is (Is_Finite (M.A)
       and Is_Finite (M.B)
       and Is_Finite (M.C)
       and Is_Finite (M.D));
   function Cardinal_Points
     (M : Ray_Matrix; Index_In, Index_Out : Real)
      return Cardinal_Results.Result
   is
      R : Real;
      V : Types.Cardinal_Points;
   begin
      if not Finite (M) then
         return
           Cardinal_Results.Fail
             (Invalid ("m", "each element must be finite"));
      end if;
      if not (Is_Finite (Index_In) and Index_In > Zero) then
         return Cardinal_Results.Fail (Positive_Fault ("index_in", Index_In));
      end if;
      if not (Is_Finite (Index_Out) and Index_Out > Zero) then
         return
           Cardinal_Results.Fail (Positive_Fault ("index_out", Index_Out));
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
   begin
      if not Finite (M) then
         return
           Image_Results.Fail (Invalid ("m", "each element must be finite"));
      end if;
      if not Is_Finite (Object_Distance) then
         return
           Image_Results.Fail (Invalid ("object_distance", "must be finite"));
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
   begin
      if not Is_Finite (Power) then
         return Matrix_Results.Fail (Invalid ("power", "must be finite"));
      end if;
      if not Is_Finite (Front_Principal_Point) then
         return
           Matrix_Results.Fail
             (Invalid ("front_principal_point", "must be finite"));
      end if;
      if not Is_Finite (Back_Principal_Point) then
         return
           Matrix_Results.Fail
             (Invalid ("back_principal_point", "must be finite"));
      end if;
      if not (Is_Finite (Index_In) and Index_In > Zero) then
         return Matrix_Results.Fail (Positive_Fault ("index_in", Index_In));
      end if;
      if not (Is_Finite (Index_Out) and Index_Out > Zero) then
         return Matrix_Results.Fail (Positive_Fault ("index_out", Index_Out));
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
