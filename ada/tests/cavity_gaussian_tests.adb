with Interfaces;
with Beam_Cardinal_Tests;
with AUnit.Assertions;  use AUnit.Assertions;
with Ricemath_Paraxial; use Ricemath_Paraxial;
with Ricemath_Paraxial.Cavity;
with Ricemath_Paraxial.Gaussian;
with Ricemath_Paraxial.Real_Math;
--  Tests use IEEE arithmetic outside SPARK.

procedure Cavity_Gaussian_Tests with SPARK_Mode => Off is
   package T is new Real_Types (Real);
   use T;
   package C is new Ricemath_Paraxial.Cavity (Real, T);
   package G is new Ricemath_Paraxial.Gaussian (Real, T);
   package Math is new Real_Math (Real, T);
   type Vector is array (Positive range <>) of Real;
   procedure Replay is new Beam_Cardinal_Tests (Real, True);
   procedure Near (Got, Want : Real; Factor : Real := 64.0);
   procedure Near (Got, Want : Real; Factor : Real := 64.0) is
   begin
      Assert
        (abs (Got - Want) <= Factor * Epsilon * abs Want,
         "property got" & Got'Image & " want" & Want'Image);
   end Near;
   --  Given the Rust Gaussian cases, when evaluated, then relations hold.
   procedure Gaussian_Properties;
   procedure Gaussian_Properties is
      W0     : constant Real := 0.001;
      ZR     : constant Real := 1.5;
      Lambda : constant Real := Pi * 1.25 * W0 * W0 / ZR;
   begin
      Near (G.Beam_Radius (W0, ZR, ZR).Value, Math.Sqrt (Two) * W0, 4.0);
      Near (G.Wavefront_Curvature (ZR, ZR).Value, One / (Two * ZR), 4.0);
      Near (G.Gouy_Phase (ZR, ZR).Value, Pi / 4.0, 8.0);
      Near (G.Gouy_Phase (One, Max / Two).Value, Pi / Two, 8.0);
      Near
        (G.Divergence_Half_Angle (W0, 1.0e-6, 1.5).Value
         * G.Rayleigh_Range (W0, 1.0e-6, 1.5).Value,
         W0,
         8.0);
      for Z of Vector'[-3.0, 0.0, 0.5, 1.5, 2.0, 1.0e25] loop
         declare
            Curv : constant Real := G.Wavefront_Curvature (ZR, Z).Value;
            W    : constant G.Waist_Results.Result :=
              G.Waist_From_Beam
                (G.Beam_Radius (W0, ZR, Z).Value, Curv, Lambda, 1.25);
         begin
            Near (Curv, -G.Wavefront_Curvature (ZR, -Z).Value, 0.0);
            Assert (Curv <= G.Wavefront_Curvature (ZR, ZR).Value, "peak");
            if abs Z <= 3.0 then
               Near (W.Value.Radius, W0, 512.0);
               Near (W.Value.Position, -Z, 512.0);
            end if;
         end;
      end loop;
      Assert (not G.Rayleigh_Range (Zero, 1.0e-6, One).Success, "zero waist");
   end Gaussian_Properties;
   --  Given Rust cavity cases, when mirrors swap, then geometry swaps.
   procedure Cavity_Properties;
   procedure Cavity_Properties is
      type Cases is array (Positive range <>) of Vector (1 .. 3);
   begin
      for A of
        Cases'
          [[1.0, 0.3, 0.3], [2.0, 0.5, 0.5], [1.5, 0.2, 0.4], [1.5, 0.4, 0.2]]
      loop
         declare
            L     : constant Real := A (1);
            W     : constant Waist :=
              C.Cavity_Waist (L, A (2), A (3), 1.0e-6).Value;
            Other : constant Waist :=
              C.Cavity_Waist (L, A (3), A (2), 1.0e-6).Value;
            S     : constant C.Spots :=
              C.Mirror_Spot_Radii (L, A (2), A (3), 1.0e-6).Value;
            Rev   : constant C.Spots :=
              C.Mirror_Spot_Radii (L, A (3), A (2), 1.0e-6).Value;
         begin
            Near (Other.Position, L - W.Position);
            Near (S.First, Rev.Second, 4.0);
            Near (S.Second, Rev.First, 4.0);
            Assert (W.Radius <= Real'Min (S.First, S.Second), "waist bound");
            if A (2) = A (3) then
               Near (W.Position, L * Half, 4.0);
            end if;
         end;
      end loop;
      Near
        (C.Cavity_Waist (2.0, Half, Half, 1.0e-6).Value.Radius,
         Math.Sqrt (1.0e-6 / Pi));
      Near
        (C.Mirror_Spot_Radii (2.0, Half, Half, 1.0e-6).Value.First,
         Math.Sqrt (2.0e-6 / Pi));
      Near (C.Gouy_Phase_One_Pass (2.0, Half, Half).Value, Pi * Half);
      for A of
        Cases'
          [[1.0, 0.0, 0.0],
           [1.0, 2.0, 2.0],
           [1.0, 3.0, 0.2],
           [1.0, 1.0, 0.5],
           [1.0, 1.0, 1.5]]
      loop
         Assert
           (not C.Cavity_Waist (A (1), A (2), A (3), 1.0e-6).Success
            and not C.Mirror_Spot_Radii (A (1), A (2), A (3), 1.0e-6).Success
            and not C.Gouy_Phase_One_Pass (A (1), A (2), A (3)).Success,
            "unstable boundaries");
      end loop;
   end Cavity_Properties;
   --  Given mode orders, when reduced, then HG and LG phases agree.
   procedure Mode_Properties;
   procedure Mode_Properties is
      use Interfaces;
   begin
      for W of Vector'[0.001, 1.0e-20, 1.0e10] loop
         Near
           (G.Rayleigh_Range_M2 (W, 1.0e-6, One, One).Value,
            G.Rayleigh_Range (W, 1.0e-6, One).Value,
            0.0);
         Near
           (G.Divergence_Half_Angle_M2 (W, 1.0e-6, One, One).Value,
            G.Divergence_Half_Angle (W, 1.0e-6, One).Value,
            0.0);
      end loop;
      for Z of Vector'[-1.0e25, -1.0, -0.0, 0.0, 1.0e-25, 1.0, 1.0e20] loop
         Near
           (G.Gouy_Phase_Hermite_Gauss (One, Z, 0, 0).Value,
            G.Gouy_Phase (One, Z).Value,
            0.0);
         for P in Unsigned_32 range 0 .. 20 loop
            for L in Integer_32 range -20 .. 20 loop
               Near
                 (G.Gouy_Phase_Hermite_Gauss
                    (One, Z, 2 * P, Unsigned_32 (abs L))
                    .Value,
                  G.Gouy_Phase_Laguerre_Gauss (One, Z, P, L).Value,
                  0.0);
            end loop;
         end loop;
      end loop;
   end Mode_Properties;

begin
   Replay;
   Gaussian_Properties;
   Cavity_Properties;
   Mode_Properties;
end Cavity_Gaussian_Tests;
