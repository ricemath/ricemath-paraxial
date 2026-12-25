with Ricemath_Paraxial.Real_Math;
with Ricemath_Paraxial.Uncertain;

generic
   --  IEEE floating arithmetic is outside SPARK.
   type Real is digits <>;
   with package Types is new Real_Types (Real);
package Ricemath_Paraxial.Lens with SPARK_Mode => Off is
   package Math is new Real_Math (Real, Types);
   package U is new Ricemath_Paraxial.Uncertain (Real, Types);
   package Scalar_Results renames Math.Scalar_Results;
   package Matrix_Results is new Result_Types (Types.Ray_Matrix);
   package Image_Results is new Result_Types (Types.Image);
   type Powers is record
      P1, P2 : Real;
   end record;
   package Power_Results is new Result_Types (Powers);
   --  P1=(n-n0)c1; P2=(n0-n)c2; P=P1+P2-t*P1*P2/n; n,n0>0: unitless.
   --  M=(1-t*P1/n,t*n0/n,-P/n0,1-t*P2/n); t: length >=0; c: inverse length.
   --  Invalid_Input: bad inputs. No_Value: nonfinite fields.
   function Thick_Lens_Matrix
     (Curvature_1, Curvature_2, Thickness, Lens_Index, Medium_Index : Real)
      return Matrix_Results.Result;
   --  f=n0/P: length. Inputs/errors as above; zero P gives No_Value.
   function Thick_Lens_Focal_Length
     (Curvature_1, Curvature_2, Thickness, Lens_Index, Medium_Index : Real)
      return Scalar_Results.Result;
   --  s'=s*f/(s-f), m=f/(f-s); lengths, unitless m, positive real s.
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
   --  f/V: length; unitless V. Invalid_Input: bad/zero; No_Value: overflow.
   function Axial_Colour
     (Focal_Length, Abbe : Real) return Scalar_Results.Result;
   --  (P*V1/(V1-V2),-P*V2/(V1-V2)); P: inverse length; V: unitless.
   --  Invalid_Input: bad/zero inputs/equal V; No_Value: nonfinite fields.
   function Achromat_Powers
     (Power, Abbe_1, Abbe_2 : Real) return Power_Results.Result;
   --  f*(p1-p2)/(V1-V2): length; p,V: unitless.
   --  Invalid_Input: bad inputs/zero f,V/equal V; No_Value: nonfinite result.
   function Secondary_Spectrum
     (Focal_Length, Partial_1, Abbe_1, Partial_2, Abbe_2 : Real)
      return Scalar_Results.Result;

   --  Uncertain calls: same names. One U.Measured per input, in the order of
   --  the plain function; Corr none means independent. A failure of the plain
   --  call, a bad std_dev, or a pole within 2 std_dev raises
   --  U.Uncertain_Error. The value is the plain result, bit for bit.
   --  Both powers of an achromatic pair, each with its own gradient.
   type Power_Outputs (Count : Natural) is record
      P1, P2 : U.Output (Count);
   end record;
   --  Inputs: power, abbe_1, abbe_2. A pole abbe_1 - abbe_2 raises.
   function Achromat_Powers
     (Power, Abbe_1, Abbe_2 : U.Measured;
      Corr                  : U.Correlation := U.No_Correlation)
      return Power_Outputs;
   function Abbe_Number
     (Index_D, Index_F, Index_C : U.Measured;
      Corr                      : U.Correlation := U.No_Correlation)
      return U.Output;
   function Partial_Dispersion
     (Index_Short, Index_Long, Index_F, Index_C : U.Measured;
      Corr                                      : U.Correlation :=
        U.No_Correlation) return U.Output;
   function Axial_Colour
     (Focal_Length, Abbe : U.Measured;
      Corr               : U.Correlation := U.No_Correlation) return U.Output;
   function Secondary_Spectrum
     (Focal_Length, Partial_1, Abbe_1, Partial_2, Abbe_2 : U.Measured;
      Corr                                               : U.Correlation :=
        U.No_Correlation) return U.Output;
   type Image_Output (Count : Natural) is record
      Distance, Magnification : U.Output (Count);
   end record;
   --  Inputs: curvature_1, curvature_2, thickness, lens_index, medium_index.
   --  Near_limit names thickness or an index within 2 std_dev of 0. The call
   --  raises within 2 std_dev of zero power.
   function Thick_Lens_Matrix
     (Curvature_1, Curvature_2, Thickness, Lens_Index, Medium_Index :
        U.Measured;
      Corr                                                          :
        U.Correlation := U.No_Correlation) return U.Matrix_Output;
   function Thick_Lens_Focal_Length
     (Curvature_1, Curvature_2, Thickness, Lens_Index, Medium_Index :
        U.Measured;
      Corr                                                          :
        U.Correlation := U.No_Correlation) return U.Output;
   --  Inputs: focal_length, object_distance. The call raises within 2 std_dev
   --  of the pole object_distance = focal_length.
   function Thin_Lens_Image
     (Focal_Length, Object_Distance : U.Measured;
      Corr                          : U.Correlation := U.No_Correlation)
      return Image_Output;
end Ricemath_Paraxial.Lens;
