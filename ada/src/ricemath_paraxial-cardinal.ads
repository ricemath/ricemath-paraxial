generic
   type Real is digits <>;
   with package Types is new Real_Types (Real);
   --  IEEE floating arithmetic is outside SPARK.
package Ricemath_Paraxial.Cardinal with SPARK_Mode => Off is
   package Cardinal_Results is new Result_Types (Types.Cardinal_Points);
   package Image_Results is new Result_Types (Types.Image);
   package Matrix_Results is new Result_Types (Types.Ray_Matrix);
   --  r=n_in/n_out; P=-n_out*C; F=D/C; F'=-A/C; H=(D-r)/C;
   --  H'=(1-A)/C; N=(D-1)/C; N'=(r-A)/C. Coordinates: length; P:
   --  inverse length.
   --  Invalid_Input: nonfinite m or nonpositive/nonfinite indices.
   --  No_Value: C=0 or nonfinite result. The determinant is not
   --  checked.
   function Cardinal_Points
     (M : Types.Ray_Matrix; Index_In, Index_Out : Real)
      return Cardinal_Results.Result;
   --  distance=-(A*s+B)/(C*s+D); magnification=det(m)/(C*s+D).
   --  s is positive before the input plane; image after output. One
   --  length unit.
   --  Invalid_Input: nonfinite m/s. No_Value: image at infinity or
   --  overflow.
   function System_Image
     (M : Types.Ray_Matrix; Object_Distance : Real)
      return Image_Results.Result;
   --  C=-P/n_out; A=1-C*H'; D=n_in/n_out+C*H; B=(A*D-n_in/n_out)/C.
   --  P: inverse length; H,H',B: length; C: inverse length; indices:
   --  dimensionless.
   --  Invalid_Input: nonfinite P/H/H', bad indices. No_Value: P=0 or
   --  overflow.
   function Matrix_From_Cardinal
     (Power, Front_Principal_Point, Back_Principal_Point, Index_In, Index_Out :
        Real) return Matrix_Results.Result;
end Ricemath_Paraxial.Cardinal;
