with Beam_Cardinal_Tests;
with AUnit.Assertions;  use AUnit.Assertions;
with Ricemath_Paraxial; use Ricemath_Paraxial;
with Ricemath_Paraxial.Lens;
--  Floating arithmetic is outside SPARK.

procedure Lens_Tests with SPARK_Mode => Off is
   package T is new Real_Types (Real);
   use T;
   package L is new Ricemath_Paraxial.Lens (Real, T);
   type Vector is array (Positive range <>) of Real;
   type Cases is array (Positive range <>) of Vector (1 .. 5);
   procedure Near (Got, Want, Scale : Real);
   procedure Near (Got, Want, Scale : Real) is
   begin
      Assert (abs (Got - Want) <= 64.0 * Epsilon * Scale, "lens property");
   end Near;
   procedure Replay is new Beam_Cardinal_Tests (Real, Lens_Only => True);
   procedure Chromatic;
   procedure Chromatic is
   begin
      --  Given a doublet, when powers combine, then axial colour cancels.
      for I in 20 .. 94 loop
         for P of Vector'[-2.0, 0.1, 3.0] loop
            declare
               V : constant Real := Real (I);
               W : constant Real := V + One;
               F : constant Real := 1.5 + One / V;
               A : constant L.Powers := L.Achromat_Powers (P, V, W).Value;
            begin
               Near
                 (A.First + A.Second, P, abs A.First + abs A.Second + abs P);
               Near
                 (A.First / V + A.Second / W,
                  Zero,
                  abs A.First / V + abs A.Second / W);
               Near (L.Abbe_Number (1.5, F, 1.5).Value * (F - 1.5), Half, One);
               Near (L.Partial_Dispersion (F, 1.5, F, 1.5).Value, One, One);
               Near
                 (L.Secondary_Spectrum (P, Half, V, Half, W).Value,
                  Zero,
                  Zero);
               Near (L.Axial_Colour (P, V).Value * V, P, abs P);
            end;
         end loop;
      end loop;
   end Chromatic;

begin
   Replay;
   --  Given Rust lens cases, when traced, then both unit rays and det agree.
   for A of
     Cases'
       [[0.2, -0.1, 0.05, 1.5, 1.0],
        [-0.3, 0.1, 0.02, 1.7, 1.33],
        [0.0, 0.0, 0.1, 1.5, 1.0]]
   loop
      declare
         M    : constant Ray_Matrix :=
           L.Thick_Lens_Matrix (A (1), A (2), A (3), A (4), A (5)).Value;
         Y, U : Real;
      begin
         Near (M.A * M.D - M.B * M.C, One, One);
         for I in 1 .. 2 loop
            Y := (if I = 1 then One else Zero);
            U := (if I = 1 then Zero else One);
            U := (A (5) * U - (A (4) - A (5)) * A (1) * Y) / A (4);
            Y := Y + A (3) * U;
            U := (A (4) * U - (A (5) - A (4)) * A (2) * Y) / A (5);
            Near (Y, (if I = 1 then M.A else M.B), One);
            Near (U, (if I = 1 then M.C else M.D), One);
         end loop;
         if abs A (1) > Zero then
            Y := One / ((A (4) - A (5)) * (A (1) - A (2)) / A (5));
            Near
              (L.Thick_Lens_Focal_Length (A (1), A (2), Zero, A (4), A (5))
                 .Value,
               Y,
               abs Y);
         end if;
      end;
   end loop;
   --  Given real/virtual objects, when imaged twice, then the object returns.
   for F of Vector'[0.5, -0.5] loop
      for S of Vector'[1.5, 0.2, -0.2, 2.0 * F] loop
         declare
            V : constant Image := L.Thin_Lens_Image (F, S).Value;
            W : constant Image := L.Thin_Lens_Image (F, V.Distance).Value;
         begin
            Near (W.Distance, S, abs S);
            Near (V.Magnification * W.Magnification, One, One);
         end;
      end loop;
   end loop;
   Chromatic;
   Near (L.Thin_Lens_Image (Half, One).Value.Distance, One, One);
   Near (L.Thin_Lens_Image (Half, One).Value.Magnification, -One, One);
   Assert
     (not L.Thick_Lens_Matrix (One, One, -One, One, One).Success,
      "negative thickness matrix");
   Assert
     (not L.Thick_Lens_Focal_Length (One, One, -One, One, One).Success,
      "negative thickness focal length");
   Assert (not L.Thin_Lens_Image (One, One).Success, "infinite image");
end Lens_Tests;
