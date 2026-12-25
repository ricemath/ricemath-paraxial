with Ricemath_Paraxial.Uncertain;

generic
   type Real is digits <>;
   with package Types is new Real_Types (Real);
   --  IEEE floating arithmetic is outside SPARK.
package Ricemath_Paraxial.Cardinal with SPARK_Mode => Off is
   package U is new Ricemath_Paraxial.Uncertain (Real, Types);
   package Cardinal_Results is new Result_Types (Types.Cardinal_Points);
   package Image_Results is new Result_Types (Types.Image);
   package Matrix_Results is new Result_Types (Types.Ray_Matrix);
   --  r=n_in/n_out; P=-n_out*C; F=D/C; F'=-A/C; H=(D-r)/C;
   --  H'=(1-A)/C; N=(D-1)/C; N'=(r-A)/C; points: length; P: inverse length.
   --  Invalid_Input: bad m/indices. No_Value: C=0 or nonfinite result.
   function Cardinal_Points
     (M : Types.Ray_Matrix; Index_In, Index_Out : Real)
      return Cardinal_Results.Result;
   --  distance=-(A*s+B)/(C*s+D); magnification=det(m)/(C*s+D).
   --  Lengths: s positive before input, image positive after output.
   --  Invalid_Input: nonfinite m/s. No_Value: infinite image/result.
   function System_Image
     (M : Types.Ray_Matrix; Object_Distance : Real)
      return Image_Results.Result;
   --  C=-P/n_out; A=1-C*H'; D=n_in/n_out+C*H; B=(A*D-n_in/n_out)/C.
   --  P,C: inverse length; H,H',B: length; indices: dimensionless.
   --  Invalid_Input: nonfinite P/H/H', bad indices. No_Value: P=0/overflow.
   function Matrix_From_Cardinal
     (Power, Front_Principal_Point, Back_Principal_Point, Index_In, Index_Out :
        Real) return Matrix_Results.Result;

   --  The seven outputs of Cardinal_Points, each with its uncertainty.
   type Cardinal_Output (Count : Natural) is record
      Power,
      Front_Focal_Point,
      Back_Focal_Point,
      Front_Principal_Point,
      Back_Principal_Point,
      Front_Nodal_Point,
      Back_Nodal_Point : U.Output (Count);
   end record;
   --  Uncertain calls: same names. One U.Measured per input, in the order of
   --  the plain function (matrix a, b, c, d first). Corr none: independent.
   --  A failure of the plain call or a bad std_dev raises U.Uncertain_Error.
   --  The value is the plain result, bit for bit. A near_limit note names an
   --  index within 2 std_dev of 0.
   function Cardinal_Points
     (M                   : U.Measured_Matrix;
      Index_In, Index_Out : U.Measured;
      Corr                : U.Correlation := U.No_Correlation)
      return Cardinal_Output;
   function Matrix_From_Cardinal
     (Power, Front_Principal_Point, Back_Principal_Point, Index_In, Index_Out :
        U.Measured;
      Corr                                                                    :
        U.Correlation := U.No_Correlation) return U.Matrix_Output;
   type Image_Output (Count : Natural) is record
      Distance, Magnification : U.Output (Count);
   end record;
   --  Inputs: m.a, m.b, m.c, m.d, object_distance. A field is unavailable when
   --  a derivative is not finite.
   function System_Image
     (M               : U.Measured_Matrix;
      Object_Distance : U.Measured;
      Corr            : U.Correlation := U.No_Correlation) return Image_Output;
end Ricemath_Paraxial.Cardinal;
