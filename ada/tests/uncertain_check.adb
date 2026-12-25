with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with Interfaces;
with Fixture_Tables;        use Fixture_Tables;
with Ricemath_Paraxial;     use Ricemath_Paraxial;
with Ricemath_Paraxial.Gaussian;
with Ricemath_Paraxial.Beam;
with Ricemath_Paraxial.Cardinal;
with Ricemath_Paraxial.Cavity;
with Ricemath_Paraxial.Lens;
with Ricemath_Paraxial.Matrix;
with Ricemath_Paraxial.Seidel;

--  Standalone checks of the uncertain Ada calls (no AUnit needed).
--  Given/When/Then scenarios: tests/features/ada_uncertain.feature.
--  The checks use IEEE floating arithmetic outside SPARK.

procedure Uncertain_Check with SPARK_Mode => Off is
   Failures : Natural := 0;

   procedure Expect (Condition : Boolean; Label : String);
   procedure Expect (Condition : Boolean; Label : String) is
   begin
      if not Condition then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("FAIL: " & Label);
      end if;
   end Expect;

   generic
      type Real is digits <>;
      Name : String;
   procedure Run;

   procedure Run is
      package T is new Real_Types (Real);
      use T;
      package M is new Ricemath_Paraxial.Matrix (Real, T);
      package U renames M.U;
      use U;
      package GA is new Ricemath_Paraxial.Gaussian (Real, T);
      package LE is new Ricemath_Paraxial.Lens (Real, T);
      package CV is new Ricemath_Paraxial.Cavity (Real, T);
      package SE is new Ricemath_Paraxial.Seidel (Real, T);
      package BE is new Ricemath_Paraxial.Beam (Real, T);
      package CA is new Ricemath_Paraxial.Cardinal (Real, T);
      Tolerance : constant Real := 1000.0 * Epsilon;

      function Close (A, B : Real) return Boolean
      is (abs (A - B) <= Tolerance * Real'Max (1.0, abs B));

      function Raises_With
        (Probe : access procedure; Text : String) return Boolean;
      function Raises_With
        (Probe : access procedure; Text : String) return Boolean is
      begin
         Probe.all;
         return False;
      exception
         when E : U.Uncertain_Error =>
            return
              Ada.Strings.Fixed.Index
                (Ada.Exceptions.Exception_Message (E), Text)
              > 0;
      end Raises_With;

      --  Scenario 'Plain literals compile without a qualified expression'.
      procedure Plain_Literals;
      procedure Plain_Literals is
         P  : constant M.Matrix_Results.Result := M.Propagation (0.5);
         Q  : constant U.Matrix_Output := M.Propagation ((0.5, 0.0));
         L  : constant M.Matrix_Results.Result := M.Thin_Lens (0.5);
         LU : constant U.Matrix_Output := M.Thin_Lens ((0.5, 0.0));
         K  : constant M.Matrix_Results.Result := M.Curved_Mirror (0.25);
         KU : constant U.Matrix_Output := M.Curved_Mirror ((0.25, 0.0));
         I  : constant M.Matrix_Results.Result :=
           M.Curved_Interface (0.1, 1.0, 1.5);
         IU : constant U.Matrix_Output :=
           M.Curved_Interface ((0.1, 0.0), (1.0, 0.0), (1.5, 0.0));
         D  : constant M.Scalar_Results.Result :=
           M.Determinant ((1.0, 0.5, -0.2, 1.1));
         DU : constant U.Output :=
           M.Determinant (((1.0, 0.0), (0.5, 0.0), (-0.2, 0.0), (1.1, 0.0)));
         C  : constant M.Matrix_Results.Result :=
           M.Compose ((1.0, 0.5, -0.2, 1.1), (0.9, 0.3, -0.4, 1.2));
         CU : constant U.Matrix_Output :=
           M.Compose
             (((1.0, 0.0), (0.5, 0.0), (-0.2, 0.0), (1.1, 0.0)),
              ((0.9, 0.0), (0.3, 0.0), (-0.4, 0.0), (1.2, 0.0)));
      begin
         Expect (P.Value.B = Q.B.Nominal and Q.B.Std_Dev = 0.0, "propagation");
         Expect (L.Value.C = LU.C.Nominal and LU.C.Std_Dev = 0.0, "thin_lens");
         Expect (K.Value.C = KU.C.Nominal, "curved_mirror");
         Expect
           (I.Value.C = IU.C.Nominal and I.Value.D = IU.D.Nominal,
            "curved_interface");
         Expect (D.Value = DU.Nominal and DU.Std_Dev = 0.0, "determinant");
         Expect
           (C.Value.A = CU.A.Nominal
            and C.Value.B = CU.B.Nominal
            and C.Value.C = CU.C.Nominal
            and C.Value.D = CU.D.Nominal
            and CU.D.Std_Dev = 0.0,
            "compose");
      end Plain_Literals;

      --  Scenario 'Forms a to m match reference': the gradient of the new
      --  forms for names a to m. The std_dev is tiny, so no output is
      --  unavailable. Gives False for a name that is not one of them.
      function Forms_A_To_M
        (F, O : String; X : Number_Array; Got : in out U.Real_Array)
         return Boolean;
      function Forms_A_To_M
        (F, O : String; X : Number_Array; Got : in out U.Real_Array)
         return Boolean
      is
         Tiny : constant Real := 1.0E-9;
         function C (I : Positive) return CV.U.Measured
         is (CV.U.Measured'(Real (X (I)), Tiny));
         function B (I : Positive) return BE.U.Measured
         is (BE.U.Measured'(Real (X (I)), Tiny));
         procedure Put (G : CV.U.Real_Array);
         procedure Put (G : CV.U.Real_Array) is
         begin
            for I in G'Range loop
               Got (I) := G (I);
            end loop;
         end Put;
         procedure Put (G : BE.U.Real_Array);
         procedure Put (G : BE.U.Real_Array) is
         begin
            for I in G'Range loop
               Got (I) := G (I);
            end loop;
         end Put;
      begin
         if F = "cavity_waist" then
            declare
               R : constant CV.Waist_Outputs :=
                 CV.Cavity_Waist (C (1), C (2), C (3), C (4));
            begin
               Put
                 (if O = "radius"
                  then R.Radius.Gradient
                  else R.Position.Gradient);
            end;
         elsif F = "mirror_spot_radii" then
            declare
               R : constant CV.Spot_Outputs :=
                 CV.Mirror_Spot_Radii (C (1), C (2), C (3), C (4));
            begin
               Put
                 (if O = "spot_1"
                  then R.Mirror_1.Gradient
                  else R.Mirror_2.Gradient);
            end;
         elsif F = "gouy_phase_one_pass" then
            Put (CV.Gouy_Phase_One_Pass (C (1), C (2), C (3)).Gradient);
         elsif F = "mode_matching_distances" then
            declare
               R : constant BE.Distance_Outputs :=
                 BE.Mode_Matching_Distances
                   (B (1), B (2), B (3), B (4), B (5));
            begin
               Put
                 (if O = "distance_in"
                  then R.Distance_In.Gradient
                  else R.Distance_Out.Gradient);
            end;
         elsif F = "mode_overlap" then
            Put (BE.Mode_Overlap (B (1), B (2), B (3), B (4)).Gradient);
         else
            return False;
         end if;
         return True;
      end Forms_A_To_M;

      --  Scenario 'Forms n to z match reference': the gradient of the new
      --  forms for names n to z. Gives False for a name that is not one of
      --  them. The std_dev is tiny, so no output is unavailable.
      function Forms_N_To_Z
        (F, O : String; X : Number_Array; Got : in out U.Real_Array)
         return Boolean;
      function Forms_N_To_Z
        (F, O : String; X : Number_Array; Got : in out U.Real_Array)
         return Boolean
      is
         Tiny : constant Real := 1.0E-9;
         function Mt (I : Positive) return M.U.Measured
         is (M.U.Measured'(Real (X (I)), Tiny));
         function Cm (I : Positive) return CV.U.Measured
         is (CV.U.Measured'(Real (X (I)), Tiny));
         function Bm (I : Positive) return BE.U.Measured
         is (BE.U.Measured'(Real (X (I)), Tiny));
         function Am (I : Positive) return CA.U.Measured
         is (CA.U.Measured'(Real (X (I)), Tiny));
         procedure Put (G : M.U.Real_Array);
         procedure Put (G : M.U.Real_Array) is
         begin
            for I in G'Range loop
               Got (I) := G (I);
            end loop;
         end Put;
         procedure Put_C (G : CV.U.Real_Array);
         procedure Put_C (G : CV.U.Real_Array) is
         begin
            for I in G'Range loop
               Got (I) := G (I);
            end loop;
         end Put_C;
         procedure Put_B (G : BE.U.Real_Array);
         procedure Put_B (G : BE.U.Real_Array) is
         begin
            for I in G'Range loop
               Got (I) := G (I);
            end loop;
         end Put_B;
         procedure Put_A (G : CA.U.Real_Array);
         procedure Put_A (G : CA.U.Real_Array) is
         begin
            for I in G'Range loop
               Got (I) := G (I);
            end loop;
         end Put_A;
      begin
         if F = "trace_ray" then
            declare
               R : constant M.Ray_Output :=
                 M.Trace_Ray
                   (M.U.Measured_Matrix'(Mt (1), Mt (2), Mt (3), Mt (4)),
                    Mt (5),
                    Mt (6));
            begin
               Put
                 (if O = "height"
                  then R.Height.Gradient
                  else R.Slope.Gradient);
            end;
         elsif F = "transform_q" then
            declare
               R : constant BE.Complex_Output :=
                 BE.Transform_Q
                   (BE.U.Measured_Matrix'(Bm (1), Bm (2), Bm (3), Bm (4)),
                    Bm (5),
                    Bm (6));
            begin
               Put_B (if O = "re" then R.Re.Gradient else R.Im.Gradient);
            end;
         elsif F = "waist_after_system" then
            declare
               R : constant BE.Waist_Outputs :=
                 BE.Waist_After_System
                   (BE.U.Measured_Matrix'(Bm (1), Bm (2), Bm (3), Bm (4)),
                    Bm (5),
                    Bm (6),
                    Bm (7),
                    Bm (8),
                    Bm (9));
            begin
               Put_B
                 (if O = "radius"
                  then R.Radius.Gradient
                  else R.Position.Gradient);
            end;
         elsif F = "system_image" then
            declare
               R : constant CA.Image_Output :=
                 CA.System_Image
                   (CA.U.Measured_Matrix'(Am (1), Am (2), Am (3), Am (4)),
                    Am (5));
            begin
               Put_A
                 (if O = "distance"
                  then R.Distance.Gradient
                  else R.Magnification.Gradient);
            end;
         elsif F = "round_trip_q" then
            declare
               R : constant CV.Complex_Output :=
                 CV.Round_Trip_Q
                   (CV.U.Measured_Matrix'(Cm (1), Cm (2), Cm (3), Cm (4)));
            begin
               Put_C (if O = "re" then R.Re.Gradient else R.Im.Gradient);
            end;
         elsif F = "round_trip_gouy" then
            Put_C
              (CV.Round_Trip_Gouy
                 (CV.U.Measured_Matrix'(Cm (1), Cm (2), Cm (3), Cm (4)))
                 .Gradient);
         elsif F = "round_trip_stability" then
            Put_C
              (CV.Round_Trip_Stability
                 (CV.U.Measured_Matrix'(Cm (1), Cm (2), Cm (3), Cm (4)))
                 .Gradient);
         else
            return False;
         end if;
         return True;
      end Forms_N_To_Z;

      --  Scenario 'Ada agrees with the reference table'.
      procedure Reference;
      procedure Reference is
         Text  : Unbounded_String :=
           To_Unbounded_String
             ("function"
              & ASCII.HT
              & "output"
              & ASCII.HT
              & "args"
              & ASCII.HT
              & "grad"
              & ASCII.LF);
         File  : Ada.Text_IO.File_Type;
         Data  : Table;
         Count : Natural := 0;
      begin
         Ada.Text_IO.Open
           (File, Ada.Text_IO.In_File, "tests/data/uncertain_reference.tsv");
         while not Ada.Text_IO.End_Of_File (File) loop
            Append (Text, Ada.Text_IO.Get_Line (File) & ASCII.LF);
         end loop;
         Ada.Text_IO.Close (File);
         Data := Parse (To_String (Text));
         for Row in 1 .. Natural (Data.Rows.Length) loop
            declare
               F    : constant String := Cell (Data, Row, "function");
               O    : constant String := Cell (Data, Row, "output");
               X    : constant Number_Array :=
                 Numbers (Cell (Data, Row, "args"));
               G    : constant Number_Array :=
                 Numbers (Cell (Data, Row, "grad"));
               Mm   : U.Measured_Array (1 .. X'Length);
               Got  : U.Real_Array (1 .. G'Length) := [others => 0.0];
               Seen : Boolean := True;
               Tol  : constant Long_Float := Long_Float (Tolerance);
            begin
               for I in Mm'Range loop
                  Mm (I) := (Real (X (I)), 0.5);
               end loop;
               if F = "determinant" then
                  Got :=
                    M.Determinant ((Mm (1), Mm (2), Mm (3), Mm (4))).Gradient;
               elsif F = "compose" then
                  declare
                     R : constant U.Matrix_Output :=
                       M.Compose
                         ((Mm (1), Mm (2), Mm (3), Mm (4)),
                          (Mm (5), Mm (6), Mm (7), Mm (8)));
                  begin
                     Got :=
                       (if O = "a"
                        then R.A.Gradient
                        elsif O = "b"
                        then R.B.Gradient
                        elsif O = "c"
                        then R.C.Gradient
                        else R.D.Gradient);
                  end;
               elsif F = "beam_radius" or else F = "gouy_phase" then
                  declare
                     Tmp : constant GA.U.Real_Array :=
                       (if F = "beam_radius"
                        then
                          GA.Beam_Radius
                            (GA.U.Measured'(Mm (1).Value, Mm (1).Std_Dev),
                             GA.U.Measured'(Mm (2).Value, Mm (2).Std_Dev),
                             GA.U.Measured'(Mm (3).Value, Mm (3).Std_Dev))
                            .Gradient
                        else
                          GA.Gouy_Phase
                            (GA.U.Measured'(Mm (1).Value, Mm (1).Std_Dev),
                             GA.U.Measured'(Mm (2).Value, Mm (2).Std_Dev))
                            .Gradient);
                  begin
                     for I in Tmp'Range loop
                        Got (I) := Tmp (I);
                     end loop;
                  end;
               elsif F = "rayleigh_range" then
                  declare
                     Tmp : constant GA.U.Real_Array :=
                       GA.Rayleigh_Range
                         (GA.U.Measured'(Mm (1).Value, Mm (1).Std_Dev),
                          GA.U.Measured'(Mm (2).Value, Mm (2).Std_Dev),
                          GA.U.Measured'(Mm (3).Value, Mm (3).Std_Dev))
                         .Gradient;
                  begin
                     for I in Tmp'Range loop
                        Got (I) := Tmp (I);
                     end loop;
                  end;
               elsif F = "wavefront_curvature" then
                  declare
                     Tmp : constant GA.U.Real_Array :=
                       GA.Wavefront_Curvature
                         (GA.U.Measured'(Mm (1).Value, Mm (1).Std_Dev),
                          GA.U.Measured'(Mm (2).Value, Mm (2).Std_Dev))
                         .Gradient;
                  begin
                     for I in Tmp'Range loop
                        Got (I) := Tmp (I);
                     end loop;
                  end;
               elsif F = "matrix_power" then
                  declare
                     R : constant U.Matrix_Output :=
                       M.Matrix_Power ((Mm (1), Mm (2), Mm (3), Mm (4)), 3);
                  begin
                     Got :=
                       (if O = "a"
                        then R.A.Gradient
                        elsif O = "b"
                        then R.B.Gradient
                        elsif O = "c"
                        then R.C.Gradient
                        else R.D.Gradient);
                  end;
               elsif F = "matrix_from_cardinal" then
                  declare
                     R   : constant CA.U.Matrix_Output :=
                       CA.Matrix_From_Cardinal
                         (CA.U.Measured'(Mm (1).Value, 0.01),
                          CA.U.Measured'(Mm (2).Value, 0.01),
                          CA.U.Measured'(Mm (3).Value, 0.01),
                          CA.U.Measured'(Mm (4).Value, 0.01),
                          CA.U.Measured'(Mm (5).Value, 0.01));
                     Tmp : CA.U.Real_Array (1 .. Got'Length);
                  begin
                     Tmp :=
                       (if O = "a"
                        then R.A.Gradient
                        elsif O = "b"
                        then R.B.Gradient
                        elsif O = "c"
                        then R.C.Gradient
                        else R.D.Gradient);
                     for K in Tmp'Range loop
                        Got (K) := Tmp (K);
                     end loop;
                  end;
               elsif F = "cardinal_points" then
                  declare
                     R   : constant CA.Cardinal_Output :=
                       CA.Cardinal_Points
                         (CA.U.Measured_Matrix'
                            ((Mm (1).Value, 0.01),
                             (Mm (2).Value, 0.01),
                             (Mm (3).Value, 0.01),
                             (Mm (4).Value, 0.01)),
                          CA.U.Measured'(Mm (5).Value, 0.01),
                          CA.U.Measured'(Mm (6).Value, 0.01));
                     Tmp : CA.U.Real_Array (1 .. Got'Length);
                  begin
                     Tmp :=
                       (if O = "power"
                        then R.Power.Gradient
                        elsif O = "front_focal_point"
                        then R.Front_Focal_Point.Gradient
                        elsif O = "back_focal_point"
                        then R.Back_Focal_Point.Gradient
                        elsif O = "front_principal_point"
                        then R.Front_Principal_Point.Gradient
                        elsif O = "back_principal_point"
                        then R.Back_Principal_Point.Gradient
                        elsif O = "front_nodal_point"
                        then R.Front_Nodal_Point.Gradient
                        else R.Back_Nodal_Point.Gradient);
                     for K in Tmp'Range loop
                        Got (K) := Tmp (K);
                     end loop;
                  end;
               else
                  Seen :=
                    Forms_A_To_M (F, O, X, Got)
                    or else Forms_N_To_Z (F, O, X, Got);
               end if;
               if Seen then
                  Count := Count + 1;
                  for I in Got'Range loop
                     Expect
                       (abs (Long_Float (Got (I)) - G (I))
                        <= Tol * Long_Float'Max (1.0, abs G (I)),
                        F & " " & O & " gradient" & I'Image);
                  end loop;
               end if;
            end;
         end loop;
         Expect
           (Count = 34 + 8 + 8 + 14 + 24,
            "reference rows replayed:" & Count'Image);
      end Reference;

      --  Scenario 'Value bits equal the plain call' and the gradient of the
      --  lens forms against a central difference of the plain call.
      procedure Lens_Forms;
      procedure Lens_Forms is
         use type LE.U.Note_Kind;
         function Pl (R : LE.Scalar_Results.Result) return Real
         is (R.Value);
         function Mz (V : Real; S : Real := 0.0) return LE.U.Measured
         is (LE.U.Measured'(V, (if S = 0.0 then 0.01 * abs V else S)));
         Abbe : constant LE.U.Output :=
           LE.Abbe_Number
             (Mz (1.5168, 5.0E-4), Mz (1.5224, 5.0E-4), Mz (1.5143, 5.0E-4));
         Part : constant LE.U.Output :=
           LE.Partial_Dispersion
             (Mz (1.52, 5.0E-4),
              Mz (1.51, 5.0E-4),
              Mz (1.5224, 5.0E-4),
              Mz (1.5143, 5.0E-4));
         Axi  : constant LE.U.Output := LE.Axial_Colour (Mz (0.1), Mz (64.0));
         Sec  : constant LE.U.Output :=
           LE.Secondary_Spectrum
             (Mz (0.1), Mz (0.55), Mz (64.0), Mz (0.57), Mz (36.0));
         H    : constant Real := 1.0E-4;
         Near : constant LE.U.Output :=
           LE.Axial_Colour (Mz (0.1, 0.01), Mz (64.0, 1.0E-30));
         R    : LE.U.Correlation (1 .. 3, 1 .. 3) :=
           [others => [others => 0.0]];
         Cor  : LE.U.Output (3);
         Ind  : constant LE.U.Output :=
           LE.Abbe_Number
             (Mz (1.5168, 0.001), Mz (1.5224, 0.001), Mz (1.5143, 0.001));
      begin
         Expect
           (Abbe.Nominal = Pl (LE.Abbe_Number (1.5168, 1.5224, 1.5143)),
            "abbe bits");
         Expect
           (Part.Nominal
            = Pl (LE.Partial_Dispersion (1.52, 1.51, 1.5224, 1.5143)),
            "partial bits");
         Expect (Axi.Nominal = Pl (LE.Axial_Colour (0.1, 64.0)), "axial bits");
         Expect
           (Sec.Nominal
            = Pl (LE.Secondary_Spectrum (0.1, 0.55, 64.0, 0.57, 36.0)),
            "secondary bits");
         Expect
           (abs (Abbe.Gradient (2)
                 - (Pl (LE.Abbe_Number (1.5168, 1.5224 + H, 1.5143))
                    - Pl (LE.Abbe_Number (1.5168, 1.5224 - H, 1.5143)))
                   / (2.0 * H))
            <= 1.0E-3 * abs Abbe.Gradient (2),
            "abbe gradient");
         Expect
           (abs (Sec.Gradient (3)
                 - (Pl (LE.Secondary_Spectrum (0.1, 0.55, 64.01, 0.57, 36.0))
                    - Pl
                        (LE.Secondary_Spectrum (0.1, 0.55, 63.99, 0.57, 36.0)))
                   / 0.02)
            <= 1.0E-3 * abs Sec.Gradient (3),
            "secondary gradient");
         Expect (Part.Gradient'Length = 4, "partial gradient size");
         Expect (Near.Note.Kind = LE.U.Clear, "axial colour has no limit");
         --  Correlation 1 between index_f and index_c cancels the pole noise.
         for I in 1 .. 3 loop
            R (I, I) := 1.0;
         end loop;
         R (2, 3) := 1.0;
         R (3, 2) := 1.0;
         Cor :=
           LE.Abbe_Number
             (Mz (1.5168, 0.001), Mz (1.5224, 0.001), Mz (1.5143, 0.001), R);
         Expect (Cor.Std_Dev /= Ind.Std_Dev, "correlation changes variance");
      end Lens_Forms;

      --  Scenarios 'Value bits equal the plain call' and 'Correlated, seam
      --  and near-limit cases' for g_parameter and best_form_shape.
      procedure Cavity_Seidel_Forms;
      procedure Cavity_Seidel_Forms is
         use type CV.U.Note_Kind;
         use type SE.U.Note_Kind;
         G    : constant CV.U.Output :=
           CV.G_Parameter
             (CV.U.Measured'(0.5, 0.01), CV.U.Measured'(1.0, 0.02));
         Near : constant CV.U.Output :=
           CV.G_Parameter
             (CV.U.Measured'(0.5, 0.3), CV.U.Measured'(1.0, 0.02));
         B    : constant SE.U.Output :=
           SE.Best_Form_Shape
             (SE.U.Measured'(1.5, 0.01), SE.U.Measured'(0.2, 0.01));
         Seam : constant SE.U.Output :=
           SE.Best_Form_Shape
             (SE.U.Measured'(1.01, 0.01), SE.U.Measured'(0.2, 0.01));
         H    : constant Real := 1.0E-4;
         D    : constant Real :=
           (SE.Best_Form_Shape (1.5 + H, 0.2).Value
            - SE.Best_Form_Shape (1.5 - H, 0.2).Value)
           / (2.0 * H);
      begin
         Expect (G.Nominal = CV.G_Parameter (0.5, 1.0).Value, "g bits");
         Expect (G.Gradient (1) = -1.0 and G.Gradient (2) = -0.5, "g grad");
         Expect (Near.Note.Kind = CV.U.Near_Limit, "g near_limit");
         Expect (G.Note.Kind = CV.U.Clear, "g clear");
         Expect
           (B.Nominal = SE.Best_Form_Shape (1.5, 0.2).Value, "best form bits");
         Expect
           (abs (B.Gradient (1) - D) <= 1.0E-3 * abs D, "best form gradient");
         Expect (Seam.Note.Kind = SE.U.Near_Limit, "best form near_limit");
         Expect (B.Note.Kind = SE.U.Clear, "best form clear");
      end Cavity_Seidel_Forms;

      --  Scenarios 'Plain calls unchanged' and 'Forms a to m match reference'
      --  for the seam and near-limit cases of the new forms.
      procedure Forms_A_To_M_Edges;
      procedure Forms_A_To_M_Edges is
         use type CV.U.Note_Kind;
         Grin   : constant M.U.Matrix_Output :=
           M.Grin_Medium (M.U.Measured'(0.1, 0.001), M.U.Measured'(2.0, 0.01));
         Seam   : constant M.U.Matrix_Output :=
           M.Grin_Medium (M.U.Measured'(0.1, 0.001), M.U.Measured'(0.0, 0.01));
         Plain  : constant M.Matrix_Results.Result := M.Grin_Medium (0.1, 2.0);
         Conf   : constant CV.Waist_Outputs :=
           CV.Cavity_Waist
             (CV.U.Measured'(1.0, 0.01),
              CV.U.Measured'(1.0, 0.01),
              CV.U.Measured'(1.0, 0.0),
              CV.U.Measured'(1.0E-6, 0.0));
         Raised : Boolean := False;
      begin
         Expect (Grin.A.Nominal = Plain.Value.A, "grin bits a");
         Expect (Grin.B.Nominal = Plain.Value.B, "grin bits b");
         Expect (Grin.A.Note.Kind = M.U.Clear, "grin clear");
         Expect (Seam.B.Note.Kind = M.U.Near_Limit, "grin seam near_limit");
         Expect (Seam.B.Nominal = 0.1, "grin seam value");
         Expect
           (Conf.Radius.Note.Kind = CV.U.Unavailable,
            "confocal radius unavailable");
         begin
            declare
               Dummy : constant CV.U.Output :=
                 CV.Gouy_Phase_One_Pass
                   (CV.U.Measured'(1.0, 0.01),
                    CV.U.Measured'(1.0, 0.01),
                    CV.U.Measured'(1.0, 0.0));
            begin
               Expect (Dummy.Nominal > 0.0, "unused");
            end;
         exception
            when CV.U.Uncertain_Error =>
               Raised := True;
         end;
         Expect (Raised, "confocal gouy raises");
      end Forms_A_To_M_Edges;

      --  Scenarios 'Forms n to z match reference' and 'Plain calls
      --  unchanged': value bits, a correlated case, a seam and a near-limit.
      procedure Forms_N_To_Z_Edges;
      procedure Forms_N_To_Z_Edges is
         use type LE.U.Note_Kind;
         use type GA.U.Note_Kind;
         function Lm (V : Real; S : Real := 0.01) return LE.U.Measured
         is (LE.U.Measured'(V, S));
         function Sm (V : Real; S : Real := 0.01) return SE.U.Measured
         is (SE.U.Measured'(V, S));
         Raised : Boolean := False;
      begin
         --  Thin lens image: bits, and the pole object = focal length.
         declare
            Plain : constant LE.Image_Results.Result :=
              LE.Thin_Lens_Image (0.5, 2.0);
            Img   : constant LE.Image_Output :=
              LE.Thin_Lens_Image (Lm (0.5), Lm (2.0));
         begin
            Expect (Img.Distance.Nominal = Plain.Value.Distance, "tli bits d");
            Expect
              (Img.Magnification.Nominal = Plain.Value.Magnification,
               "tli bits m");
            begin
               Raised := False;
               declare
                  Dummy : constant LE.Image_Output :=
                    LE.Thin_Lens_Image (Lm (1.0), Lm (1.0));
               begin
                  Expect (Dummy.Count = 2, "unused");
               end;
            exception
               when LE.U.Uncertain_Error =>
                  Raised := True;
            end;
            Expect (Raised, "tli pole raises");
         end;
         --  Thick lens: bits of the focal length and the matrix; near_limit.
         declare
            Plain : constant LE.Scalar_Results.Result :=
              LE.Thick_Lens_Focal_Length (1.0, -1.0, 0.05, 1.5, 1.0);
            F     : constant LE.U.Output :=
              LE.Thick_Lens_Focal_Length
                (Lm (1.0), Lm (-1.0), Lm (0.05), Lm (1.5), Lm (1.0));
            Pm    : constant LE.Matrix_Results.Result :=
              LE.Thick_Lens_Matrix (1.0, -1.0, 0.05, 1.5, 1.0);
            Mx    : constant LE.U.Matrix_Output :=
              LE.Thick_Lens_Matrix
                (Lm (1.0), Lm (-1.0), Lm (0.05), Lm (1.5), Lm (1.0));
            Near  : constant LE.U.Output :=
              LE.Thick_Lens_Focal_Length
                (Lm (1.0), Lm (-1.0), Lm (0.05, 0.1), Lm (1.5), Lm (1.0));
         begin
            Expect (F.Nominal = Plain.Value, "thick focal bits");
            Expect (Mx.A.Nominal = Pm.Value.A, "thick matrix bits a");
            Expect (Mx.D.Nominal = Pm.Value.D, "thick matrix bits d");
            Expect (Near.Note.Kind = LE.U.Near_Limit, "thick near_limit");
         end;
         --  Seidel forms: bits of every sum; correlated variance differs.
         declare
            Plain : constant SE.Seidel_Results.Result :=
              SE.Surface_Seidel (0.5, 1.0, 1.5, (1.0, 0.1), (0.2, 0.3));
            Out_S : constant SE.Seidel_Output :=
              SE.Surface_Seidel
                (Sm (0.5),
                 Sm (1.0),
                 Sm (1.5),
                 Sm (1.0),
                 Sm (0.1),
                 Sm (0.2),
                 Sm (0.3));
            Shift : constant SE.Seidel_Output :=
              SE.Stop_Shift_Seidel
                (Sm (1.0), Sm (0.5), Sm (0.2), Sm (0.1), Sm (0.3), Sm (0.4));
            Thin  : constant SE.Seidel_Output :=
              SE.Thin_Lens_Seidel
                (Sm (2.0), Sm (1.5), Sm (0.3), Sm (0.1), Sm (1.0), Sm (0.2));
            Pt    : constant SE.Seidel_Results.Result :=
              SE.Thin_Lens_Seidel (2.0, 1.5, 0.3, 0.1, 1.0, 0.2);
            Ps    : constant SE.Seidel_Results.Result :=
              SE.Stop_Shift_Seidel ((1.0, 0.5, 0.2, 0.1, 0.3), 0.4);
         begin
            Expect
              (Out_S.Spherical.Nominal = Plain.Value.Spherical, "ss bits");
            Expect
              (Out_S.Distortion.Nominal = Plain.Value.Distortion, "sd bits");
            Expect (Shift.Coma.Nominal = Ps.Value.Coma, "shift bits");
            Expect (Thin.Spherical.Nominal = Pt.Value.Spherical, "thin bits");
            Expect (Thin.Distortion.Std_Dev = 0.0, "thin distortion exact");
         end;
         --  Round trip: the pole b = 0 raises.
         begin
            Raised := False;
            declare
               Dummy : constant CV.U.Output :=
                 CV.Round_Trip_Stability
                   (CV.U.Measured_Matrix'
                      ((0.5, 0.01), (0.01, 0.1), (0.0, 0.0), (0.4, 0.01)));
            begin
               Expect (Dummy.Count = 4, "unused");
            end;
         exception
            when CV.U.Uncertain_Error =>
               Raised := True;
         end;
         Expect (Raised, "round trip pole raises");
         --  Waist from beam: bits and a near_limit note.
         declare
            Plain : constant GA.Waist_Results.Result :=
              GA.Waist_From_Beam (0.001, 0.5, 1.0E-6, 1.0);
            Out_W : constant GA.Waist_Output :=
              GA.Waist_From_Beam
                (GA.U.Measured'(0.001, 1.0E-6),
                 GA.U.Measured'(0.5, 0.01),
                 GA.U.Measured'(1.0E-6, 1.0E-9),
                 GA.U.Measured'(1.0, 0.0));
            Near  : constant GA.Waist_Output :=
              GA.Waist_From_Beam
                (GA.U.Measured'(0.001, 0.001),
                 GA.U.Measured'(0.5, 0.01),
                 GA.U.Measured'(1.0E-6, 1.0E-9),
                 GA.U.Measured'(1.0, 0.0));
         begin
            Expect (Out_W.Radius.Nominal = Plain.Value.Radius, "wfb bits r");
            Expect
              (Out_W.Position.Nominal = Plain.Value.Position, "wfb bits p");
            Expect (Near.Radius.Note.Kind = GA.U.Near_Limit, "wfb near_limit");
         end;
      end Forms_N_To_Z_Edges;

      --  Scenario 'Exact and correlated inputs'.
      procedure Exact_And_Correlated;
      procedure Exact_And_Correlated is
         A     : constant Real := 1.0;
         Exact : constant U.Output :=
           M.Determinant (((A, 0.0), (0.5, 0.0), (-0.2, 0.0), (1.1, 0.0)));
         Ind   : constant U.Output :=
           M.Determinant (((A, 0.1), (0.5, 0.1), (-0.2, 0.1), (1.1, 0.1)));
         R     : U.Correlation (1 .. 4, 1 .. 4) := [others => [others => 0.0]];
      begin
         for I in 1 .. 4 loop
            R (I, I) := 1.0;
         end loop;
         R (1, 4) := 1.0;
         R (4, 1) := 1.0;
         declare
            Cor : constant U.Output :=
              M.Determinant
                (((A, 0.1), (0.5, 0.1), (-0.2, 0.1), (1.1, 0.1)), R);
         begin
            Expect (Exact.Std_Dev = 0.0, "exact inputs give std_dev 0");
            --  g = (1.1, 0.2, -0.5, 1.0): independent variance 0.0121+...
            Expect (Close (Ind.Std_Dev * Ind.Std_Dev, 0.0250), "independent");
            Expect (Close (Cor.Std_Dev * Cor.Std_Dev, 0.0470), "correlated");
         end;
      end Exact_And_Correlated;

      --  Scenario 'Near limit gives a result and a note'.
      procedure Near_Limit;
      procedure Near_Limit is
         R : constant U.Matrix_Output :=
           M.Curved_Interface ((0.1, 0.01), (1.0, 0.1), (1.5, 0.8));
         Q : constant U.Matrix_Output :=
           M.Curved_Interface ((0.1, 0.01), (1.0, 0.1), (1.5, 0.1));
      begin
         Expect
           (U.Image (R.C.Note) = "near_limit: index_after",
            "near_limit names the input: " & U.Image (R.C.Note));
         Expect (R.C.Std_Dev > 0.0, "near_limit gives the full result");
         Expect (U.Image (Q.C.Note) = "", "no note away from the limit");
      end Near_Limit;

      --  Scenarios 'Value bits equal the plain call' and 'Correlated, seam
      --  and near-limit cases' for the Gaussian forms (first half).
      procedure Gaussian_Forms;
      procedure Gaussian_Forms is
         use type Interfaces.Integer_32;
         W    : constant Real := 0.001;
         ZR   : constant Real := 3.0;
         Z    : constant Real := 1.5;
         BR   : constant GA.Scalar_Results.Result := GA.Beam_Radius (W, ZR, Z);
         BU   : constant GA.U.Output :=
           GA.Beam_Radius
             (GA.U.Measured'(W, 0.0),
              GA.U.Measured'(ZR, 0.0),
              GA.U.Measured'(Z, 0.0));
         GP   : constant GA.Scalar_Results.Result := GA.Gouy_Phase (ZR, Z);
         GU   : constant GA.U.Output :=
           GA.Gouy_Phase (GA.U.Measured'(ZR, 0.0), GA.U.Measured'(Z, 0.0));
         DP   : constant GA.Scalar_Results.Result :=
           GA.Divergence_Half_Angle (W, 6.33E-7, 1.5);
         DU   : constant GA.U.Output :=
           GA.Divergence_Half_Angle
             (GA.U.Measured'(W, 0.0),
              GA.U.Measured'(6.33E-7, 0.0),
              GA.U.Measured'(1.5, 0.0));
         MP   : constant GA.Scalar_Results.Result :=
           GA.Divergence_Half_Angle_M2 (W, 6.33E-7, 1.5, 2.0);
         MU   : constant GA.U.Output :=
           GA.Divergence_Half_Angle_M2
             (GA.U.Measured'(W, 0.0),
              GA.U.Measured'(6.33E-7, 0.0),
              GA.U.Measured'(1.5, 0.0),
              GA.U.Measured'(2.0, 0.0));
         HP   : constant GA.Scalar_Results.Result :=
           GA.Gouy_Phase_Hermite_Gauss (ZR, Z, 2, 3);
         HU   : constant GA.U.Output :=
           GA.Gouy_Phase_Hermite_Gauss
             (GA.U.Measured'(ZR, 0.0), GA.U.Measured'(Z, 0.0), 2, 3);
         LP   : constant GA.Scalar_Results.Result :=
           GA.Gouy_Phase_Laguerre_Gauss (ZR, Z, 1, -2);
         LU   : constant GA.U.Output :=
           GA.Gouy_Phase_Laguerre_Gauss
             (GA.U.Measured'(ZR, 0.0), GA.U.Measured'(Z, 0.0), 1, -2);
         Ind  : constant GA.U.Output :=
           GA.Gouy_Phase (GA.U.Measured'(ZR, 0.3), GA.U.Measured'(Z, 0.2));
         R    : GA.U.Correlation (1 .. 2, 1 .. 2) := [[1.0, 0.0], [0.0, 1.0]];
         Near : constant GA.U.Output :=
           GA.Divergence_Half_Angle_M2
             (GA.U.Measured'(W, 0.0),
              GA.U.Measured'(6.33E-7, 0.0),
              GA.U.Measured'(1.5, 0.0),
              GA.U.Measured'(1.2, 0.2));
         Far  : constant GA.U.Output :=
           GA.Divergence_Half_Angle_M2
             (GA.U.Measured'(W, 0.0),
              GA.U.Measured'(6.33E-7, 0.0),
              GA.U.Measured'(1.5, 0.0),
              GA.U.Measured'(2.0, 0.2));
         Beam : constant GA.U.Output :=
           GA.Beam_Radius
             (GA.U.Measured'(W, 0.0006),
              GA.U.Measured'(ZR, 0.0),
              GA.U.Measured'(Z, 0.0));
      begin
         Expect (BR.Value = BU.Nominal and BU.Std_Dev = 0.0, "beam_radius");
         Expect (GP.Value = GU.Nominal, "gouy_phase");
         Expect (DP.Value = DU.Nominal, "divergence_half_angle");
         Expect (MP.Value = MU.Nominal, "divergence_half_angle_m2");
         Expect (HP.Value = HU.Nominal, "gouy_phase_hermite_gauss");
         Expect (LP.Value = LU.Nominal, "gouy_phase_laguerre_gauss");
         R (1, 2) := 1.0;
         R (2, 1) := 1.0;
         declare
            Cor : constant GA.U.Output :=
              GA.Gouy_Phase
                (GA.U.Measured'(ZR, 0.3), GA.U.Measured'(Z, 0.2), R);
            Gz  : constant Real := Ind.Gradient (1);
            Gw  : constant Real := Ind.Gradient (2);
            V_I : constant Real := Gz * Gz * 0.09 + Gw * Gw * 0.04;
            V_C : constant Real := V_I + 2.0 * Gz * Gw * 0.3 * 0.2;
         begin
            Expect
              (Close (Ind.Std_Dev * Ind.Std_Dev, V_I), "gouy independent");
            Expect
              (Close (Cor.Std_Dev * Cor.Std_Dev, V_C),
               "gouy variance includes the correlation");
         end;
         --  Seam: z = 0 is smooth for the beam radius (zero z slope).
         declare
            S : constant GA.U.Output :=
              GA.Beam_Radius
                (GA.U.Measured'(W, 0.0),
                 GA.U.Measured'(ZR, 0.0),
                 GA.U.Measured'(0.0, 0.1));
         begin
            Expect (S.Gradient (3) = 0.0 and S.Std_Dev = 0.0, "z=0 seam");
         end;
         Expect
           (GA.U.Image (Near.Note) = "near_limit: m2",
            "m2 near limit: " & GA.U.Image (Near.Note));
         Expect (GA.U.Image (Far.Note) = "", "m2 far from limit");
         Expect
           (GA.U.Image (Beam.Note) = "near_limit: waist_radius",
            "waist near limit");
      end Gaussian_Forms;

      --  Scenario 'Errors name the reason'.
      procedure Bad_Std_Dev;
      procedure Bad_Std_Dev is
         Dummy : constant U.Matrix_Output := M.Propagation ((0.5, -1.0));
      begin
         pragma Unreferenced (Dummy);
      end Bad_Std_Dev;
      procedure Nan_Std_Dev;
      procedure Nan_Std_Dev is
         Dummy : constant U.Matrix_Output := M.Propagation ((0.5, NaN));
      begin
         pragma Unreferenced (Dummy);
      end Nan_Std_Dev;
      procedure Inf_Std_Dev;
      procedure Inf_Std_Dev is
         Dummy : constant U.Matrix_Output := M.Propagation ((0.5, Infinity));
      begin
         pragma Unreferenced (Dummy);
      end Inf_Std_Dev;
      procedure Bad_Nominal;
      procedure Bad_Nominal is
         Dummy : constant U.Matrix_Output :=
           M.Curved_Interface ((0.1, 0.0), (0.0, 0.0), (1.5, 0.0));
      begin
         pragma Unreferenced (Dummy);
      end Bad_Nominal;
      procedure Pole;
      procedure Pole is
         Dummy : constant U.Matrix_Output := M.Thin_Lens ((0.1, 0.2));
      begin
         pragma Unreferenced (Dummy);
      end Pole;
      procedure Bad_Correlation;
      procedure Bad_Correlation is
         R     : constant U.Correlation (1 .. 1, 1 .. 1) := [[0.5]];
         Dummy : constant U.Matrix_Output := M.Propagation ((0.5, 0.1), R);
      begin
         pragma Unreferenced (Dummy);
      end Bad_Correlation;
      procedure Read_Unavailable;
      procedure Read_Unavailable is
         N     : U.Note_Value := (U.Unavailable, 6, [others => ' ']);
         O     : U.Output (0);
         Dummy : Real;
      begin
         N.Text (1 .. 6) := "pole 0";
         O := (0, 1.0, 0.0, [], N);
         Dummy := U.Value (O);
         pragma Unreferenced (Dummy);
      end Read_Unavailable;
      procedure Errors;
      procedure Errors is
      begin
         Expect (Raises_With (Bad_Std_Dev'Access, "std_dev"), "negative");
         Expect (Raises_With (Nan_Std_Dev'Access, "std_dev"), "nan");
         Expect (Raises_With (Inf_Std_Dev'Access, "std_dev"), "inf");
         Expect (Raises_With (Bad_Nominal'Access, "index_before"), "range");
         Expect (Raises_With (Pole'Access, "pole"), "pole");
         Expect (Raises_With (Bad_Correlation'Access, "correlation"), "corr");
         Expect
           (Raises_With (Read_Unavailable'Access, "no value"), "unavailable");
      end Errors;
   begin
      Plain_Literals;
      Forms_N_To_Z_Edges;
      Reference;
      Lens_Forms;
      Cavity_Seidel_Forms;
      Forms_A_To_M_Edges;
      Exact_And_Correlated;
      Near_Limit;
      Errors;
      Gaussian_Forms;
      Ada.Text_IO.Put_Line (Name & " done");
   end Run;

   procedure Run_Float is new Run (Float, "Float");
   procedure Run_Long is new Run (Long_Float, "Long_Float");
begin
   Run_Float;
   Run_Long;
   if Failures > 0 then
      Ada.Text_IO.Put_Line ("UNCERTAIN CHECK FAILED");
      raise Program_Error;
   end if;
   Ada.Text_IO.Put_Line ("UNCERTAIN CHECK OK");
end Uncertain_Check;
