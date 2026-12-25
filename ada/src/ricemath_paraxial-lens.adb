with Ricemath_Paraxial.Dual;
package body Ricemath_Paraxial.Lens
  with SPARK_Mode => Off
is
   --  IEEE floating arithmetic is outside SPARK.
   use Types;
   use Scalar_Results, Matrix_Results, Image_Results, Power_Results;
   use Math;
   Nonfinite : constant Error :=
     None ("a field of the result is not a finite value of the type");
   function Nonzero (Name : String; V : Real) return Error
   is (Check (Name, V, False)
       or (if abs V <= Zero
           then Invalid (Name, "must not be 0")
           else None ("")));
   function Check_Lens (C1, C2, Thickness, N, N0 : Real) return Error
   is (Check ("curvature_1", C1, False)
       or Check ("curvature_2", C2, False)
       or Check ("thickness", Thickness, False)
       or (if Thickness < Zero
           then Invalid ("thickness", "must be at least 0")
           else None (""))
       or Check ("lens_index", N)
       or Check ("medium_index", N0));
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
      return
        (if Finite (M) then (True, No_Value, 0, 0, M) else Fail (Nonfinite));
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
      return Value (Medium_Index / P);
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
      return
        (if Is_Finite (V.Distance) and Is_Finite (V.Magnification)
         then (True, No_Value, 0, 0, V)
         else Fail (Nonfinite));
   end Thin_Lens_Image;
   function Abbe_Number
     (Index_D, Index_F, Index_C : Real) return Scalar_Results.Result
   is (declare
         E : constant Error :=
           Check ("index_d", Index_D)
           or Check ("index_f", Index_F)
           or Check ("index_c", Index_C)
           or Nonzero ("index_c", Index_F - Index_C);
       begin
         (if E.Reason_Length > 0
          then Fail (E)
          else Value ((Index_D - One) / (Index_F - Index_C))));
   function Partial_Dispersion
     (Index_Short, Index_Long, Index_F, Index_C : Real)
      return Scalar_Results.Result
   is (declare
         E : constant Error :=
           Check ("index_short", Index_Short)
           or Check ("index_long", Index_Long)
           or Check ("index_f", Index_F)
           or Check ("index_c", Index_C)
           or Nonzero ("index_c", Index_F - Index_C);
       begin
         (if E.Reason_Length > 0
          then Fail (E)
          else Value ((Index_Short - Index_Long) / (Index_F - Index_C))));
   function Axial_Colour
     (Focal_Length, Abbe : Real) return Scalar_Results.Result
   is (declare
         E : constant Error :=
           Nonzero ("focal_length", Focal_Length) or Nonzero ("abbe", Abbe);
       begin
         (if E.Reason_Length > 0
          then Fail (E)
          else Value (Focal_Length / Abbe)));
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
      return
        (if Is_Finite (V.P1) and Is_Finite (V.P2)
         then (True, No_Value, 0, 0, V)
         else Fail (Nonfinite));
   end Achromat_Powers;
   function Secondary_Spectrum
     (Focal_Length, Partial_1, Abbe_1, Partial_2, Abbe_2 : Real)
      return Scalar_Results.Result
   is (declare
         E : constant Error :=
           Nonzero ("focal_length", Focal_Length)
           or Check ("partial_1", Partial_1, False)
           or Nonzero ("abbe_1", Abbe_1)
           or Check ("partial_2", Partial_2, False)
           or Nonzero ("abbe_2", Abbe_2)
           or Different (Abbe_1, Abbe_2);
       begin
         (if E.Reason_Length > 0
          then Fail (E)
          else
            Value
              (Focal_Length * (Partial_1 - Partial_2) / (Abbe_1 - Abbe_2))));

   --  Uncertain overloads. The value is the plain result, so the bits agree.
   function Plain (R : Scalar_Results.Result) return Real;
   function Plain (R : Scalar_Results.Result) return Real is
   begin
      if not R.Success then
         U.Raise_Error (R.Failure);
      end if;
      return R.Value;
   end Plain;

   function Abbe_Number
     (Index_D, Index_F, Index_C : U.Measured;
      Corr                      : U.Correlation := U.No_Correlation)
      return U.Output
   is
      In_3  : constant U.Measured_Array := [Index_D, Index_F, Index_C];
      Names : constant String := "index_d,index_f,index_c";
      V     : Real;
   begin
      U.Check_Inputs (In_3, Names, Corr);
      V := Plain (Abbe_Number (Index_D.Value, Index_F.Value, Index_C.Value));
      U.Check_Pole (U.Difference (In_3, Corr, 2, 3), "index_f - index_c");
      declare
         D : constant Real := Index_F.Value - Index_C.Value;
      begin
         return
           U.Make
             (V,
              [One / D, -V / D, V / D],
              In_3,
              Corr,
              U.Limit_Note (In_3, Names, "ppp"));
      end;
   end Abbe_Number;

   function Partial_Dispersion
     (Index_Short, Index_Long, Index_F, Index_C : U.Measured;
      Corr                                      : U.Correlation :=
        U.No_Correlation) return U.Output
   is
      In_4  : constant U.Measured_Array :=
        [Index_Short, Index_Long, Index_F, Index_C];
      Names : constant String := "index_short,index_long,index_f,index_c";
      V     : Real;
   begin
      U.Check_Inputs (In_4, Names, Corr);
      V :=
        Plain
          (Partial_Dispersion
             (Index_Short.Value,
              Index_Long.Value,
              Index_F.Value,
              Index_C.Value));
      U.Check_Pole (U.Difference (In_4, Corr, 3, 4), "index_f - index_c");
      declare
         D : constant Real := Index_F.Value - Index_C.Value;
      begin
         return
           U.Make
             (V,
              [One / D, -One / D, -V / D, V / D],
              In_4,
              Corr,
              U.Limit_Note (In_4, Names, "pppp"));
      end;
   end Partial_Dispersion;

   function Axial_Colour
     (Focal_Length, Abbe : U.Measured;
      Corr               : U.Correlation := U.No_Correlation) return U.Output
   is
      In_2  : constant U.Measured_Array := [Focal_Length, Abbe];
      Names : constant String := "focal_length,abbe";
      V     : Real;
   begin
      U.Check_Inputs (In_2, Names, Corr);
      V := Plain (Axial_Colour (Focal_Length.Value, Abbe.Value));
      U.Check_Pole (Abbe, "abbe");
      return
        U.Make
          (V,
           [One / Abbe.Value, -V / Abbe.Value],
           In_2,
           Corr,
           U.Limit_Note (In_2, Names, "nn"));
   end Axial_Colour;

   function Secondary_Spectrum
     (Focal_Length, Partial_1, Abbe_1, Partial_2, Abbe_2 : U.Measured;
      Corr                                               : U.Correlation :=
        U.No_Correlation) return U.Output
   is
      In_5  : constant U.Measured_Array :=
        [Focal_Length, Partial_1, Abbe_1, Partial_2, Abbe_2];
      Names : constant String :=
        "focal_length,partial_1,abbe_1,partial_2,abbe_2";
      V     : Real;
   begin
      U.Check_Inputs (In_5, Names, Corr);
      V :=
        Plain
          (Secondary_Spectrum
             (Focal_Length.Value,
              Partial_1.Value,
              Abbe_1.Value,
              Partial_2.Value,
              Abbe_2.Value));
      U.Check_Pole (U.Difference (In_5, Corr, 3, 5), "abbe_1 - abbe_2");
      declare
         Q : constant Real := Abbe_1.Value - Abbe_2.Value;
         F : constant Real := Focal_Length.Value;
      begin
         return
           U.Make
             (V,
              [(Partial_1.Value - Partial_2.Value) / Q,
               F / Q,
               -V / Q,
               -F / Q,
               V / Q],
              In_5,
              Corr,
              U.Limit_Note (In_5, Names, "nnnnn"));
      end;
   end Secondary_Spectrum;

   function Achromat_Powers
     (Power, Abbe_1, Abbe_2 : U.Measured;
      Corr                  : U.Correlation := U.No_Correlation)
      return Power_Outputs
   is
      In_3  : constant U.Measured_Array := [Power, Abbe_1, Abbe_2];
      Names : constant String := "power,abbe_1,abbe_2";
      R     : constant Power_Results.Result :=
        Achromat_Powers (Power.Value, Abbe_1.Value, Abbe_2.Value);
      P     : constant Real := Power.Value;
      A1    : constant Real := Abbe_1.Value;
      A2    : constant Real := Abbe_2.Value;
   begin
      U.Check_Inputs (In_3, Names, Corr);
      if not R.Success then
         U.Raise_Error (R.Failure);
      end if;
      U.Check_Pole (U.Difference (In_3, Corr, 2, 3), "abbe_1 - abbe_2");
      declare
         D    : constant Real := A1 - A2;
         D2   : constant Real := D * D;
         Note : constant U.Note_Value := U.Limit_Note (In_3, Names, "nnn");
      begin
         return
           (3,
            U.Make
              (R.Value.P1,
               [A1 / D, -P * A2 / D2, P * A1 / D2],
               In_3,
               Corr,
               Note),
            U.Make
              (R.Value.P2,
               [-A2 / D, P * A2 / D2, -P * A1 / D2],
               In_3,
               Corr,
               Note));
      end;
   end Achromat_Powers;

   package D5 is new Ricemath_Paraxial.Dual (Real, Types, 5);
   Lens_Names : constant String :=
     "curvature_1,curvature_2,thickness,lens_index,medium_index";

   --  P1, P2 and the power P of a thick lens, with their gradients.
   type Lens_Terms is record
      P1, P2, P, N, N0, T : D5.D;
   end record;
   function Terms_Of
     (X : U.Measured_Array) return Lens_Terms;
   function Terms_Of (X : U.Measured_Array) return Lens_Terms is
      use D5;
      C1 : constant D5.D := Input (X (X'First).Value, 1);
      C2 : constant D5.D := Input (X (X'First + 1).Value, 2);
      T  : constant D5.D := Input (X (X'First + 2).Value, 3);
      N  : constant D5.D := Input (X (X'First + 3).Value, 4);
      N0 : constant D5.D := Input (X (X'First + 4).Value, 5);
      P1 : constant D5.D := (N - N0) * C1;
      P2 : constant D5.D := (N0 - N) * C2;
   begin
      return (P1, P2, (P1 + P2) - (T * P1) * P2 / N, N, N0, T);
   end Terms_Of;

   function Thick_Lens_Matrix
     (Curvature_1, Curvature_2, Thickness, Lens_Index, Medium_Index :
        U.Measured;
      Corr : U.Correlation := U.No_Correlation) return U.Matrix_Output
   is
      use D5;
      In_5 : constant U.Measured_Array :=
        [Curvature_1, Curvature_2, Thickness, Lens_Index, Medium_Index];
   begin
      U.Check_Inputs (In_5, Lens_Names, Corr);
      declare
         R   : constant Matrix_Results.Result :=
           Thick_Lens_Matrix
             (Curvature_1.Value,
              Curvature_2.Value,
              Thickness.Value,
              Lens_Index.Value,
              Medium_Index.Value);
         L   : constant Lens_Terms := Terms_Of (In_5);
         One_D : constant D5.D := Constant_Of (One);
         A   : constant D5.D := One_D - L.T * L.P1 / L.N;
         B   : constant D5.D := L.T * L.N0 / L.N;
         C   : constant D5.D := -L.P / L.N0;
         Dd  : constant D5.D := One_D - L.T * L.P2 / L.N;
      begin
         if not R.Success then
            U.Raise_Error (R.Failure);
         end if;
         return
           U.Make_Matrix
             (R.Value,
              U.Real_Array (A.G),
              U.Real_Array (B.G),
              U.Real_Array (C.G),
              U.Real_Array (Dd.G),
              In_5,
              Corr,
              U.Limit_Note (In_5, Lens_Names, "nnppp"));
      end;
   end Thick_Lens_Matrix;

   function Thick_Lens_Focal_Length
     (Curvature_1, Curvature_2, Thickness, Lens_Index, Medium_Index :
        U.Measured;
      Corr : U.Correlation := U.No_Correlation) return U.Output
   is
      use D5;
      In_5 : constant U.Measured_Array :=
        [Curvature_1, Curvature_2, Thickness, Lens_Index, Medium_Index];
   begin
      U.Check_Inputs (In_5, Lens_Names, Corr);
      declare
         R : constant Scalar_Results.Result :=
           Thick_Lens_Focal_Length
             (Curvature_1.Value,
              Curvature_2.Value,
              Thickness.Value,
              Lens_Index.Value,
              Medium_Index.Value);
         L : constant Lens_Terms := Terms_Of (In_5);
         F : constant D5.D := L.N0 / L.P;
      begin
         if not R.Success then
            U.Raise_Error (R.Failure);
         end if;
         U.Check_Pole
           ((L.P.V,
             U.Make
               (L.P.V, U.Real_Array (L.P.G), In_5, Corr, (others => <>))
               .Std_Dev),
            "power");
         return
           U.Field
             (R.Value,
              U.Real_Array (F.G),
              In_5,
              Corr,
              U.Limit_Note (In_5, Lens_Names, "nnppp"));
      end;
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
      return
        (if Is_Finite (V.Distance) and Is_Finite (V.Magnification)
         then (True, No_Value, 0, 0, V)
         else Fail (Nonfinite));
   end Thin_Lens_Image;
   function Abbe_Number
     (Index_D, Index_F, Index_C : Real) return Scalar_Results.Result
   is (declare
         E : constant Error :=
           Check ("index_d", Index_D)
           or Check ("index_f", Index_F)
           or Check ("index_c", Index_C)
           or Nonzero ("index_c", Index_F - Index_C);
       begin
         (if E.Reason_Length > 0
          then Fail (E)
          else Value ((Index_D - One) / (Index_F - Index_C))));
   function Partial_Dispersion
     (Index_Short, Index_Long, Index_F, Index_C : Real)
      return Scalar_Results.Result
   is (declare
         E : constant Error :=
           Check ("index_short", Index_Short)
           or Check ("index_long", Index_Long)
           or Check ("index_f", Index_F)
           or Check ("index_c", Index_C)
           or Nonzero ("index_c", Index_F - Index_C);
       begin
         (if E.Reason_Length > 0
          then Fail (E)
          else Value ((Index_Short - Index_Long) / (Index_F - Index_C))));
   function Axial_Colour
     (Focal_Length, Abbe : Real) return Scalar_Results.Result
   is (declare
         E : constant Error :=
           Nonzero ("focal_length", Focal_Length) or Nonzero ("abbe", Abbe);
       begin
         (if E.Reason_Length > 0
          then Fail (E)
          else Value (Focal_Length / Abbe)));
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
      return
        (if Is_Finite (V.P1) and Is_Finite (V.P2)
         then (True, No_Value, 0, 0, V)
         else Fail (Nonfinite));
   end Achromat_Powers;
   function Secondary_Spectrum
     (Focal_Length, Partial_1, Abbe_1, Partial_2, Abbe_2 : Real)
      return Scalar_Results.Result
   is (declare
         E : constant Error :=
           Nonzero ("focal_length", Focal_Length)
           or Check ("partial_1", Partial_1, False)
           or Nonzero ("abbe_1", Abbe_1)
           or Check ("partial_2", Partial_2, False)
           or Nonzero ("abbe_2", Abbe_2)
           or Different (Abbe_1, Abbe_2);
       begin
         (if E.Reason_Length > 0
          then Fail (E)
          else
            Value
              (Focal_Length * (Partial_1 - Partial_2) / (Abbe_1 - Abbe_2))));

   --  Uncertain overloads. The value is the plain result, so the bits agree.
   function Plain (R : Scalar_Results.Result) return Real;
   function Plain (R : Scalar_Results.Result) return Real is
   begin
      if not R.Success then
         U.Raise_Error (R.Failure);
      end if;
      return R.Value;
   end Plain;

   function Abbe_Number
     (Index_D, Index_F, Index_C : U.Measured;
      Corr                      : U.Correlation := U.No_Correlation)
      return U.Output
   is
      In_3  : constant U.Measured_Array := [Index_D, Index_F, Index_C];
      Names : constant String := "index_d,index_f,index_c";
      V     : Real;
   begin
      U.Check_Inputs (In_3, Names, Corr);
      V := Plain (Abbe_Number (Index_D.Value, Index_F.Value, Index_C.Value));
      U.Check_Pole (U.Difference (In_3, Corr, 2, 3), "index_f - index_c");
      declare
         D : constant Real := Index_F.Value - Index_C.Value;
      begin
         return
           U.Make
             (V,
              [One / D, -V / D, V / D],
              In_3,
              Corr,
              U.Limit_Note (In_3, Names, "ppp"));
      end;
   end Abbe_Number;

   function Partial_Dispersion
     (Index_Short, Index_Long, Index_F, Index_C : U.Measured;
      Corr                                      : U.Correlation :=
        U.No_Correlation) return U.Output
   is
      In_4  : constant U.Measured_Array :=
        [Index_Short, Index_Long, Index_F, Index_C];
      Names : constant String := "index_short,index_long,index_f,index_c";
      V     : Real;
   begin
      U.Check_Inputs (In_4, Names, Corr);
      V :=
        Plain
          (Partial_Dispersion
             (Index_Short.Value,
              Index_Long.Value,
              Index_F.Value,
              Index_C.Value));
      U.Check_Pole (U.Difference (In_4, Corr, 3, 4), "index_f - index_c");
      declare
         D : constant Real := Index_F.Value - Index_C.Value;
      begin
         return
           U.Make
             (V,
              [One / D, -One / D, -V / D, V / D],
              In_4,
              Corr,
              U.Limit_Note (In_4, Names, "pppp"));
      end;
   end Partial_Dispersion;

   function Axial_Colour
     (Focal_Length, Abbe : U.Measured;
      Corr               : U.Correlation := U.No_Correlation) return U.Output
   is
      In_2  : constant U.Measured_Array := [Focal_Length, Abbe];
      Names : constant String := "focal_length,abbe";
      V     : Real;
   begin
      U.Check_Inputs (In_2, Names, Corr);
      V := Plain (Axial_Colour (Focal_Length.Value, Abbe.Value));
      U.Check_Pole (Abbe, "abbe");
      return
        U.Make
          (V,
           [One / Abbe.Value, -V / Abbe.Value],
           In_2,
           Corr,
           U.Limit_Note (In_2, Names, "nn"));
   end Axial_Colour;

   function Secondary_Spectrum
     (Focal_Length, Partial_1, Abbe_1, Partial_2, Abbe_2 : U.Measured;
      Corr                                               : U.Correlation :=
        U.No_Correlation) return U.Output
   is
      In_5  : constant U.Measured_Array :=
        [Focal_Length, Partial_1, Abbe_1, Partial_2, Abbe_2];
      Names : constant String :=
        "focal_length,partial_1,abbe_1,partial_2,abbe_2";
      V     : Real;
   begin
      U.Check_Inputs (In_5, Names, Corr);
      V :=
        Plain
          (Secondary_Spectrum
             (Focal_Length.Value,
              Partial_1.Value,
              Abbe_1.Value,
              Partial_2.Value,
              Abbe_2.Value));
      U.Check_Pole (U.Difference (In_5, Corr, 3, 5), "abbe_1 - abbe_2");
      declare
         Q : constant Real := Abbe_1.Value - Abbe_2.Value;
         F : constant Real := Focal_Length.Value;
      begin
         return
           U.Make
             (V,
              [(Partial_1.Value - Partial_2.Value) / Q,
               F / Q,
               -V / Q,
               -F / Q,
               V / Q],
              In_5,
              Corr,
              U.Limit_Note (In_5, Names, "nnnnn"));
      end;
   end Secondary_Spectrum;

   function Achromat_Powers
     (Power, Abbe_1, Abbe_2 : U.Measured;
      Corr                  : U.Correlation := U.No_Correlation)
      return Power_Outputs
   is
      In_3  : constant U.Measured_Array := [Power, Abbe_1, Abbe_2];
      Names : constant String := "power,abbe_1,abbe_2";
      R     : constant Power_Results.Result :=
        Achromat_Powers (Power.Value, Abbe_1.Value, Abbe_2.Value);
      P     : constant Real := Power.Value;
      A1    : constant Real := Abbe_1.Value;
      A2    : constant Real := Abbe_2.Value;
   begin
      U.Check_Inputs (In_3, Names, Corr);
      if not R.Success then
         U.Raise_Error (R.Failure);
      end if;
      U.Check_Pole (U.Difference (In_3, Corr, 2, 3), "abbe_1 - abbe_2");
      declare
         D    : constant Real := A1 - A2;
         D2   : constant Real := D * D;
         Note : constant U.Note_Value := U.Limit_Note (In_3, Names, "nnn");
      begin
         return
           (3,
            U.Make
              (R.Value.P1,
               [A1 / D, -P * A2 / D2, P * A1 / D2],
               In_3,
               Corr,
               Note),
            U.Make
              (R.Value.P2,
               [-A2 / D, P * A2 / D2, -P * A1 / D2],
               In_3,
               Corr,
               Note));
      end;
   end Achromat_Powers;

   package D5 is new Ricemath_Paraxial.Dual (Real, Types, 5);
   Lens_Names : constant String :=
     "curvature_1,curvature_2,thickness,lens_index,medium_index";

   --  P1, P2 and the power P of a thick lens, with their gradients.
   type Lens_Terms is record
      P1, P2, P, N, N0, T : D5.D;
   end record;
   function Terms_Of
     (X : U.Measured_Array) return Lens_Terms;
   function Terms_Of (X : U.Measured_Array) return Lens_Terms is
      use D5;
      C1 : constant D5.D := Input (X (X'First).Value, 1);
      C2 : constant D5.D := Input (X (X'First + 1).Value, 2);
      T  : constant D5.D := Input (X (X'First + 2).Value, 3);
      N  : constant D5.D := Input (X (X'First + 3).Value, 4);
      N0 : constant D5.D := Input (X (X'First + 4).Value, 5);
      P1 : constant D5.D := (N - N0) * C1;
      P2 : constant D5.D := (N0 - N) * C2;
   begin
      return (P1, P2, (P1 + P2) - (T * P1) * P2 / N, N, N0, T);
   end Terms_Of;

   function Thick_Lens_Matrix
     (Curvature_1, Curvature_2, Thickness, Lens_Index, Medium_Index :
        U.Measured;
      Corr : U.Correlation := U.No_Correlation) return U.Matrix_Output
   is
      use D5;
      In_5 : constant U.Measured_Array :=
        [Curvature_1, Curvature_2, Thickness, Lens_Index, Medium_Index];
   begin
      U.Check_Inputs (In_5, Lens_Names, Corr);
      declare
         R   : constant Matrix_Results.Result :=
           Thick_Lens_Matrix
             (Curvature_1.Value,
              Curvature_2.Value,
              Thickness.Value,
              Lens_Index.Value,
              Medium_Index.Value);
         L   : constant Lens_Terms := Terms_Of (In_5);
         One_D : constant D5.D := Constant_Of (One);
         A   : constant D5.D := One_D - L.T * L.P1 / L.N;
         B   : constant D5.D := L.T * L.N0 / L.N;
         C   : constant D5.D := -L.P / L.N0;
         Dd  : constant D5.D := One_D - L.T * L.P2 / L.N;
      begin
         if not R.Success then
            U.Raise_Error (R.Failure);
         end if;
         return
           U.Make_Matrix
             (R.Value,
              U.Real_Array (A.G),
              U.Real_Array (B.G),
              U.Real_Array (C.G),
              U.Real_Array (Dd.G),
              In_5,
              Corr,
              U.Limit_Note (In_5, Lens_Names, "nnppp"));
      end;
   end Thick_Lens_Matrix;

   function Thick_Lens_Focal_Length
     (Curvature_1, Curvature_2, Thickness, Lens_Index, Medium_Index :
        U.Measured;
      Corr : U.Correlation := U.No_Correlation) return U.Output
   is
      use D5;
      In_5 : constant U.Measured_Array :=
        [Curvature_1, Curvature_2, Thickness, Lens_Index, Medium_Index];
      R    : Scalar_Results.Result;
   begin
      U.Check_Inputs (In_5, Lens_Names, Corr);
      R :=
        Thick_Lens_Focal_Length
          (Curvature_1.Value,
           Curvature_2.Value,
           Thickness.Value,
           Lens_Index.Value,
           Medium_Index.Value);
      if not R.Success then
         U.Raise_Error (R.Failure);
      end if;
      declare
         L : constant Lens_Terms := Terms_Of (In_5);
         F : constant D5.D := L.N0 / L.P;
      begin
         U.Check_Pole
           ((L.P.V, U.Make (L.P.V, U.Real_Array (L.P.G), In_5, Corr,
                            (others => <>)).Std_Dev),
            "power");
         return
           U.Field
             (R.Value,
              U.Real_Array (F.G),
              In_5,
              Corr,
              U.Limit_Note (In_5, Lens_Names, "nnppp"));
      end;
   end Thick_Lens_Focal_Length;

   function Thin_Lens_Image
     (Focal_Length, Object_Distance : U.Measured;
      Corr                          : U.Correlation := U.No_Correlation)
      return Image_Output
   is
      In_2 : constant U.Measured_Array := [Focal_Length, Object_Distance];
   begin
      U.Check_Inputs (In_2, "focal_length,object_distance", Corr);
      declare
         R    : constant Image_Results.Result :=
           Thin_Lens_Image (Focal_Length.Value, Object_Distance.Value);
         F    : constant Real := Focal_Length.Value;
         S    : constant Real := Object_Distance.Value;
         Q    : constant Real := (S - F) * (S - F);
      begin
         if not R.Success then
            U.Raise_Error (R.Failure);
         end if;
         U.Check_Pole
           (U.Difference (In_2, Corr, 2, 1), "object_distance - focal_length");
         return
           (2,
            U.Field
              (R.Value.Distance,
               [S * S / Q, -F * F / Q],
               In_2,
               Corr,
               (others => <>)),
            U.Field
              (R.Value.Magnification,
               [-S / Q, F / Q],
               In_2,
               Corr,
               (others => <>)));
      end;
   end Thin_Lens_Image;
end Ricemath_Paraxial.Lens;
