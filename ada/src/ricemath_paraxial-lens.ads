generic
   type Real is digits <>;
   with package Types is new Real_Types (Real);
   --  IEEE floating arithmetic is outside SPARK.
package Ricemath_Paraxial.Lens with SPARK_Mode => Off is
   package Scalar_Results is new Result_Types (Real);
   package Matrix_Results is new Result_Types (Types.Ray_Matrix);
   package Image_Results is new Result_Types (Types.Image);
   type Powers is record
      First, Second : Real;
   end record;
   package Power_Results is new Result_Types (Powers);
   --  P1=(n-n0)c1; P2=(n0-n)c2; P=P1+P2-t*P1*P2/n.
   --  Matrix=(1-t*P1/n,t*n0/n,-P/n0,1-t*P2/n).
   --  t: length >=0; c: inverse length; n,n0: positive unitless indices.
   --  Invalid_Input: nonfinite/domain inputs. No_Value: nonfinite fields.
   function Thick_Lens_Matrix
     (Curvature_1, Curvature_2, Thickness, Lens_Index, Medium_Index : Real)
      return Matrix_Results.Result;
   --  f=n0/P with P above; f,t: length; c: inverse length; indices unitless.
   --  Invalid_Input: same as matrix. No_Value: zero power or overflow.
   function Thick_Lens_Focal_Length
     (Curvature_1, Curvature_2, Thickness, Lens_Index, Medium_Index : Real)
      return Scalar_Results.Result;
   --  s'=s*f/(s-f); m=f/(f-s), evaluated with ratios.
   --  f,s,s': length; m: unitless. Real objects have positive s.
   --  Invalid_Input: nonfinite inputs/zero f. No_Value: nonfinite fields.
   function Thin_Lens_Image
     (Focal_Length, Object_Distance : Real) return Image_Results.Result;
   --  V=(nd-1)/(nf-nc); all values unitless, positive finite indices.
   --  Invalid_Input: bad indices/equal nf,nc. No_Value: nonfinite result.
   function Abbe_Number
     (Index_D, Index_F, Index_C : Real) return Scalar_Results.Result;
   --  (ns-nl)/(nf-nc); unitless, positive finite indices.
   --  Invalid_Input: bad indices/equal nf,nc. No_Value: nonfinite result.
   function Partial_Dispersion
     (Index_Short, Index_Long, Index_F, Index_C : Real)
      return Scalar_Results.Result;
   --  f/V: length; V unitless. Invalid_Input: nonfinite/zero inputs.
   --  No_Value: nonfinite result. Either sign is allowed.
   function Axial_Colour
     (Focal_Length, Abbe : Real) return Scalar_Results.Result;
   --  (P*V1/(V1-V2),-P*V2/(V1-V2)); P: inverse length; V: unitless.
   --  Invalid_Input: nonfinite/zero inputs/equal V.
   --  No_Value: nonfinite fields.
   function Achromat_Powers
     (Power, Abbe_1, Abbe_2 : Real) return Power_Results.Result;
   --  f*(p1-p2)/(V1-V2): length; p,V: unitless; either sign is allowed.
   --  Invalid_Input: nonfinite inputs/zero f or V/equal V.
   --  No_Value: nonfinite result.
   function Secondary_Spectrum
     (Focal_Length, Partial_1, Abbe_1, Partial_2, Abbe_2 : Real)
      return Scalar_Results.Result;
end Ricemath_Paraxial.Lens;
