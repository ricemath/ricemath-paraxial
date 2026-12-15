package body Ricemath_Paraxial.Cardinal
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
   function Bad_C is new Failure (Types.Cardinal_Points, Cardinal_Results);
   function Bad_I is new Failure (Image, Image_Results);
   function Bad_M is new Failure (Ray_Matrix, Matrix_Results);
   function Cardinal_Points
     (M : Ray_Matrix; Index_In, Index_Out : Real)
      return Cardinal_Results.Result
   is
      R : Real;
      V : Types.Cardinal_Points;
   begin
      if not Finite (M) then
         return Bad_C (Invalid ("m", "each element must be finite"));
      end if;
      if not Is_Finite (Index_In) then
         return Bad_C (Invalid ("index_in", "must be finite"));
      end if;
      if Index_In <= Zero then
         return Bad_C (Invalid ("index_in", "must be greater than 0"));
      end if;
      if not Is_Finite (Index_Out) then
         return Bad_C (Invalid ("index_out", "must be finite"));
      end if;
      if Index_Out <= Zero then
         return Bad_C (Invalid ("index_out", "must be greater than 0"));
      end if;
      if abs M.C <= Zero then
         return
           Bad_C (None ("an afocal system has no finite cardinal points"));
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
         return Bad_C (Nonfinite);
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
         return Bad_I (Invalid ("m", "each element must be finite"));
      end if;
      if not Is_Finite (Object_Distance) then
         return Bad_I (Invalid ("object_distance", "must be finite"));
      end if;
      Den := M.C * Object_Distance + M.D;
      if abs Den <= Zero then
         return Bad_I (None ("the image is at infinity"));
      end if;
      V :=
        (-(M.A * Object_Distance + M.B) / Den, (M.A * M.D - M.B * M.C) / Den);
      if not (Is_Finite (V.Distance) and Is_Finite (V.Magnification)) then
         return Bad_I (Nonfinite);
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
         return Bad_M (Invalid ("power", "must be finite"));
      end if;
      if not Is_Finite (Front_Principal_Point) then
         return Bad_M (Invalid ("front_principal_point", "must be finite"));
      end if;
      if not Is_Finite (Back_Principal_Point) then
         return Bad_M (Invalid ("back_principal_point", "must be finite"));
      end if;
      if not Is_Finite (Index_In) then
         return Bad_M (Invalid ("index_in", "must be finite"));
      end if;
      if Index_In <= Zero then
         return Bad_M (Invalid ("index_in", "must be greater than 0"));
      end if;
      if not Is_Finite (Index_Out) then
         return Bad_M (Invalid ("index_out", "must be finite"));
      end if;
      if Index_Out <= Zero then
         return Bad_M (Invalid ("index_out", "must be greater than 0"));
      end if;
      if abs Power <= Zero then
         return Bad_M (None ("zero power does not determine a finite matrix"));
      end if;
      R := Index_In / Index_Out;
      C := -Power / Index_Out;
      A := One - C * Back_Principal_Point;
      D := R + C * Front_Principal_Point;
      M := (A, (A * D - R) / C, C, D);
      if not Finite (M) then
         return Bad_M (Nonfinite);
      end if;
      return (True, No_Value, 0, 0, M);
   end Matrix_From_Cardinal;
end Ricemath_Paraxial.Cardinal;
