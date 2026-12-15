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
   QL         : constant String := "transform_q";
   WA         : constant String := "waist_after_system";
   OV         : constant String := "mode_overlap";
   MM         : constant String := "mode_matching_distances";
   CP         : constant String := "cardinal_points";
   SI         : constant String := "system_image";
   MC         : constant String := "matrix_from_cardinal";
   Beam_Names : constant Fixture_Tables.Fields.Vector :=
     Parse
       (QL & "|" & WA & "|" & OV & "|" & MM & "|" & CP & "|" & SI & "|" & MC,
        '|')
       .Columns;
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
   Cavity_Names : constant Fixture_Tables.Fields.Vector :=
     Parse ("type|is|g_parameter|cavity_waist|mirror_spot_radii|gouy_phase_one_pass|rayleigh_range|beam_radius|wavefront_curvature|gouy_phase|divergence_half_angle|waist_from_beam|round_trip_stability|round_trip_q|round_trip_gouy|gouy_phase <<cut 56 chars by kit>>
   function Evaluate_Cavity
     (N : String; A : Number_Array) return Results.Result;
   function Evaluate_Cavity
     (N : String; A : Number_Array) return Results.Result
   is
      function V (I : Positive) return Real
      is (Real (A (I)));
      function U (I : Positive) return Interfaces.Unsigned_32
      is (Interfaces.Unsigned_32 (A (I)));
   begin
      return
        (case Cavity_Names.Find_Index (N) is
           when 3 =>
             Pack_Result (CC.G_Parameter (V (1), V (2))),
           when 4 =>
             Pack_Result (CC.Cavity_Waist (V (1), V (2), V (3), V (4))),
           when 5 =>
             Pack_Result (CC.Mirror_Spot_Radii (V (1), V (2), V (3), V (4))),
           when 6 =>
             Pack_Result (CC.Gouy_Phase_One_Pass (V (1), V (2), V (3))),
           when 13 =>
             Pack_Result
               (CC.Round_Trip_Stability ((V (1), V (2), V (3), V (4)))),
           when 14 =>
             Pack_Result (CC.Round_Trip_Q ((V (1), V (2), V (3), V (4)))),
           when 15 =>
             Pack_Result (CC.Round_Trip_Gouy ((V (1), V (2), V (3), V (4)))),
           when 7 =>
             Pack_Result (G.Rayleigh_Range (V (1), V (2), V (3))),
           when 8 =>
             Pack_Result (G.Beam_Radius (V (1), V (2), V (3))),
           when 9 =>
             Pack_Result (G.Wavefront_Curvature (V (1), V (2))),
           when 10 =>
             Pack_Result (G.Gouy_Phase (V (1), V (2))),
           when 11 =>
             Pack_Result (G.Divergence_Half_Angle (V (1), V (2), V (3))),
           when 12 =>
             Pack_Result (G.Waist_From_Beam (V (1), V (2), V (3), V (4))),
           when rayleigh_range_m2         =>
             Pack_Result (G.Rayleigh_Range_M2 (V (1), V (2), V (3), V (4))),
           when divergence_half_angle_m2  =>
             Pack_Result
               (G.Divergence_Half_Angle_M2 (V (1), V (2), V (3), V (4))),
           when 16 =>
             Pack_Result
               (G.Gouy_Phase_Hermite_Gauss (V (1), V (2), U (3), U (4))),
           when 17 =>
             Pack_Result
               (G.Gouy_Phase_Laguerre_Gauss
                  (V (1), V (2), U (3), Interfaces.Integer_32 (A (4))))),
           when others => raise Fixture_Error);
   end Evaluate_Cavity;
   function Evaluate (Name : String; A : Vector) return Results.Result;
   function Evaluate (Name : String; A : Vector) return Results.Result is
      function M return Ray_Matrix
      is ((A (1), A (2), A (3), A (4)));
   begin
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
      M     : constant Ray_Matrix := (A (1), A (2), A (3), A (4));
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
   procedure Check_Overlap (Data : Table; Row : Positive; R : Results.Result);
   procedure Check_Overlap (Data : Table; Row : Positive; R : Results.Result)
   is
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
   end Check_Overlap;
   procedure Check_Row (Data : Table; Row : Positive; Name : String);
   procedure Check_Row (Data : Table; Row : Positive; Name : String) is
      R       : constant Results.Result :=
        (if Cavity_Only
         then Evaluate_Cavity (Name, Numbers (Cell (Data, Row, "args")))
         else Evaluate (Name, Convert (Numbers (Cell (Data, Row, "args")))));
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
            Check_Overlap (Data, Row, R);
         end if;
         if Name = MM then
            Check_Matching
              (Convert (Numbers (Cell (Data, Row, "args"))),
               R.Value,
               Real (K (1) * Long_Floa
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 10112 bytes)
