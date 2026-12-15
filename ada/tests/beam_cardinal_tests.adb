with Interfaces;
with Ada.Strings.Fixed;
with Ricemath_Paraxial.Cavity;
with Ricemath_Paraxial.Gaussian;
with Ricemath_Paraxial.Real_Math;
with AUnit.Assertions;  use AUnit.Assertions;
with Fixture_Tables;    use Fixture_Tables;
with Fixture_Replay;
with Ricemath_Paraxial; use Ricemath_Paraxial;
with Ricemath_Paraxial.Beam;
with Ricemath_Paraxial.Cardinal;
--  Tests exercise IEEE arithmetic outside SPARK.

procedure Beam_Cardinal_Tests with SPARK_Mode => Off is
   package T is new Real_Types (Real);
   use T;
   package B is new Ricemath_Paraxial.Beam (Real, T);
   package C is new Ricemath_Paraxial.Cardinal (Real, T);
   package CC is new Ricemath_Paraxial.Cavity (Real, T);
   package G is new Ricemath_Paraxial.Gaussian (Real, T);
   package Math is new Real_Math (Real, T);
   type Vector is array (Positive range <>) of Real;
   type Cardinal_Field is
     (Power,
      Front_Focal_Point,
      Back_Focal_Point,
      Front_Principal_Point,
      Back_Principal_Point,
      Front_Nodal_Point,
      Back_Nodal_Point);
   subtype Output is Vector (1 .. 7);
   package Results is new Result_Types (Output);
   procedure Check is new Fixture_Replay.Check_Value (Real);
   QL           : constant String := "transform_q";
   WA           : constant String := "waist_after_system";
   OV           : constant String := "mode_overlap";
   MM           : constant String := "mode_matching_distances";
   CP           : constant String := "cardinal_points";
   SI           : constant String := "system_image";
   MC           : constant String := "matrix_from_cardinal";
   Beam_Names   : constant Fixture_Tables.Fields.Vector :=
     Parse
       (QL & "|" & WA & "|" & OV & "|" & MM & "|" & CP & "|" & SI & "|" & MC,
        '|')
       .Columns;
   Cavity_Names : constant Fixture_Tables.Fields.Vector :=
     Parse
       ("g_parameter|cavity_waist|mirror_spot_radii|gouy_phase_one_pass|"
        & "rayleigh_range|beam_radius|wavefront_curvature|gouy_phase|"
        & "divergence_half_angle|waist_from_beam|round_trip_stability|"
        & "round_trip_q|round_trip_gouy|rayleigh_range_m2|"
        & "divergence_half_angle_m2|gouy_phase_hermite_gauss|"
        & "gouy_phase_laguerre_gauss",
        '|')
       .Columns;
   Names        : constant Fixture_Tables.Fields.Vector :=
     (if Cavity_Only then Cavity_Names else Beam_Names);
   function Good (V : Vector) return Results.Result
   is ((True, No_Value, 0, 0, V & Vector'(1 .. 7 - V'Length => 0.0)));
   generic
      type Item is private;
      with package R is new Result_Types (Item);
      with function Fields (V : Item) return Vector;
   function Pack (V : R.Result) return Results.Result;
   function Pack (V : R.Result) return Results.Result
   is (if V.Success
       then Good (Fields (V.Value))
       else Results.Fail (V.Failure));
   function Fields (V : Complex) return Vector
   is ([V.Re, V.Im]);
   function Fields (V : Waist) return Vector
   is ([V.Radius, V.Position]);
   function Fields (V : Real) return Vector
   is ([V, V]);
   function Fields (V : B.Distances) return Vector
   is ([V.First, V.Second]);
   function Fields (V : Image) return Vector
   is ([V.Distance, V.Magnification]);
   function Fields (V : Ray_Matrix) return Vector
   is ([V.A, V.B, V.C, V.D]);
   function Fields (V : T.Cardinal_Points) return Vector
   is ([V.Power,
        V.Front_Focal_Point,
        V.Back_Focal_Point,
        V.Front_Principal_Point,
        V.Back_Principal_Point,
        V.Front_Nodal_Point,
        V.Back_Nodal_Point]);
   function Pack_Result is new Pack (Complex, B.Complex_Results, Fields);
   function Pack_Result is new Pack (Waist, B.Waist_Results, Fields);
   function Pack_Result is new Pack (Real, B.Scalar_Results, Fields);
   function Pack_Result is new Pack (B.Distances, B.Distance_Results, Fields);
   function Pack_Result is new Pack (Image, C.Image_Results, Fields);
   function Pack_Result is new Pack (Ray_Matrix, C.Matrix_Results, Fields);
   function Pack_Result is new
     Pack (T.Cardinal_Points, C.Cardinal_Results, Fields);
   function Fields (V : CC.Spots) return Vector
   is ([V.First, V.Second]);
   function Pack_Result is new Pack (Real, CC.Scalar_Results, Fields);
   function Pack_Result is new Pack (Waist, CC.Waist_Results, Fields);
   function Pack_Result is new Pack (Complex, CC.Complex_Results, Fields);
   function Pack_Result is new Pack (CC.Spots, CC.Spot_Results, Fields);
   function Pack_Result is new Pack (Real, G.Scalar_Results, Fields);
   function Pack_Result is new Pack (Waist, G.Waist_Results, Fields);
   type Function_Name is
     (g_parameter,
      cavity_waist,
      mirror_spot_radii,
      gouy_phase_one_pass,
      rayleigh_range,
      beam_radius,
      wavefront_curvature,
      gouy_phase,
      divergence_half_angle,
      waist_from_beam,
      round_trip_stability,
      round_trip_q,
      round_trip_gouy,
      rayleigh_range_m2,
      divergence_half_angle_m2,
      gouy_phase_hermite_gauss,
      gouy_phase_laguerre_gauss);
   function Evaluate_Cavity (N : String; A : Vector) return Results.Result;
   function Evaluate_Cavity (N : String; A : Vector) return Results.Result is
      function V (I : Positive) return Real
      is (Real (A (I)));
      function U (I : Positive) return Interfaces.Unsigned_32
      is (Interfaces.Unsigned_32 (A (I)));
   begin
      return
        (case Function_Name'Value (N) is
           when g_parameter               =>
             Pack_Result (CC.G_Parameter (V (1), V (2))),
           when cavity_waist              =>
             Pack_Result (CC.Cavity_Waist (V (1), V (2), V (3), V (4))),
           when mirror_spot_radii         =>
             Pack_Result (CC.Mirror_Spot_Radii (V (1), V (2), V (3), V (4))),
           when gouy_phase_one_pass       =>
             Pack_Result (CC.Gouy_Phase_One_Pass (V (1), V (2), V (3))),
           when round_trip_stability      =>
             Pack_Result
               (CC.Round_Trip_Stability ((V (1), V (2), V (3), V (4)))),
           when round_trip_q              =>
             Pack_Result (CC.Round_Trip_Q ((V (1), V (2), V (3), V (4)))),
           when round_trip_gouy           =>
             Pack_Result (CC.Round_Trip_Gouy ((V (1), V (2), V (3), V (4)))),
           when rayleigh_range            =>
             Pack_Result (G.Rayleigh_Range (V (1), V (2), V (3))),
           when beam_radius               =>
             Pack_Result (G.Beam_Radius (V (1), V (2), V (3))),
           when wavefront_curvature       =>
             Pack_Result (G.Wavefront_Curvature (V (1), V (2))),
           when gouy_phase                =>
             Pack_Result (G.Gouy_Phase (V (1), V (2))),
           when divergence_half_angle     =>
             Pack_Result (G.Divergence_Half_Angle (V (1), V (2), V (3))),
           when waist_from_beam           =>
             Pack_Result (G.Waist_From_Beam (V (1), V (2), V (3), V (4))),
           when rayleigh_range_m2         =>
             Pack_Result (G.Rayleigh_Range_M2 (V (1), V (2), V (3), V (4))),
           when divergence_half_angle_m2  =>
             Pack_Result
               (G.Divergence_Half_Angle_M2 (V (1), V (2), V (3), V (4))),
           when gouy_phase_hermite_gauss  =>
             Pack_Result
               (G.Gouy_Phase_Hermite_Gauss (V (1), V (2), U (3), U (4))),
           when gouy_phase_laguerre_gauss =>
             Pack_Result
               (G.Gouy_Phase_Laguerre_Gauss
                  (V (1), V (2), U (3), Interfaces.Integer_32 (A (4)))));
   end Evaluate_Cavity;
   function Evaluate (Name : String; A : Vector) return Results.Result;
   function Evaluate (Name : String; A : Vector) return Results.Result is
      function M return Ray_Matrix
      is ((A (1), A (2), A (3), A (4)));
   begin
      if Cavity_Only then
         return Evaluate_Cavity (Name, A);
      end if;
      return
        (if Name = QL
         then Pack_Result (B.Transform_Q (M, (A (5), A (6))))
         elsif Name = WA
         then
           Pack_Result
             (B.Waist_After_System (M, (A (5), A (6)), A (7), A (8), A (9)))
         elsif Name = OV
         then Pack_Result (B.Mode_Overlap ((A (1), A (2)), (A (3), A (4))))
         elsif Name = MM
         then
           Pack_Result
             (B.Mode_Matching_Distances (A (1), A (2), A (3), A (4), A (5)))
         elsif Name = CP
         then Pack_Result (C.Cardinal_Points (M, A (5), A (6)))
         elsif Name = SI
         then Pack_Result (C.System_Image (M, A (5)))
         else
           Pack_Result
             (C.Matrix_From_Cardinal (A (1), A (2), A (3), A (4), A (5))));
   end Evaluate;
   function Convert (A : Number_Array) return Vector
   is ([for V of A => From_F64 (V)]);
   procedure Check_Matching (A : Vector; R : Output; Bound : Real);
   procedure Check_Matching (A : Vector; R : Output; Bound : Real) is
      D1, D2 : Real;
   begin
      for Branch in 1 .. 2 loop
         D1 := (if Branch = 1 then R (1) else 2.0 * A (3) - R (1));
         D2 := (if Branch = 1 then R (2) else 2.0 * A (3) - R (2));
         declare
            W : constant B.Waist_Results.Result :=
              B.Waist_After_System
                ((1.0 - D2 / A (3),
                  D1 + D2 * (1.0 - D1 / A (3)),
                  -1.0 / A (3),
                  1.0 - D1 / A (3)),
                 (A (1), 0.0),
                 A (4),
                 A (5),
                 A (5));
         begin
            Assert
              (W.Success
               and then abs (W.Value.Radius - A (2)) <= Bound
               and then abs W.Value.Position <= Bound,
               "both matching solutions");
         end;
      end loop;
   end Check_Matching;
   --  Given a stable matrix, when q is propagated, then q is a fixed point.
   procedure Check_Fixed (A : Vector; K : Real);
   procedure Check_Fixed (A : Vector; K : Real) is
      M     : constant Ray_Matrix :=
        (Real (A (1)), Real (A (2)), Real (A (3)), Real (A (4)));
      Q     : constant Complex := CC.Round_Trip_Q (M).Value;
      F     : constant Complex := B.Transform_Q (M, Q).Value;
      Trace : constant Real := CC.Round_Trip_Stability (M).Value;
      Bound : constant Real :=
        K
        * Epsilon
        * Math.Hypot (Q.Re, Q.Im)
        / Math.Sqrt ((One - Trace) * (One + Trace));
   begin
      Assert
        (Q.Im > Zero
         and abs (F.Re - Q.Re) <= Bound
         and abs (F.Im - Q.Im) <= Bound,
         "round-trip fixed point");
   end Check_Fixed;
   procedure Check_Row (Data : Table; Row : Positive; Name : String);
   procedure Check_Row (Data : Table; Row : Positive; Name : String) is
      R       : constant Results.Result :=
        Evaluate (Name, Convert (Numbers (Cell (Data, Row, "args"))));
      Err     : constant String := Cell (Data, Row, "error");
      O       : constant Number_Array := Numbers (Cell (Data, Row, "o"));
      S       : constant Number_Array := Numbers (Cell (Data, Row, "scale"));
      K       : constant Number_Array := Numbers (Cell (Data, Row, "k"));
      X       : constant Number_Array := Numbers (Cell (Data, Row, "x"));
      Variant : constant String :=
        (if Cavity_Only or Name = QL or Name = WA or Name = CP
         then Cell (Data, Row, "variant")
         else "");
      Index   : Positive := 1;
   begin
      Assert (R.Success = (Err = "-"), Name & Row'Image);
      if not R.Success then
         Assert
           ((Err = "NoValue" and R.Kind = No_Value)
            or else (R.Kind = Invalid_Input
                     and then (R.Failure.Name = Err
                               or else "InvalidInput:" & R.Failure.Name
                                       = Err)),
            Name & Row'Image & ": " & Display (R.Failure));
      else
         if Name = CP then
            Index := Cardinal_Field'Pos (Cardinal_Field'Value (Variant)) + 1;
         elsif Variant = "im"
           or Variant = "position"
           or Variant = "mirror_2"
           or Ada.Strings.Fixed.Tail (Variant, 3) = ".im"
         then
            Index := 2;
         end if;
         if Name = OV then
            declare
               A         : constant Vector :=
                 Convert (Numbers (Cell (Data, Row, "args")));
               Reverse_Q : constant Results.Result :=
                 Evaluate (OV, [A (3), A (4), A (1), A (2)]);
               Self      : constant Results.Result :=
                 Evaluate (OV, [A (1), A (2), A (1), A (2)]);
            begin
               Assert
                 (Reverse_Q.Success and then Self.Success,
                  "overlap properties succeed");
               Assert
                 (abs (R.Value (1) - Reverse_Q.Value (1)) <= 8.0 * Epsilon
                  and abs (Self.Value (1) - One) <= 8.0 * Epsilon
                  and R.Value (1) > Zero
                  and R.Value (1) <= One,
                  "overlap symmetry, identity and bounds");
            end;
         end if;
         if Name = MM then
            Check_Matching
              (Convert (Numbers (Cell (Data, Row, "args"))),
               R.Value,
               Real (K (1) * Long_Float (Epsilon) * (S (1) + S (2))));
         end if;
         if Ada.Strings.Fixed.Head (Name, 11) = "round_trip_" then
            Check_Fixed
              (Convert (Numbers (Cell (Data, Row, "args"))), Real (K (1)));
         end if;
         for J in O'Range loop
            Check
              (R.Value (Index + J - 1),
               O (J),
               S (J),
               K (if K'Length = 1 then 1 else J),
               (if X'Length = O'Length and Name /= MM
                then (True, X (J))
                else (Present => False)));
         end loop;
      end if;
   end Check_Row;
   procedure Replay (Path : String; Expected : Natural; Header : String := "");
   procedure Replay (Path : String; Expected : Natural; Header : String := "")
   is
      Data  : Table := Read (Path);
      Count : Natural := 0;
   begin
      if Header /= "" then
         Data.Rows.Prepend (Data.Columns);
         Data.Columns :=
           Parse
             ("function|"
              & (if Header = "|" then "" else Header)
              & "args|error|o|"
              & (if Cavity_Only then "o_dec|" else "")
              & "scale|k|x",
              '|')
             .Columns;
      end if;
      for Row in 1 .. Natural (Data.Rows.Length) loop
         declare
            Name : constant String := Cell (Data, Row, "function");
         begin
            if Names.Contains (Name) then
               Count := Count + 1;
               Check_Row (Data, Row, Name);
            end if;
         end;
      end loop;
      Assert (Count = Expected, Path & " row count" & Count'Image);
   end Replay;
   procedure Near (Got, Want : Output; Bound : Real := 64.0 * Epsilon);
   procedure Near (Got, Want : Output; Bound : Real := 64.0 * Epsilon) is
   begin
      for I in Got'Range loop
         Assert
           (abs (Got (I) - Want (I)) <= Bound * (1.0 + abs Want (I)),
            "property field" & I'Image);
      end loop;
   end Near;
   procedure Expect_Error
     (Name : String; A : Vector; Kind : Status_Kind; Input : String := "");
   procedure Expect_Error
     (Name : String; A : Vector; Kind : Status_Kind; Input : String := "")
   is
      R : constant Results.Result := Evaluate (Name, A);
   begin
      Assert
        (not R.Success
         and then R.Kind = Kind
         and then (Kind = No_Value or else R.Failure.Name = Input),
         "error order: " & Name);
   end Expect_Error;
   function V (Name : String; A : Vector) return Output;
   function V (Name : String; A : Vector) return Output is
      R : constant Results.Result := Evaluate (Name, A);
   begin
      Assert (R.Success, Name & " success");
      return R.Value;
   end V;
   function Lens (F : Real) return Vector
   is ([1.0, 0.0, -1.0 / F, 1.0]);
   --  Given Rust property cases, when transformed, then composition agrees.
   procedure Product_Cases;
   procedure Product_Cases is
      type Cases is array (Positive range <>) of Vector (1 .. 4);
      Inputs      : constant Cases :=
        [[0.5, 0.2, 0.3, 1.2],
         [-0.4, 2.0, -1.0, 0.25],
         [1.5, -3.0, 0.0, 4.0],
         [0.1, 0.1, 10.0, 0.01]];
      Step, Whole : Output;
   begin
      for A of Inputs loop
         Step := V (QL, Lens (A (2)) & [A (3), A (4)]);
         Step := V (QL, [1.0, A (1), 0.0, 1.0, Step (1), Step (2)]);
         Whole :=
           V
             (QL,
              [1.0 - A (1) / A (2), A (1), -1.0 / A (2), 1.0, A (3), A (4)]);
         Near (Whole, Step);
      end loop;
   end Product_Cases;
   --  Given finite q, when det(m)<0, then transform_q keeps its signed Im.
   procedure Signed_And_Ordered;
   procedure Signed_And_Ordered is
      R : constant Output := V (QL, [1.0, 0.0, 0.0, -1.0, 1.0, 2.0]);
   begin
      Near (R, [-1.0, -2.0, others => 0.0], 0.0);
      Expect_Error (QL, [NaN, 0.0, 0.0, 1.0, NaN, 0.0], Invalid_Input, "m");
      Expect_Error
        (WA,
         [1.0, 0.0, 0.0, 1.0, 0.0, NaN, 0.0, 0.0, 0.0],
         Invalid_Input,
         "waist");
      Expect_Error
        (CP, [1.0, 0.0, 0.0, 1.0, 1.0, Infinity], Invalid_Input, "index_out");
      for Z of Vector'(0.0, -0.0, Min_Positive) loop
         Expect_Error (CP, [4.0, 0.0, Z, 1.0, 1.0, 1.0], No_Value);
      end loop;
      Expect_Error (CP, [1.0, 0.0, -2.0, 1.0, 1.0, Max], No_Value);
   end Signed_And_Ordered;
   procedure Properties;
   procedure Properties is
      Q         : constant Output := V (QL, [1.0, 0.0, 0.0, 1.0, -1.25, 0.5]);
      R, Points : Output;
   begin
      Near (Q, [-1.25, 0.5, others => 0.0], 0.0);
      for D of Vector'(0.75, -0.5) loop
         Near
           (V (QL, [1.0, D, 0.0, 1.0, 0.25, 0.5]),
            [0.25 + D, 0.5, others => 0.0],
            0.0);
      end loop;
      for Im of Vector'(0.0, -1.0, -0.0) loop
         Expect_Error (QL, [1.0, 0.0, 0.0, 1.0, 1.0, Im], Invalid_Input, "q");
      end loop;
      Expect_Error
        (WA, [1.0, 0.0, 0.0, -1.0, 0.001, 0.0, 1.0e-6, 1.0, 1.0], No_Value);
      for F of Vector'(0.125, 0.3, 2.0, -0.5) loop
         Points := V (CP, Lens (F) & [1.0, 1.0]);
         Near (Points, [1.0 / F, -F, F, others => 0.0]);
      end loop;
      for I in 1 .. 3 loop
         declare
            F : constant Real :=
              (case I is
                 when 1      => 1.0,
                 when 2      => 2.0,
                 when others => 0.25);
            W : constant Real :=
              (case I is
                 when 1      => 1.0,
                 when 2      => 0.5,
                 when others => From_F64 (0.8));
         begin
            R := V (WA, Lens (F) & [W, 0.0, Pi * W * W / F, 1.0, 1.0]);
            Near
              (R,
               [W / Real (Long_Float'(1.4142135623730951)),
                F / 2.0,
                others => 0.0]);
         end;
      end loop;
   end Properties;
   procedure Cardinal_Properties;
   procedure Cardinal_Properties is
      R, Points : Output;
      M         : Ray_Matrix;
   begin
      for P of Vector'(-3.0, 0.125, 2.0) loop
         R := V (MC, [P, -0.25, 0.125, 1.0, 1.5]);
         M := (R (1), R (2), R (3), R (4));
         Points := V (CP, [M.A, M.B, M.C, M.D, 1.0, 1.5]);
         Assert (abs (Points (1) - P) <= 64.0 * Epsilon, "power");
         Assert (abs (Points (4) + 0.25) <= 64.0 * Epsilon, "front H");
         Assert (abs (Points (5) - 0.125) <= 64.0 * Epsilon, "back H");
         Assert
           (abs (M.A * M.D - M.B * M.C - 1.0 / 1.5) <= 64.0 * Epsilon,
            "determinant");
      end loop;
      Expect_Error (CP, [1.0, NaN, 0.0, 1.0, 0.0, 0.0], Invalid_Input, "m");
      Assert (abs (-M.C * Points (2) + M.D) <= 64.0 * Epsilon, "front focus");
      Assert
        (abs (Points (3) - Points (5) - 1.5 / Points (1)) <= 64.0 * Epsilon,
         "back focal length");
      for D of Vector'(-0.25, 0.125) loop
         R := V (CP, [M.A, M.B - M.A * D, M.C, M.D - M.C * D, 1.0, 1.5]);
         Near
           (R,
            [Points (1),
             Points (2) - D,
             Points (3),
             Points (4) - D,
             Points (5),
             Points (6) - D,
             Points (7)]);
      end loop;
      Expect_Error
        (CP, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], Invalid_Input, "index_in");
      Expect_Error (CP, [4.0, 0.0, Min_Positive, 1.0, 1.0, 1.0], No_Value);
      Expect_Error (OV, [NaN, 0.0, NaN, 0.0], Invalid_Input, "q1");
      Expect_Error (MM, [0.0, NaN, 0.0, 0.0, 0.0], Invalid_Input, "waist_in");
      Expect_Error (MM, [Max, 1.0, 1.0, 1.0, 1.0], No_Value);
      R := V (MM, [1.0, 1.0, Pi, 1.0, 1.0]);
      Near (R, [Pi, Pi, others => 0.0], 0.0);
   end Cardinal_Properties;
   --  Given optical identities, when evaluated, then the ray relations hold.
   procedure Optical_Identities;
   procedure Optical_Identities is
      R, Points : Output;
      M         : constant Vector :=
        [1.0 - 0.07 / 0.3,
         0.02 + 0.07 * (1.0 - 0.02 / 0.3),
         -1.0 / 0.3,
         1.0 - 0.02 / 0.3];
   begin
      Points := V (CP, M & [1.0, 1.0]);
      Assert
        (abs (-M (3) * Points (2) + M (4)) <= 64.0 * Epsilon,
         "front focus emits parallel ray");
      Assert
        (abs (Points (6) - Points (4)) <= Zero
         and abs (Points (7) - Points (5)) <= Zero,
         "nodal equals principal in one medium");
      Points := V (CP, [1.0, 0.0, -0.5 / 1.5 / 0.02, 1.0 / 1.5, 1.0, 1.5]);
      Assert
        (abs (Points (3) - Points (5) - 1.5 / Points (1)) <= 64.0 * Epsilon,
         "back focal length in different media");
      Assert
        (abs (Points (4) - Points (2) - 1.0 / Points (1)) <= 64.0 * Epsilon,
         "front focal length in different media");
      for F of Vector'(-2.0, 0.25, 3.0) loop
         for S of Vector'(-3.0, 0.0, 0.125, 0.5, 4.0) loop
            R := V (SI, Lens (F) & [S]);
            Near (R, [S * F / (S - F), -F / (S - F), others => 0.0]);
         end loop;
      end loop;
   end Optical_Identities;
begin
   if Cavity_Only then
      declare
         Suffix : constant String :=
           (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
      begin
         Replay
           ("tests/fixtures/values" & Suffix,
            (if Real'Machine_Mantissa = 24 then 477 else 481));
         Replay ("tests/data/m2_beam" & Suffix, 442, "variant|");
         Replay
           ("tests/data/round_trip" & Suffix,
            (if Real'Machine_Mantissa = 24 then 45 else 48),
            "variant|");
      end;
      return;
   end if;
   Product_Cases;
   Optical_Identities;
   Signed_And_Ordered;
   Properties;
   Cardinal_Properties;
   if Real'Machine_Mantissa = 24 then
      Replay ("tests/fixtures/values_f32.tsv", 221);
      Replay ("tests/data/mode_matching_f32.tsv", 40, "variant|");
      Replay ("tests/data/system_image_f32.tsv", 40, "|");
   else
      Replay ("tests/fixtures/values.tsv", 221);
      Replay ("tests/data/mode_matching.tsv", 40, "variant|");
      Replay ("tests/data/system_image.tsv", 40, "|");
   end if;
end Beam_Cardinal_Tests;
