with Ricemath_Paraxial.Dual;
with Ricemath_Paraxial.Real_Math;

package body Ricemath_Paraxial.Cardinal
  with SPARK_Mode => Off
is
   use Types;
   use Cardinal_Results, Image_Results, Matrix_Results;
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
         return Fail (E);
      end if;
      if abs M.C <= Zero then
         return Fail (None ("an afocal system has no finite cardinal points"));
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
              and then Is_Finite (V.Front_Focal_Point)
              and then Is_Finite (V.Back_Focal_Point)
              and then Is_Finite (V.Front_Principal_Point)
              and then Is_Finite (V.Back_Principal_Point)
              and then Is_Finite (V.Front_Nodal_Point)
              and then Is_Finite (V.Back_Nodal_Point))
      then
         return Fail (Nonfinite);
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
         return Fail (E);
      end if;
      Den := M.C * Object_Distance + M.D;
      if abs Den <= Zero then
         return Fail (None ("the image is at infinity"));
      end if;
      V :=
        (-(M.A * Object_Distance + M.B) / Den, (M.A * M.D - M.B * M.C) / Den);
      if not (Is_Finite (V.Distance) and then Is_Finite (V.Magnification)) then
         return Fail (Nonfinite);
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
         return Fail (E);
      end if;
      if abs Power <= Zero then
         return Fail (None ("zero power does not determine a finite matrix"));
      end if;
      R := Index_In / Index_Out;
      C := -Power / Index_Out;
      A := One - C * Back_Principal_Point;
      D := R + C * Front_Principal_Point;
      M := (A, (A * D - R) / C, C, D);
      if not Finite (M) then
         return Fail (Nonfinite);
      end if;
      return (True, No_Value, 0, 0, M);
   end Matrix_From_Cardinal;

   function Cardinal_Points
     (M                   : U.Measured_Matrix;
      Index_In, Index_Out : U.Measured;
      Corr                : U.Correlation := U.No_Correlation)
      return Cardinal_Output
   is
      Inputs : constant U.Measured_Array :=
        [M.A, M.B, M.C, M.D, Index_In, Index_Out];
      Names  : constant String := "m.a,m.b,m.c,m.d,index_in,index_out";
      A      : constant Real := M.A.Value;
      C      : constant Real := M.C.Value;
      D      : constant Real := M.D.Value;
      N1     : constant Real := Index_In.Value;
      N2     : constant Real := Index_Out.Value;
      R      : constant Real := N1 / N2;
      C2     : constant Real := C * C;
      Note   : U.Note_Value;
   begin
      U.Check_Inputs (Inputs, Names, Corr);
      Note := U.Limit_Note (Inputs, Names, "nnnnpp");
      declare
         Plain : constant Cardinal_Results.Result :=
           Cardinal_Points ((A, M.B.Value, C, D), N1, N2);
      begin
         if not Plain.Success then
            U.Raise_Error (Plain.Failure);
         end if;
         declare
            V : constant Types.Cardinal_Points := Plain.Value;
         begin
            return
              (Count                 => 6,
               Power                 =>
                 U.Make
                   (V.Power,
                    [Zero, Zero, -N2, Zero, Zero, -C],
                    Inputs,
                    Corr,
                    Note),
               Front_Focal_Point     =>
                 U.Make
                   (V.Front_Focal_Point,
                    [Zero, Zero, -D / C2, One / C, Zero, Zero],
                    Inputs,
                    Corr,
                    Note),
               Back_Focal_Point      =>
                 U.Make
                   (V.Back_Focal_Point,
                    [-(One / C), Zero, A / C2, Zero, Zero, Zero],
                    Inputs,
                    Corr,
                    Note),
               Front_Principal_Point =>
                 U.Make
                   (V.Front_Principal_Point,
                    [Zero,
                     Zero,
                     -((D - R) / C2),
                     One / C,
                     -((One / N2) / C),
                     (N1 / (N2 * N2)) / C],
                    Inputs,
                    Corr,
                    Note),
               Back_Principal_Point  =>
                 U.Make
                   (V.Back_Principal_Point,
                    [-(One / C), Zero, -((One - A) / C2), Zero, Zero, Zero],
                    Inputs,
                    Corr,
                    Note),
               Front_Nodal_Point     =>
                 U.Make
                   (V.Front_Nodal_Point,
                    [Zero, Zero, -((D - One) / C2), One / C, Zero, Zero],
                    Inputs,
                    Corr,
                    Note),
               Back_Nodal_Point      =>
                 U.Make
                   (V.Back_Nodal_Point,
                    [-(One / C),
                     Zero,
                     -((R - A) / C2),
                     Zero,
                     (One / N2) / C,
                     -((N1 / (N2 * N2)) / C)],
                    Inputs,
                    Corr,
                    Note));
         end;
      end;
   end Cardinal_Points;

   function Matrix_From_Cardinal
     (Power, Front_Principal_Point, Back_Principal_Point, Index_In, Index_Out :
        U.Measured;
      Corr                                                                    :
        U.Correlation := U.No_Correlation) return U.Matrix_Output
   is
      Inputs     : constant U.Measured_Array :=
        [Power,
         Front_Principal_Point,
         Back_Principal_Point,
         Index_In,
         Index_Out];
      Names      : constant String :=
        "power,front_principal_point,back_principal_point,index_in,index_out";
      P          : constant Real := Power.Value;
      H1         : constant Real := Front_Principal_Point.Value;
      H2         : constant Real := Back_Principal_Point.Value;
      N1         : constant Real := Index_In.Value;
      N2         : constant Real := Index_Out.Value;
      Plain      : constant Matrix_Results.Result :=
        Matrix_From_Cardinal (P, H1, H2, N1, N2);
      R          : constant Real := N1 / N2;
      C          : constant Real := -P / N2;
      A          : constant Real := One - C * H2;
      D          : constant Real := R + C * H1;
      --  Derivatives of r and c with respect to the inputs.
      DR         : constant U.Real_Array (1 .. 5) :=
        [Zero, Zero, Zero, One / N2, -N1 / (N2 * N2)];
      DC         : constant U.Real_Array (1 .. 5) :=
        [-One / N2, Zero, Zero, Zero, P / (N2 * N2)];
      DA, DD, DB : U.Real_Array (1 .. 5);
   begin
      U.Check_Inputs (Inputs, Names, Corr);
      if not Plain.Success then
         U.Raise_Error (Plain.Failure);
      end if;
      for I in 1 .. 5 loop
         DA (I) := -(DC (I) * H2);
         DD (I) := DR (I) + DC (I) * H1;
      end loop;
      DA (3) := DA (3) - C;
      DD (2) := DD (2) + C;
      for I in 1 .. 5 loop
         DB (I) :=
           (((DA (I) * D + A * DD (I) - DR (I)) * C) - (A * D - R) * DC (I))
           / (C * C);
      end loop;
      return
        U.Make_Matrix
          (Plain.Value,
           DA,
           DB,
           DC,
           DD,
           Inputs,
           Corr,
           U.Limit_Note (Inputs, Names, "nnnpp"));
   end Matrix_From_Cardinal;

   package D5 is new Ricemath_Paraxial.Dual (Real, Types, 5);

   function System_Image
     (M               : U.Measured_Matrix;
      Object_Distance : U.Measured;
      Corr            : U.Correlation := U.No_Correlation) return Image_Output
   is
      use D5;
      In_5 : constant U.Measured_Array :=
        [M.A, M.B, M.C, M.D, Object_Distance];
      R    : constant Image_Results.Result :=
        System_Image
          ((M.A.Value, M.B.Value, M.C.Value, M.D.Value),
           Object_Distance.Value);
   begin
      U.Check_Inputs (In_5, "m.a,m.b,m.c,m.d,object_distance", Corr);
      if not R.Success then
         U.Raise_Error (R.Failure);
      end if;
      declare
         A        : constant D5.D := Input (M.A.Value, 1);
         B        : constant D5.D := Input (M.B.Value, 2);
         C        : constant D5.D := Input (M.C.Value, 3);
         Dd       : constant D5.D := Input (M.D.Value, 4);
         S0       : constant D5.D := Input (Object_Distance.Value, 5);
         Den      : constant D5.D := C * S0 + Dd;
         Dist     : constant D5.D := -(A * S0 + B) / Den;
         Mag      : constant D5.D := (A * Dd - B * C) / Den;
         Dist_Out : constant U.Output :=
           U.Field
             (R.Value.Distance,
              U.Real_Array (Dist.G),
              In_5,
              Corr,
              (others => <>));
         MO       : constant U.Output :=
           U.Field
             (R.Value.Magnification,
              U.Real_Array (Mag.G),
              In_5,
              Corr,
              (others => <>));
      begin
         return (5, Dist_Out, MO);
      end;
   end System_Image;
end Ricemath_Paraxial.Cardinal;
