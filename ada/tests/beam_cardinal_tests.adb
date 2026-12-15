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
   type Vector is array (Positive range <>) of Real;
   subtype Output is Vector (1 .. 7);
   package Results is new Result_Types (Output);
   procedure Check is new Fixture_Replay.Check_Value (Real);
   QL : constant String := "transform_q";
   WA : constant String := "waist_after_system";
   OV : constant String := "mode_overlap";
   MM : constant String := "mode_matching_distances";
   CP : constant String := "cardinal_points";
   SI : constant String := "system_image";
   MC : constant String := "matrix_from_cardinal";
   function Good (V : Vector) return Results.Result;
   function Good (V : Vector) return Results.Result is
      O : Output := [others => 0.0];
   begin
      O (V'Range) := V;
      return (True, No_Value, 0, 0, O);
   end Good;
   function Bad (E : Error) return Results.Result
   is ((False, E.Kind, E.Name_Length, E.Reason_Length, E));
   function Evaluate (Name : String; A : Vector) return Results.Result;
   function Evaluate (Name : String; A : Vector) return Results.Result is
      M : constant Ray_Matrix := (A (1), A (2), A (3), A (4));
   begin
      if Name = QL then
         declare
            R : constant B.Complex_Results.Result :=
              B.Transform_Q (M, (A (5), A (6)));
         begin
            return
              (if R.Success
               then Good ([R.Value.Re, R.Value.Im])
               else Bad (R.Failure));
         end;
      elsif Name = WA then
         declare
            R : constant B.Waist_Results.Result :=
              B.Waist_After_System (M, (A (5), A (6)), A (7), A (8), A (9));
         begin
            return
              (if R.Success
               then Good ([R.Value.Radius, R.Value.Position])
               else Bad (R.Failure));
         end;
      elsif Name = OV then
         declare
            R : constant B.Scalar_Results.Result :=
              B.Mode_Overlap ((A (1), A (2)), (A (3), A (4)));
         begin
            return
              (if R.Success
               then Good ([R.Value, R.Value])
               else Bad (R.Failure));
         end;
      elsif Name = MM then
         declare
            R : constant B.Distance_Results.Result :=
              B.Mode_Matching_Distances (A (1), A (2), A (3), A (4), A (5));
         begin
            return
              (if R.Success
               then Good ([R.Value.First, R.Value.Second])
               else Bad (R.Failure));
         end;
      elsif Name = CP then
         declare
            R : constant C.Cardinal_Results.Result :=
              C.Cardinal_Points (M, A (5), A (6));
         begin
            if not R.Success then
               return Bad (R.Failure);
            end if;
            return
              Good
                ([R.Value.Power,
                  R.Value.Front_Focal_Point,
                  R.Value.Back_Focal_Point,
                  R.Value.Front_Principal_Point,
                  R.Value.Back_Principal_Point,
                  R.Value.Front_Nodal_Point,
                  R.Value.Back_Nodal_Point]);
         end;
      elsif Name = SI then
         declare
            R : constant C.Image_Results.Result := C.System_Image (M, A (5));
         begin
            return
              (if R.Success
               then Good ([R.Value.Distance, R.Value.Magnification])
               else Bad (R.Failure));
         end;
      else
         declare
            R : constant C.Matrix_Results.Result :=
              C.Matrix_From_Cardinal (A (1), A (2), A (3), A (4), A (5));
         begin
            return
              (if R.Success
               then Good ([R.Value.A, R.Value.B, R.Value.C, R.Value.D])
               else Bad (R.Failure));
         end;
      end if;
   end Evaluate;
   function Convert (A : Number_Array) return Vector;
   function Convert (A : Number_Array) return Vector is
      V : Vector (A'Range);
   begin
      for I in A'Range loop
         V (I) := From_F64 (A (I));
      end loop;
      return V;
   end Convert;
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
        (if Name = QL or Name = WA or Name = CP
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
            Name
            & Row'Image
            & " error: "
            & Err
            & "; got "
            & Display (R.Failure));
      else
         Index :=
           (if Variant = "im"
              or Variant = "position"
              or Variant = "front_focal_point"
            then 2
            elsif Variant = "back_focal_point"
            then 3
            elsif Variant = "front_principal_point"
            then 4
            elsif Variant = "back_principal_point"
            then 5
            elsif Variant = "front_nodal_point"
            then 6
            elsif Variant = "back_nodal_point"
            then 7
            else 1);
         if Name = MM then
            Check_Matching
              (Convert (Numbers (Cell (Data, Row, "args"))),
               R.Value,
               Real (K (1) * Long_Float (Epsilon) * (S (1) + S (2))));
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
   procedure Replay (Path : String; Expected : Natural);
   procedure Replay (Path : String; Expected : Natural) is
      Data  : Table := Read (Path);
      Count : Natural := 0;
   begin
      if Path (Path'First + 6 .. Path'First + 9) = "data" then
         Data.Rows.Prepend (Data.Columns);
         Data.Columns :=
           Parse
             ("function|"
              & (if Path (Path'First + 11) = 'm' then "variant|" else "")
              & "args|error|o|scale|k|x",
              '|')
             .Columns;
      end if;
      for Row in 1 .. Natural (Data.Rows.Length) loop
         declare
            Name : constant String := Cell (Data, Row, "function");
         begin
            if Name = QL
              or Name = WA
              or Name = CP
              or Name = OV
              or Name = MM
              or Name = SI
              or Name = MC
            then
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
   function Value (Name : String; A : Vector) return Output;
   function Value (Name : String; A : Vector) return Output is
      R : constant Results.Result := Evaluate (Name, A);
   begin
      Assert (R.Success, Name & " property requires success");
      return R.Value;
   end Value;
   procedure Properties;
   procedure Properties is
      Q                      : constant Output :=
        Value (QL, [1.0, 0.0, 0.0, 1.0, -1.25, 0.5]);
      R, Step, Whole, Points : Output;
      Lens                   : Ray_Matrix;
      W, F                   : Real;
   begin
      Near (Q, [-1.25, 0.5, others => 0.0], 0.0);
      for D of Vector'(0.75, -0.5) loop
         Near
           (Value (QL, [1.0, D, 0.0, 1.0, 0.25, 0.5]),
            [0.25 + D, 0.5, others => 0.0],
            0.0);
      end loop;
      for Im of Vector'(0.0, -1.0, -0.0) loop
         Expect_Error (QL, [1.0, 0.0, 0.0, 1.0, 1.0, Im], Invalid_Input, "q");
      end loop;
      Expect_Error
        (WA, [1.0, 0.0, 0.0, -1.0, 0.001, 0.0, 1.0e-6, 1.0, 1.0], No_Value);
      for K in 1 .. 4 loop
         F :=
           (case K is
              when 1      => 0.2,
              when 2      => 2.0,
              when 3      => -3.0,
              when others => 0.1);
         Lens := (1.0, 0.0, -1.0 / F, 1.0);
         R := Value (QL, [Lens.A, Lens.B, Lens.C, Lens.D, 0.3, 1.2]);
         Step := Value (QL, [1.0, 0.5, 0.0, 1.0, R (1), R (2)]);
         Whole := Value (QL, [1.0 + 0.5 * Lens.C, 0.5, Lens.C, 1.0, 0.3, 1.2]);
         Near (Whole, Step);
         W := 0.5;
         R :=
           Value
             (WA,
              [1.0,
               0.0,
               -1.0 / abs F,
               1.0,
               W,
               0.0,
               Pi * W * W / abs F,
               1.0,
               1.0]);
         Near
           (R,
            [W / Real (Long_Float'(1.4142135623730951)),
             abs F / 2.0,
             others => 0.0]);
         Points := Value (CP, [1.0, 0.0, -1.0 / F, 1.0, 1.0, 1.0]);
         Near (Points, [1.0 / F, -F, F, others => 0.0]);
      end loop;
   end Properties;
   procedure Cardinal_Properties;
   procedure Cardinal_Properties is
      R, Points : Output;
      M         : Ray_Matrix;
   begin
      for P of Vector'(-3.0, 0.125, 2.0) loop
         R := Value (MC, [P, -0.25, 0.125, 1.0, 1.5]);
         M := (R (1), R (2), R (3), R (4));
         Points := Value (CP, [M.A, M.B, M.C, M.D, 1.0, 1.5]);
         Assert (abs (Points (1) - P) <= 64.0 * Epsilon, "power round trip");
         Assert
           (abs (Points (4) + 0.25) <= 64.0 * Epsilon, "front round trip");
         Assert
           (abs (Points (5) - 0.125) <= 64.0 * Epsilon, "back round trip");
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
         R := Value (CP, [M.A, M.B - M.A * D, M.C, M.D - M.C * D, 1.0, 1.5]);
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
      R := Value (MM, [1.0, 1.0, Pi, 1.0, 1.0]);
      Near (R, [Pi, Pi, others => 0.0], 0.0);
   end Cardinal_Properties;
begin
   Properties;
   Cardinal_Properties;
   if Real'Machine_Mantissa = 24 then
      Replay ("tests/fixtures/values_f32.tsv", 221);
      Replay ("tests/data/mode_matching_f32.tsv", 40);
      Replay ("tests/data/system_image_f32.tsv", 40);
   else
      Replay ("tests/fixtures/values.tsv", 221);
      Replay ("tests/data/mode_matching.tsv", 40);
      Replay ("tests/data/system_image.tsv", 40);
   end if;
end Beam_Cardinal_Tests;
