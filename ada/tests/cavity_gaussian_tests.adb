with AUnit.Assertions;  use AUnit.Assertions;
with Interfaces;
with Ada.Strings.Fixed;
with Fixture_Tables;    use Fixture_Tables;
with Fixture_Replay;
with Ricemath_Paraxial; use Ricemath_Paraxial;
with Ricemath_Paraxial.Cavity;
with Ricemath_Paraxial.Gaussian;
with Ricemath_Paraxial.Beam;
with Ricemath_Paraxial.Real_Math;
--  Tests use IEEE arithmetic outside SPARK.

procedure Cavity_Gaussian_Tests with SPARK_Mode => Off is
   package T is new Real_Types (Real);
   use T;
   package C is new Ricemath_Paraxial.Cavity (Real, T);
   package G is new Ricemath_Paraxial.Gaussian (Real, T);
   package B is new Ricemath_Paraxial.Beam (Real, T);
   package Math is new Real_Math (Real, T);
   type Vector is array (Positive range <>) of Real;
   subtype Output is Vector (1 .. 2);
   package Results is new Result_Types (Output);
   procedure Check is new Fixture_Replay.Check_Value (Real);
   function Fields (V : Real) return Output
   is ([V, V]);
   function Fields (V : Waist) return Output
   is ([V.Radius, V.Position]);
   function Fields (V : Complex) return Output
   is ([V.Re, V.Im]);
   function Fields (V : C.Spots) return Output
   is ([V.First, V.Second]);
   generic
      type Item is private;
      with package R is new Result_Types (Item);
      with function Fields (V : Item) return Output;
   function Pack (V : R.Result) return Results.Result;
   function Pack (V : R.Result) return Results.Result
   is (if V.Success
       then (True, No_Value, 0, 0, Fields (V.Value))
       else Results.Fail (V.Failure));
   function P is new Pack (Real, G.Scalar_Results, Fields);
   function P is new Pack (Waist, G.Waist_Results, Fields);
   function P is new Pack (Real, C.Scalar_Results, Fields);
   function P is new Pack (Waist, C.Waist_Results, Fields);
   function P is new Pack (Complex, C.Complex_Results, Fields);
   function P is new Pack (C.Spots, C.Spot_Results, Fields);
   function Evaluate (N : String; A : Number_Array) return Results.Result;
   function Evaluate (N : String; A : Number_Array) return Results.Result is
      function V (I : Positive) return Real
      is (Real (A (I)));
   begin
      if N = "g_parameter" then
         return P (C.G_Parameter (V (1), V (2)));
      elsif N = "cavity_waist" then
         return P (C.Cavity_Waist (V (1), V (2), V (3), V (4)));
      elsif N = "mirror_spot_radii" then
         return P (C.Mirror_Spot_Radii (V (1), V (2), V (3), V (4)));
      elsif N = "gouy_phase_one_pass" then
         return P (C.Gouy_Phase_One_Pass (V (1), V (2), V (3)));
      elsif N = "round_trip_stability" then
         return P (C.Round_Trip_Stability ((V (1), V (2), V (3), V (4))));
      elsif N = "round_trip_q" then
         return P (C.Round_Trip_Q ((V (1), V (2), V (3), V (4))));
      elsif N = "round_trip_gouy" then
         return P (C.Round_Trip_Gouy ((V (1), V (2), V (3), V (4))));
      elsif N = "rayleigh_range" then
         return P (G.Rayleigh_Range (V (1), V (2), V (3)));
      elsif N = "beam_radius" then
         return P (G.Beam_Radius (V (1), V (2), V (3)));
      elsif N = "wavefront_curvature" then
         return P (G.Wavefront_Curvature (V (1), V (2)));
      elsif N = "gouy_phase" then
         return P (G.Gouy_Phase (V (1), V (2)));
      elsif N = "divergence_half_angle" then
         return P (G.Divergence_Half_Angle (V (1), V (2), V (3)));
      elsif N = "waist_from_beam" then
         return P (G.Waist_From_Beam (V (1), V (2), V (3), V (4)));
      elsif N = "rayleigh_range_m2" then
         return P (G.Rayleigh_Range_M2 (V (1), V (2), V (3), V (4)));
      elsif N = "divergence_half_angle_m2" then
         return P (G.Divergence_Half_Angle_M2 (V (1), V (2), V (3), V (4)));
      elsif N = "gouy_phase_hermite_gauss" then
         return
           P
             (G.Gouy_Phase_Hermite_Gauss
                (V (1),
                 V (2),
                 Interfaces.Unsigned_32 (A (3)),
                 Interfaces.Unsigned_32 (A (4))));
      else
         return
           P
             (G.Gouy_Phase_Laguerre_Gauss
                (V (1),
                 V (2),
                 Interfaces.Unsigned_32 (A (3)),
                 Interfaces.Integer_32 (A (4))));
      end if;
   end Evaluate;
   --  Given generated rows, when replayed, then O/X and error names agree.
   procedure Replay (Path : String; Expected : Natural; Extra : Boolean);
   procedure Replay (Path : String; Expected : Natural; Extra : Boolean) is
      Data  : Table := Read (Path);
      Count : Natural := 0;
   begin
      if Extra then
         Data.Rows.Prepend (Data.Columns);
         Data.Columns :=
           Parse ("function|variant|args|error|o|o_dec|scale|k|x", '|')
             .Columns;
      end if;
      for Row in 1 .. Natural (Data.Rows.Length) loop
         declare
            N        : constant String := Cell (Data, Row, "function");
            Selected : constant Boolean :=
              Extra
              or N = "g_parameter"
              or N = "cavity_waist"
              or N = "mirror_spot_radii"
              or N = "gouy_phase_one_pass"
              or N = "rayleigh_range"
              or N = "beam_radius"
              or N = "wavefront_curvature"
              or N = "gouy_phase"
              or N = "divergence_half_angle"
              or N = "waist_from_beam";
         begin
            if Selected then
               Count := Count + 1;
               declare
                  R       : constant Results.Result :=
                    Evaluate (N, Numbers (Cell (Data, Row, "args")));
                  Err     : constant String := Cell (Data, Row, "error");
                  Variant : constant String := Cell (Data, Row, "variant");
                  Index   : constant Positive :=
                    (if Variant = "position"
                       or Variant = "mirror_2"
                       or Ada.Strings.Fixed.Tail (Variant, 3) = ".im"
                     then 2
                     else 1);
               begin
                  Assert (R.Success = (Err = "-"), N & Row'Image);
                  if R.Success then
                     Check
                       (R.Value (Index),
                        Number (Cell (Data, Row, "o")),
                        Number (Cell (Data, Row, "scale")),
                        Number (Cell (Data, Row, "k")),
                        Optional (Cell (Data, Row, "x")));
                  else
                     Assert
                       ((Err = "NoValue" and R.Kind = No_Value)
                        or else (R.Kind = Invalid_Input
                                 and then (R.Failure.Name = Err
                                           or else "InvalidInput:"
                                                   & R.Failure.Name
                                                   = Err)),
                        N & Row'Image & Display (R.Failure));
                  end if;
               end;
            end if;
         end;
      end loop;
      Assert (Count = Expected, Path & Count'Image);
   end Replay;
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
   --  Given round-trip rows, when q is propagated, then it is a fixed point.
   procedure Fixed_Points;
   procedure Fixed_Points is
      Data : constant Table :=
        Read
          ((if Real'Size = Float'Size
            then "tests/data/round_trip_f32.tsv"
            else "tests/data/round_trip.tsv"));
   begin
      for Row in 1 .. Natural (Data.Rows.Length) loop
         if Cell (Data, Row, "error") = "-" then
            declare
               A     : constant Number_Array :=
                 Numbers (Cell (Data, Row, "args"));
               M     : constant Ray_Matrix :=
                 (Real (A (1)), Real (A (2)), Real (A (3)), Real (A (4)));
               Q     : constant Complex := C.Round_Trip_Q (M).Value;
               F     : constant Complex := B.Transform_Q (M, Q).Value;
               Trace : constant Real := C.Round_Trip_Stability (M).Value;
               Bound : constant Real :=
                 Real (Number (Cell (Data, Row, "k")))
                 * Epsilon
                 * Math.Hypot (Q.Re, Q.Im)
                 / Math.Sqrt ((One - Trace) * (One + Trace));
            begin
               Assert
                 (Q.Im > Zero
                  and abs (F.Re - Q.Re) <= Bound
                  and abs (F.Im - Q.Im) <= Bound,
                  "round-trip fixed point");
            end;
         end if;
      end loop;
   end Fixed_Points;
begin
   Replay
     ((if Real'Size = Float'Size
       then "tests/fixtures/values_f32.tsv"
       else "tests/fixtures/values.tsv"),
      (if Real'Size = Float'Size then 477 else 481),
      False);
   Replay
     ((if Real'Size = Float'Size
       then "tests/data/m2_beam_f32.tsv"
       else "tests/data/m2_beam.tsv"),
      442,
      True);
   Replay
     ((if Real'Size = Float'Size
       then "tests/data/round_trip_f32.tsv"
       else "tests/data/round_trip.tsv"),
      (if Real'Size = Float'Size then 45 else 48),
      True);
   Gaussian_Properties;
   Cavity_Properties;
   Mode_Properties;
   Fixed_Points;
end Cavity_Gaussian_Tests;
