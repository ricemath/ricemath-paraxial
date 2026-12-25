with Ricemath_Paraxial.Real_Math;
with Ricemath_Paraxial.Uncertain;

generic
   type Real is digits <>;
   with package Types is new Real_Types (Real);
   --  IEEE floating arithmetic is outside SPARK.
package Ricemath_Paraxial.Cavity with SPARK_Mode => Off is
   --  Two-mirror cavity and round-trip functions. Each function checks its
   --  inputs first: Invalid_Input names the bad input. No_Value means an
   --  unstable cavity or round trip, or a nonfinite result.
   package Math is new Real_Math (Real, Types);
   package U is new Ricemath_Paraxial.Uncertain (Real, Types);
   package Scalar_Results renames Math.Scalar_Results;
   package Waist_Results renames Math.Waist_Results;
   package Complex_Results is new Result_Types (Types.Complex);
   type Spot_Radii is record
      Mirror_1, Mirror_2 : Real;
   end record;
   package Spot_Results is new Result_Types (Spot_Radii);
   --  1-length*curvature: dimensionless. Positive length; finite curvature.
   function G_Parameter
     (Length, Curvature : Real) return Scalar_Results.Result;
   --  Waist radius and position from mirror 1: length. Curvature: inverse
   --  length. Positive length and wavelength; stable cavity.
   function Cavity_Waist
     (Length, Curvature_1, Curvature_2, Wavelength : Real)
      return Waist_Results.Result;
   --  Spot radii at mirror 1 and mirror 2: length. Same inputs as above.
   function Mirror_Spot_Radii
     (Length, Curvature_1, Curvature_2, Wavelength : Real)
      return Spot_Results.Result;
   --  atan2(sqrt(q),+-sqrt(g1*g2)): radians, one pass. Positive length.
   function Gouy_Phase_One_Pass
     (Length, Curvature_1, Curvature_2 : Real) return Scalar_Results.Result;
   --  (A+D)/2: dimensionless. No_Value unless abs(trace)<1 and B/=0.
   function Round_Trip_Stability
     (M : Types.Ray_Matrix) return Scalar_Results.Result;
   --  Self-consistent q of the round trip; length units. Im(q)>0.
   function Round_Trip_Q (M : Types.Ray_Matrix) return Complex_Results.Result;
   --  Round-trip Gouy phase: radians, in (0,2*pi).
   function Round_Trip_Gouy
     (M : Types.Ray_Matrix) return Scalar_Results.Result;

   --  Uncertain call: same name; one U.Measured per input, Corr none means
   --  independent. The value is the plain result, bit for bit. Near_limit
   --  names a length within 2 std_dev of 0.
   function G_Parameter
     (Length, Curvature : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Output;

   --  Outputs of the forms with two outputs; each can be unavailable.
   type Waist_Outputs (Count : Natural) is record
      Radius, Position : U.Output (Count);
   end record;
   type Spot_Outputs (Count : Natural) is record
      Mirror_1, Mirror_2 : U.Output (Count);
   end record;
   --  Inputs: length, curvature_1, curvature_2. At the confocal point
   --  (g1=g2=0) the slope depends on the direction: the call raises there
   --  and within 2 std_dev of it. Near_limit names length near the edge.
   function Gouy_Phase_One_Pass
     (Length, Curvature_1, Curvature_2 : U.Measured;
      Corr                             : U.Correlation := U.No_Correlation)
      return U.Output;
   --  Inputs: length, curvature_1, curvature_2, wavelength. A field is
   --  unavailable at or near the confocal point.
   function Cavity_Waist
     (Length, Curvature_1, Curvature_2, Wavelength : U.Measured;
      Corr                                         : U.Correlation :=
        U.No_Correlation) return Waist_Outputs;
   function Mirror_Spot_Radii
     (Length, Curvature_1, Curvature_2, Wavelength : U.Measured;
      Corr                                         : U.Correlation :=
        U.No_Correlation) return Spot_Outputs;
   type Complex_Output (Count : Natural) is record
      Re, Im : U.Output (Count);
   end record;
   --  Inputs: a, b, c, d of the round-trip matrix. The call raises within 2
   --  std_dev of the pole b = 0. Near_limit names a when |(a+d)/2| is within
   --  2 std_dev of 1.
   function Round_Trip_Stability
     (M    : U.Measured_Matrix;
      Corr : U.Correlation := U.No_Correlation) return U.Output;
   function Round_Trip_Gouy
     (M    : U.Measured_Matrix;
      Corr : U.Correlation := U.No_Correlation) return U.Output;
   function Round_Trip_Q
     (M    : U.Measured_Matrix;
      Corr : U.Correlation := U.No_Correlation) return Complex_Output;
end Ricemath_Paraxial.Cavity;
