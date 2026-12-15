with Ada.Characters.Handling;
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
   type Cardinal_Field is
     (Power,
      Front_Focal_Point,
      Back_Focal_Point,
      Front_Principal_Point,
      Back_Principal_Point,
      Front_Nodal_Point,
      Back_Nodal_Point);
   subtype Output is Vector (1 .. 7);
   package Outcomes is new Result_Types (Output);
   procedure Check is new Fixture_Replay.Check_Value (Real);
   type Operation is
     (Transform_Q,
      Waist_After_System,
      Mode_Overlap,
      Mode_Matching_Distances,
      Cardinal_Points,
      System_Image,
      Matrix_From_Cardinal);
   QL : constant Operation := Transform_Q;
   WA : constant Operation := Waist_After_System;
   OV : constant Operation := Mode_Overlap;
   MM : constant Operation := Mode_Matching_Distances;
   CP : constant Operation := Cardinal_Points;
   SI : constant Operation := System_Image;
   MC : constant Operation := Matrix_From_Cardinal;
   function Good (V : Vector) return Outcomes.Result
   is ((True, No_Value, 0, 0, V & Vector'(1 .. 7 - V'Length => 0.0)));
   generic
      type Item is private;
      with package R is new Result_Types (Item);
      with function Fields (V : Item) return Vector;
   function Adapt (V : R.Result) return Outcomes.Result;
   function Adapt (V : R.Result) return Outcomes.Result
   is (if V.Success
       then Good (Fields (V.Value))
       else Outcomes.Fail (V.Failure));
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
   function Pack is new Adapt (Complex, B.Complex_Results, Fields);
   function Pack is new Adapt (Waist, B.Waist_Results, Fields);
   function Pack is new Adapt (Real, B.Scalar_Results, Fields);
   function Pack is new Adapt (B.Distances, B.Distance_Results, Fields);
   function Pack is new Adapt (Image, C.Image_Results, Fields);
   function Pack is new Adapt (Ray_Matrix, C.Matrix_Results, Fields);
   function Pack is new Adapt (T.Cardinal_Points, C.Cardinal_Results, Fields);
   function Evaluate (Name : Operation; A : Vector) return Outcomes.Result;
   function Evaluate (Name : Operation; A : Vector) return Outcomes.Result is
      M : constant Ray_Matrix := (A (1), A (2), A (3), A (4));
   begin
      return
        (if Name = QL
         then Pack (B.Transform_Q (M, (A (5), A (6))))
         elsif Name = WA
         then
           Pack (B.Waist_After_System (M, (A (5), A (6)), A (7), A (8), A (9)))
         elsif Name = OV
         then Pack (B.Mode_Overlap ((A (1), A (2)), (A (3), A (4))))
         elsif Name = MM
         then
           Pack (B.Mode_Matching_Distances (A (1), A (2), A (3), A (4), A (5)))
         elsif Name = CP
         then Pack (C.Cardinal_Points (M, A (5), A (6)))
         elsif Name = SI
         then Pack (C.System_Image (M, A (5)))
         else
           Pack (C.Matrix_From_Cardinal (A (1), A (2), A (3), A (4), A (5))));
   end Evaluate;
   function Convert (A : Number_Array) return Vector
   is ([for V of A => From_F64 (V)]);
   procedure Matching (A : Vector; R : Output; Bound : Real);
   procedure Matching (A : Vector; R : Output; Bound : Real) is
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
   end Matching;
   procedure Row_Check (Data : Table; Row : Positive; Name : Operation);
   procedure Row_Check (Data : Table; Row : Positive; Name : Operation) is
      A       : constant Vector :=
        Convert (Numbers (Cell (Data, Row, "args")));
      R       : constant Outcomes.Result := Evaluate (Name, A);
      Err     : constant String := Cell (Data, Row, "error");
      O       : constant Number_Array := Numbers (Cell (Data, Row, "o"));
      S       : constant Number_Array := Numbers (Cell (Data, Row, "scale"));
      K       : constant Number_Array := Numbers (Cell (Data, Row, "k"));
      X       : constant Number_Array := Numbers (Cell (Data, Row, "x"));
      Variant : constant String :=
        (if Name = QL or Name = WA or Name = CP
         then Cell (Data, Row, "variant")
         else "");
      Idx     : Positive := 1;
   begin
      Assert (R.Success = (Err = "-"), Name'Image & Row'Image);
      if not R.Success then
         Assert
           ((Err = "NoValue" and R.Kind = No_Value)
            or else (R.Kind = Invalid_Input
                     and then (R.Failure.Name = Err
                               or else "InvalidInput:" & R.Failure.Name
                                       = Err)),
            Name'Image & Row'Image & ": " & Display (R.Failure));
      else
         if Name = CP then
            Idx := Cardinal_Field'Pos (Cardinal_Field'Value (Variant)) + 1;
         elsif Variant = "im" or Variant = "position" then
            Idx := 2;
         end if;
         if Name = MM then
            Matching
              (A,
               R.Value,
               Real (K (1) * Long_Float (Epsilon) * (S (1) + S (2))));
         end if;
         for J in O'Range loop
            Check
              (R.Value (Idx + J - 1),
               O (J),
               S (J),
               K (if K'Length = 1 then 1 else J),
               (if X'Length = O'Length and Name /= MM
                then (True, X (J))
                else (Present => False)));
         end loop;
      end if;
   end Row_Check;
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
              & "args|error|o|scale|k|x",
              '|')
             .Columns;
      end if;
      for Row in 1 .. Natural (Data.Rows.Length) loop
         for Name in Operation loop
            if Ada.Characters.Handling.To_Lower (Name'Image)
              = Cell (Data, Row, "function")
            then
               Count := Count + 1;
               Row_Check (Data, Row, Name);
            end if;
         end loop;
      end loop;
      Assert (Count = Expected, Path & " row count" & Count'Image);
   end Replay;
   procedure Near (Got, Want : Output; Bound : Real := 64.0 * Epsilon);
   procedure Near (Got, Want : Output; Bound : Real := 64.0 * Epsilon) is
   begin
      Assert
        ((for all I in Got'Range =>
            abs (Got (I) - Want (I)) <= Bound * (1.0 + abs Want (I))),
         "property fields");
   end Near;
   procedure Expect_Error
     (Name : Operation; A : Vector; Kind : Status_Kind; Input : String := "");
   procedure Expect_Error
     (Name : Operation; A : Vector; Kind : Status_Kind; Input : String := "")
   is
      R : constant Outcomes.Result := Evaluate (Name, A);
   begin
      Assert
        (not R.Success
         and then R.Kind = Kind
         and then (Kind = No_Value or else R.Failure.Name = Input),
         "error order: " & Name'Image);
   end Expect_Error;
   function V (Name : Operation; A : Vector) return Output;
   function V (Name : Operation; A : Vector) return Output is
      R : constant Outcomes.Result := Evaluate (Name, A);
   begin
      Assert (R.Success, Name'Image & " success");
      return R.Value;
   end V;
   function Lens (F : Real) return Vector
   is ([1.0, 0.0, -1.0 / F, 1.0]);
   procedure Properties;
   procedure Properties is
      Q                      : constant Output :=
        V (QL, [1.0, 0.0, 0.0, 1.0, -1.25, 0.5]);
      R, Step, Whole, Points : Output;
      W                      : constant Real := 0.5;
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
      for F of Vector'(0.2, 2.0, -3.0, 0.1) loop
         R := V (QL, Lens (F) & [0.3, 1.2]);
         Step := V (QL, [1.0, 0.5, 0.0, 1.0, R (1), R (2)]);
         Whole := V (QL, [1.0 - 0.5 / F, 0.5, -1.0 / F, 1.0, 0.3, 1.2]);
         Near (Whole, Step);
         R := V (WA, Lens (abs F) & [W, 0.0, Pi * W * W / abs F, 1.0, 1.0]);
         Near
           (R,
            [W / Real (Long_Float'(1.4142135623730951)),
             abs F / 2.0,
             others => 0.0]);
         Points := V (CP, Lens (F) & [1.0, 1.0]);
         Near (Points, [1.0 / F, -F, F, others => 0.0]);
      end loop;
   end Properties;
   procedure Cardinal_Checks;
   procedure Cardinal_Checks is
      R, Points : Output;
      M         : Ray_Matrix;
   begin
      for P of Vector'(-3.0, 0.125, 2.0) loop
         R := V (MC, [P, -0.25, 0.125, 1.0, 1.5]);
         M := (R (1), R (2), R (3), R (4));
         Points := V (CP, [M.A, M.B, M.C, M.D, 1.0, 1.5]);
         Near
           ([Points (1), Points (4), Points (5), others => 0.0],
            [P, -0.25, 0.125, others => 0.0]);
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
   end Cardinal_Checks;
begin
   Properties;
   Cardinal_Checks;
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
