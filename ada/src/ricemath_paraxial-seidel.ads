with Ricemath_Paraxial.Real_Math;
with Ricemath_Paraxial.Uncertain;

generic
   --  IEEE floating arithmetic is outside SPARK.
   type Real is digits <>;
   with package Types is new Real_Types (Real);
package Ricemath_Paraxial.Seidel with SPARK_Mode => Off is
   package Math is new Real_Math (Real, Types);
   package U is new Ricemath_Paraxial.Uncertain (Real, Types);
   package Scalar_Results renames Math.Scalar_Results;
   package Seidel_Results is new Result_Types (Types.Seidel_Sums);
   type Real_Array is array (Positive range <>) of Real;
   --  I=-A*A*h*D, II=-A*B*h*D, III=-B*B*h*D, IV=-H*H*c*E,
   --  V=B*k*c*(2*h*B-k*A)*E-B**3*h*F; A=n(hc+u), B=n(kc+v), H=hB-kA,
   --  E=1/n-1/n2, F=1/n**2-1/n2**2.
   --  c: 1/length; heights, sums: length; n, slopes: unitless.
   --  Invalid_Input: curvature, indices, rays. No_Value: overflow.
   function Surface_Seidel
     (Curvature, Index_Before, Index_After : Real; Marginal, Chief : Types.Ray)
      return Seidel_Results.Result;
   --  Sum of Surface_Seidel, tracing both rays; c: 1/length; gaps: length.
   --  Invalid_Input: curvatures, indices, gaps, rays. No_Value: overflow.
   function System_Seidel
     (Curvatures, Indices, Gaps : Real_Array; Marginal, Chief : Types.Ray)
      return Seidel_Results.Result;
   --  II'=II+e*I, III'=III+2e*II+e*e*I, V'=V+e(3III+IV)+3e*e*II+e**3*I.
   --  e: unitless; sums: length. Invalid_Input: e. No_Value: sums, overflow.
   function Stop_Shift_Seidel
     (Sums : Types.Seidel_Sums; E : Real) return Seidel_Results.Result;
   --  Thin lens in air, stop at the lens; p: 1/length; X, Y, n: unitless;
   --  X=(c1+c2)/(c1-c2), Y=(u+u')/(u-u'); h, H, sums: length.
   --  Invalid_Input: power (0), lens_index (<=1), inputs. No_Value: overflow.
   function Thin_Lens_Seidel
     (Power, Lens_Index, Shape, Position, Height, Lagrange : Real)
      return Seidel_Results.Result;
   --  X=-2(n-1)((n+1)/(n+2))Y; unitless. Invalid_Input: lens_index (<=1),
   --  position. No_Value: overflow.
   function Best_Form_Shape
     (Lens_Index, Position : Real) return Scalar_Results.Result;

   --  Uncertain call: same name; one U.Measured per input. The value is the
   --  plain result, bit for bit. Near_limit names a lens index within
   --  2 std_dev of its limit 1.
   function Best_Form_Shape
     (Lens_Index, Position : U.Measured;
      Corr                 : U.Correlation := U.No_Correlation)
      return U.Output;
   type Seidel_Output (Count : Natural) is record
      Spherical, Coma, Astigmatism, Petzval, Distortion : U.Output (Count);
   end record;
   --  Inputs: curvature, index_before, index_after, marginal height and slope,
   --  chief height and slope. Near_limit names an index within 2 std_dev of 0.
   function Surface_Seidel
     (Curvature, Index_Before, Index_After : U.Measured;
      Marginal_Height, Marginal_Slope      : U.Measured;
      Chief_Height, Chief_Slope            : U.Measured;
      Corr                                 : U.Correlation := U.No_Correlation)
      return Seidel_Output;
   --  Inputs: the five sums in order, then e. No seam, no limit.
   function Stop_Shift_Seidel
     (Spherical, Coma, Astigmatism, Petzval, Distortion, E : U.Measured;
      Corr                                                 : U.Correlation :=
        U.No_Correlation) return Seidel_Output;
   --  Inputs: power, lens_index, shape, position, height, lagrange.
   --  Near_limit names a lens index within 2 std_dev of its limit 1.
   function Thin_Lens_Seidel
     (Power, Lens_Index, Shape, Position, Height, Lagrange : U.Measured;
      Corr                                                 : U.Correlation :=
        U.No_Correlation) return Seidel_Output;
end Ricemath_Paraxial.Seidel;
