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
      if Name = "transform_q" then
         declare
            R : constant B.Complex_Results.Result :=
              B.Transform_Q (M, (A (5), A (6)));
         begin
            return
              (if R.Success
               then Good ([R.Value.Re, R.Value.Im])
               else Bad (R.Failure));
         end;
      elsif Name = "waist_after_system" then
         declare
            R : constant B.Waist_Results.Result :=
              B.Waist_After_System (M, (A (5), A (6)), A (7), A (8), A (9));
         begin
            return
              (if R.Success
               then Good ([R.Value.Radius, R.Value.Position])
               else Bad (R.Failure));
         end;
      elsif Name = "mode_overlap" then
         declare
            R : constant B.Scalar_Results.Result :=
              B.Mode_Overlap ((A (1), A (2)), (A (3), A (4)));
         begin
            return
              (if R.Success
               then Good ([R.Value, R.Value])
               else Bad (R.Failure));
         end;
      elsif Name = "mode_matching_distances" then
         declare
            R : constant B.Distance_Results.Result :=
              B.Mode_Matching_Distances (A (1), A (2), A (3), A (4), A (5));
         begin
            return
              (if R.Success
               then Good ([R.Value.First, R.Value.Second])
               else Bad (R.Failure));
         end;
      elsif Name = "cardinal_points" then
         declare
            R : constant C.Cardinal_Results.Result :=
              C.Cardinal_Points (M, A (5), A (6));
         begin
            return
              (if R.Success
               then
                 Good
                   ([R.Value.Power,
                     R.Value.Front_Focal_Point,
                     R.Value.Back_Focal_Point,
                     R.Value.Front_Principal_Point,
                     R.Value.Back_Principal_Point,
                     R.Value.Front_Nodal_Point,
                     R.Value.Back_Nodal_Point])
               else Bad (R.Failure));
         end;
      elsif Name = "system_image" then
         declare
            R : constant C.Image_Results.Result := C.System_Image (M, A (5));
         begin
            return
              (if R.Success
               then Good ([R.Value.Distance, R.Value.Magnification])
               else Bad (R.Failure));
         end;
      elsif Name = "matrix_from_cardinal" then
         declare
            R : constant C.Matrix_Results.Result :=
              C.Matrix_From_Cardinal (A (1), A (2), A (3), A (4), A (5));
         begin
            return
              (if R.Success
               then Good ([R.Value.A, R.Value.B, R.Value.C, R.Value.D])
               else Bad (R.Failure));
         end;
      else
         raise Fixture_Error with "unknown function " & Name;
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
        (if Name = "transform_q"
         then Cell (Data, Row, "variant")
         elsif Name = "waist_after_system" or Name = "cardinal_points"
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
         for J in O'Range loop
            Check
              (R.Value (Index + J - 1),
               O (J),
               S (J),
               K (if K'Length = 1 then 1 else J),
               (if X'Length = O'Length and Name /= "mode_matching_distances"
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
            if Name = "transform_q"
              or Name = "waist_after_system"
              or Name = "cardinal_points"
              or Name = "mode_overlap"
              or Name = "mode_matching_distances"
              or Name = "system_image"
              or Name = "matrix_from_cardinal"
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
        Value ("transform_q", [1.0, 0.0, 0.0, 1.0, -1.25, 0.5]);
      R, Step, Whole, Points : Output;
      Lens                   : Ray_Matrix;
      W, F                   : Real;
   begin
      Near (Q, [-1.25, 0.5, others => 0.0], 0.0);
      for D of Vector'(0.75, -0.5) loop
         Near
           (Value ("transform_q", [1.0, D, 0.0, 1.0, 0.25, 0.5]),
            [0.25 + D, 0.5, others => 0.0],
            0.0);
      end loop;
      for Im of Vector'(0.0, -1.0, -0.0) loop
         Expect_Error
           ("transform_q", [1.0, 0.0, 0.0, 1.0, 1.0, Im], Invalid_Input, "q");
      end loop;
      Expect_Error
        ("waist_after_system",
         [1.0, 0.0, 0.0, -1.0, 0.001, 0.0, 1.0e-6, 1.0, 1.0],
         No_Value);
      for K in 1 .. 4 loop
         F :=
           (case K is
              when 1      => 0.2,
              when 2      => 2.0,
              when 3      => -3.0,
              when others => 0.1);
         Lens := (1.0, 0.0, -1.0 / F, 1.0);
         R :=
           Value ("transform_q", [Lens.A, Lens.B, Lens.C, Lens.D, 0.3, 1.2]);
         Step := Value ("transform_q", [1.0, 0.5, 0.0, 1.0, R (1), R (2)]);
         Whole :=
           Value
             ("transform_q", [1.0 + 0.5 * Lens.C, 0.5, Lens.C, 1.0, 0.3, 1.2]);
         Near (Whole, Step);
         W := 0.5;
         R :=
           Value
             ("waist_after_system",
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
         Points :=
           Value ("cardinal_points", [1.0, 0.0, -1.0 / F, 1.0, 1.0, 1.0]);
         Near (Points, [1.0 / F, -F, F, others => 0.0]);
      end loop;
   end Properties;
   procedure Cardinal_Properties;
   procedure Cardinal_Properties is
      R, Points : Output;
      M         : Ray_Matrix;
   begin
      for P of Vector'(-3.0, 0.125, 2.0) loop
         R := Value ("matrix_from_cardinal", [P, -0.25, 0.125, 1.0, 1.5]);
         M := (R (1), R (2), R (3), R (4));
         Points := Value ("cardinal_points", [M.A, M.B, M.C, M.D, 1.0, 1.5]);
         Assert (abs (Points (1) - P) <= 64.0 * Epsilon, "power round trip");
         Assert
           (abs (Points (4) + 0.25) <= 64.0 * Epsilon, "front round trip");
         Assert
           (abs (Points (5) - 0.125) <= 64.0 * Epsilon, "back round trip");
         Assert
           (abs (M.A * M.D - M.B * M.C - 1.0 / 1.5) <= 64.0 * Epsilon,
            "determinant");
      end loop;
      Expect_Error
        ("cardinal_points",
         [1.0, NaN, 0.0, 1.0, 0.0, 0.0],
         Invalid_Input,
         "m");
      Expect_Error
        ("cardinal_points",
         [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
         Invalid_Input,
         "index_in");
      Expect_Error
        ("cardinal_points", [4.0, 0.0, Min_Positive, 1.0, 1.0, 1.0], No_Value);
      Expect_Error ("mode_overlap", [NaN, 0.0, NaN, 0.0], Invalid_Input, "q1");
      Expect_Error
        ("mode_matching_distances",
         [0.0, NaN, 0.0, 0.0, 0.0],
         Invalid_Input,
         "waist_in");
      Expect_Error
        ("mode_matching_distances", [Max, 1.0, 1.0, 1.0, 1.0], No_Value);
      R := Value ("mode_matching_distances", [1.0, 1.0, Pi, 1.0, 1.0]);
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
