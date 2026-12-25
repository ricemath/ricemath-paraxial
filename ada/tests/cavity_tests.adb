with AUnit.Assertions;  use AUnit.Assertions;
with Fixture_Tables;    use Fixture_Tables;
with Fixture_Replay;
with Ricemath_Paraxial; use Ricemath_Paraxial;
with Ricemath_Paraxial.Cavity;
--  Tests exercise IEEE arithmetic outside SPARK.

procedure Cavity_Tests with SPARK_Mode => Off is
   package T is new Real_Types (Real);
   use T;
   package C is new Ricemath_Paraxial.Cavity (Real, T);
   use C;
   procedure Check is new Fixture_Replay.Check_Value (Real);
   type Vector is array (Positive range <>) of Real;
   Rows_Seen : Natural := 0;

   function Convert (A : Number_Array) return Vector;
   function Convert (A : Number_Array) return Vector
   is ([for V of A => From_F64 (V)]);

   --  One row: success flag, error text and the selected value.
   type Outcome (Success : Boolean := False) is record
      Kind : Status_Kind := No_Value;
      Name : String (1 .. 16) := [others => ' '];
      Last : Natural := 0;
      V    : Real := Zero;
   end record;

   function Fail_Of (E : Error) return Outcome;
   function Fail_Of (E : Error) return Outcome is
      Result : Outcome (False);
   begin
      Result.Kind := E.Kind;
      if E.Kind = Invalid_Input then
         Result.Last := E.Name'Length;
         Result.Name (1 .. E.Name'Length) := E.Name;
      end if;
      return Result;
   end Fail_Of;

   function Pick (S : Scalar_Results.Result) return Outcome;
   function Pick (S : Scalar_Results.Result) return Outcome
   is (if S.Success
       then (True, No_Value, [others => ' '], 0, S.Value)
       else Fail_Of (S.Failure));

   function Evaluate (Name, Variant : String; A : Vector) return Outcome;
   function Evaluate (Name, Variant : String; A : Vector) return Outcome is
      Is_Second : constant Boolean :=
        Variant = "mirror_2"
        or Variant = "position"
        or (Variant'Length >= 3
            and then Variant (Variant'Last - 2 .. Variant'Last) = ".im");
   begin
      if Name = "g_parameter" then
         return Pick (G_Parameter (A (1), A (2)));
      elsif Name = "gouy_phase_one_pass" then
         return Pick (Gouy_Phase_One_Pass (A (1), A (2), A (3)));
      elsif Name = "cavity_waist" then
         declare
            R : constant Waist_Results.Result :=
              Cavity_Waist (A (1), A (2), A (3), A (4));
         begin
            return
              (if R.Success
               then
                 (True,
                  No_Value,
                  [others => ' '],
                  0,
                  (if Is_Second then R.Value.Position else R.Value.Radius))
               else Fail_Of (R.Failure));
         end;
      elsif Name = "mirror_spot_radii" then
         declare
            R : constant Spot_Results.Result :=
              Mirror_Spot_Radii (A (1), A (2), A (3), A (4));
         begin
            return
              (if R.Success
               then
                 (True,
                  No_Value,
                  [others => ' '],
                  0,
                  (if Is_Second then R.Value.Mirror_2 else R.Value.Mirror_1))
               else Fail_Of (R.Failure));
         end;
      end if;
      declare
         M : constant Ray_Matrix := (A (1), A (2), A (3), A (4));
      begin
         if Name = "round_trip_stability" then
            return Pick (Round_Trip_Stability (M));
         elsif Name = "round_trip_gouy" then
            return Pick (Round_Trip_Gouy (M));
         elsif Name = "round_trip_q" then
            declare
               R : constant Complex_Results.Result := Round_Trip_Q (M);
            begin
               return
                 (if R.Success
                  then
                    (True,
                     No_Value,
                     [others => ' '],
                     0,
                     (if Is_Second then R.Value.Im else R.Value.Re))
                  else Fail_Of (R.Failure));
            end;
         end if;
      end;
      raise Fixture_Error with Name;
   end Evaluate;

   procedure Replay (Path : String; Expected : Natural; Headless : Boolean);
   procedure Replay (Path : String; Expected : Natural; Headless : Boolean) is
      Data  : Table := Read (Path);
      Count : Natural := 0;
   begin
      if Headless then
         Data.Rows.Prepend (Data.Columns);
         Data.Columns :=
           Parse ("function|variant|args|error|o|o_dec|scale|k|x", '|')
             .Columns;
      end if;
      for Row in 1 .. Natural (Data.Rows.Length) loop
         declare
            Name : constant String := Cell (Data, Row, "function");
         begin
            if Name
               in "g_parameter"
                | "cavity_waist"
                | "mirror_spot_radii"
                | "gouy_phase_one_pass"
                | "round_trip_stability"
                | "round_trip_q"
                | "round_trip_gouy"
            then
               Count := Count + 1;
               declare
                  R   : constant Outcome :=
                    Evaluate
                      (Name,
                       Cell (Data, Row, "variant"),
                       Convert (Numbers (Cell (Data, Row, "args"))));
                  Err : constant String := Cell (Data, Row, "error");
               begin
                  Assert (R.Success = (Err = "-"), Name & Row'Image);
                  if not R.Success then
                     Assert
                       ((Err = "NoValue" and R.Kind = No_Value)
                        or else (R.Kind = Invalid_Input
                                 and then (Err = R.Name (1 .. R.Last)
                                           or else "InvalidInput:"
                                                   & R.Name (1 .. R.Last)
                                                   = Err)),
                        Name & Row'Image & ": " & Err);
                  else
                     Check
                       (R.V,
                        Numbers (Cell (Data, Row, "o")) (1),
                        Numbers (Cell (Data, Row, "scale")) (1),
                        Numbers (Cell (Data, Row, "k")) (1),
                        Optional (Cell (Data, Row, "x")));
                  end if;
               end;
            end if;
         end;
      end loop;
      Assert (Count = Expected, Path & Count'Image);
      Rows_Seen := Rows_Seen + Count;
   end Replay;

   --  Given invalid inputs, when called, then Invalid_Input names the input.
   procedure Invalid_Inputs;
   procedure Invalid_Inputs is
      G : constant Scalar_Results.Result := G_Parameter (Zero, One);
      W : constant Waist_Results.Result := Cavity_Waist (One, One, One, -One);
      Q : constant Complex_Results.Result :=
        Round_Trip_Q ((Infinity, One, One, One));
   begin
      Assert
        (not G.Success
         and then G.Kind = Invalid_Input
         and then G.Failure.Name = "length",
         "g_parameter length");
      Assert
        (not W.Success
         and then W.Kind = Invalid_Input
         and then W.Failure.Name = "wavelength",
         "cavity_waist wavelength");
      Assert
        (not Q.Success
         and then Q.Kind = Invalid_Input
         and then Q.Failure.Name = "m",
         "round_trip_q matrix");
   end Invalid_Inputs;
begin
   Invalid_Inputs;
   if Real'Machine_Mantissa = 24 then
      Replay ("tests/fixtures/values_f32.tsv", 181, False);
      Replay ("tests/data/round_trip_f32.tsv", 45, True);
   else
      Replay ("tests/fixtures/values.tsv", 181, False);
      Replay ("tests/data/round_trip.tsv", 48, True);
   end if;
end Cavity_Tests;
