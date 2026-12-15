with Beam_Cardinal_Tests, Ricemath_Paraxial.Lens;
with AUnit.Assertions;  use AUnit.Assertions;
with Ricemath_Paraxial; use Ricemath_Paraxial;
--  Floating arithmetic is outside SPARK.

package body Lens_Tests
  with SPARK_Mode => Off
is
   package T is new Real_Types (Real);
   use T;
   package L is new Ricemath_Paraxial.Lens (Real, T);
   type Vector is array (Positive range <>) of Real;
   type Cases is array (Positive range <>) of Vector (1 .. 5);
   procedure Near (Got, Want, Scale : Real);
   procedure Near (Got, Want, Scale : Real) is
   begin
      Assert (abs (Got - Want) <= 16.0 * Epsilon * Scale, "lens property");
   end Near;
   procedure Replay is new Beam_Cardinal_Tests (Real, Lens_Only => True);

   procedure Chromatic;
   procedure Chromatic is
   begin
      for I in 20 .. 94 loop
         for P of Vector'[-2.0, 0.1, 3.0] loop
            declare
               V : constant Real := Real (I);
               W : constant Real := V + One;
               F : constant Real := 1.5 + One / V;
               A : constant L.Powers := L.Achromat_Powers (P, V, W).Value;
            begin
               Near (A.P1 + A.P2, P, abs A.P1 + abs A.P2 + abs P);
               Near (A.P1 / V + A.P2 / W, Zero, abs A.P1 / V + abs A.P2 / W);
               Near (L.Abbe_Number (1.5, F, 1.5).Value * (F - 1.5), Half, One);
               Near (L.Partial_Dispersion (F, 1.5, F, 1.5).Value, One, One);
               Assert
                 (abs L.Secondary_Spectrum (P, Half, V, Half, W).Value <= Zero,
                  "zero secondary spectrum");
               Near (L.Axial_Colour (P, V).Value * V, P, abs P);
            end;
         end loop;
      end loop;
   end Chromatic;
   --  Given invalid lens inputs, when checked, then Rust error texts and order hold.
   procedure Errors;
   procedure Errors is
      procedure Fault (E : Error; Name, Reason : String);
      procedure Fault (E : Error; Name, Reason : String) is
      begin
         Assert
           (E.Kind = Invalid_Input
            and then E.Name = Name
            and then E.Reason = Reason,
            "lens input error: " & Name);
      end Fault;
   begin
      Fault
        (L.Thick_Lens_Matrix (NaN, NaN, -One, Zero, Zero).Failure,
         "curvature_1",
         "must be finite");
      Fault
        (L.Thick_Lens_Focal_Length (Zero, NaN, -One, Zero, Zero).Failure,
         "curvature_2",
         "must be finite");
      Fault
        (L.Thick_Lens_Matrix (Zero, Zero, -One, Zero, Zero).Failure,
         "thickness",
         "must be at least 0");
      Fault
        (L.Thin_Lens_Image (Zero, NaN).Failure,
         "focal_length",
         "must not be 0");
      Assert
        (L.Thick_Lens_Matrix (Max, -Max, One, Max, One).Failure.Reason
         = "a field of the result is not a finite value of the type",
         "matrix overflow text");
      for F of Vector'[Half, -Half] loop
         declare
            V : constant Image := L.Thin_Lens_Image (F, Two * F).Value;
            R : constant L.Image_Results.Result := L.Thin_Lens_Image (F, F);
         begin
            Near (V.Distance, Two * F, abs F);
            Near (V.Magnification, -One, One);
            Assert
              (not R.Success and then R.Kind = No_Value, "image at infinity");
         end;
      end loop;
   end Errors;
   procedure Check is
   begin
      Errors;
      Replay;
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
   end Check;
end Lens_Tests;
