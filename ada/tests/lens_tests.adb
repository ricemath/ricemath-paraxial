with Beam_Cardinal_Tests;
with AUnit.Assertions;  use AUnit.Assertions;
with Ricemath_Paraxial; use Ricemath_Paraxial;
with Ricemath_Paraxial.Lens;
--  Floating arithmetic is outside SPARK.

procedure Lens_Tests with SPARK_Mode => Off is
   package T is new Real_Types (Real);
   use T;
   package L is new Ricemath_Paraxial.Lens (Real, T);
   procedure Replay is new Beam_Cardinal_Tests (Real, Lens_Only => True);
begin
   Replay;
   Assert (not L.Thin_Lens_Image (One, One).Success, "infinite image");
end Lens_Tests;
