--  Floating-point test instantiations are outside SPARK.
generic
   type Real is digits <>;
procedure Cavity_Gaussian_Tests
with SPARK_Mode => Off;
