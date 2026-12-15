with Fixture_Tables;
with Fixture_Replay;
with Ada.Exceptions;
with AUnit.Test_Fixtures;
with AUnit.Test_Suites;

with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions;
with AUnit.Test_Caller;
with Ada.Text_IO;
with Ricemath_Paraxial;
with Ricemath_Paraxial.Real_Math;
with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;

--  AUnit tests exercise IEEE floating arithmetic outside SPARK.

procedure Check_API with SPARK_Mode => Off is
   package Fixtures is
      type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   end Fixtures;
   use AUnit.Assertions;
   use Ricemath_Paraxial;

   use Fixtures;

   procedure Check_Version (Test : in out Fixture);
   procedure Check_Errors (Test : in out Fixture);
   procedure Check_Constants (Test : in out Fixture);
   procedure Check_Reader (Test : in out Fixture);
   procedure Check_Replay (Test : in out Fixture);
   procedure Check_Dispatch (Test : in out Fixture);

   procedure Check_Dispatch (Test : in out Fixture) is
      pragma Unreferenced (Test);
      use Fixture_Replay;
      function Evaluate
        (Variant : String; Args : Fixture_Tables.Number_Array) return Outcome;
      function Evaluate
        (Variant : String; Args : Fixture_Tables.Number_Array) return Outcome
      is (if Variant = "invalid"
          then (False, Invalid_Input, 1, 0, (Invalid_Input, 1, 0, "", "a"))
          elsif Variant = "none"
          then (False, No_Value, 0, 0, (No_Value, 0, 0, ""))
          else (True, No_Value, 0, 0, Args (1)));
      function Run is new Replay (Float, Evaluate);
      Data    : constant Fixture_Tables.Table :=
        Fixture_Tables.Parse
          ("function|variant|args|error|o|scale|k|x"
           & ASCII.LF
           & "identity|-|1|-|1|0|0|1"
           & ASCII.LF
           & "identity|invalid|-|InvalidInput:a|-|-|-|-"
           & ASCII.LF
           & "identity|none|-|NoValue|-|-|-|-",
           '|');
      Summary : Report := Run (Data, "identity");
   begin
      Assert
        (Summary.Rows = 3 and Summary.Error_Rows = 2 and Summary.X_Rows = 1,
         "dispatch checks values and error variants");
      begin
         Summary := Run (Data, "absent");
         Assert (False, "missing function passed");
      exception
         when Fixture_Tables.Fixture_Error =>
            null;
      end;
   end Check_Dispatch;
   procedure Check_Reader (Test : in out Fixture) is
      pragma Unreferenced (Test);
      use Fixture_Tables;
      Bad  : Table;
      Data : constant Table :=
        Parse
          ("# comment" & ASCII.LF & "a|b|c" & ASCII.LF & "|nan|" & ASCII.LF,
           '|');
   begin
      Assert
        (Cell (Data, 1, "a") = "" and Cell (Data, 1, "c") = "",
         "empty fields survive");
      Assert (Double.Is_NaN (Number (Cell (Data, 1, "b"))), "NaN");
      Assert
        (not Double.Is_Finite (Number ("inf")) and Number ("-inf") < 0.0,
         "infinite fields");
      Assert (abs (Number ("1.25e-3") - 0.00125) < 1.0e-18, "decimal");
      Assert
        (Natural (Read ("tests/fixtures/values.tsv").Rows.Length) = 1335
         and Natural (Read ("tests/fixtures/values_f32.tsv").Rows.Length)
             = 1324,
         "Given fixtures, when read, then counts match Go TestFixtureTables");
      Assert (not Optional ("-").Present, "absent number");
      Assert
        (Cell (Parse ("a" & ASCII.CR & ASCII.LF & "b" & ASCII.CR), 1, "a")
         = "b",
         "CRLF line endings");
      Assert
        (Numbers ("-")'Length = 0 and Numbers ("1;2.5")'Length = 2, "lists");
      begin
         Bad := Parse ("a|b" & ASCII.LF & "x", '|');
         Assert (Bad.Rows.Is_Empty, "bad row must raise");
         Assert (False, "bad row accepted");
      exception
         when Fault : Fixture_Error =>
            Assert
              (Ada.Exceptions.Exception_Message (Fault)
               = "fixture line 2: bad field count",
               "Given a bad row, when read, then the error names its line");
      end;
   end Check_Reader;
   procedure Check_Replay (Test : in out Fixture) is
      pragma Unreferenced (Test);
      procedure Check is new Fixture_Replay.Check_Value (Long_Float);
      procedure Check_32 is new Fixture_Replay.Check_Value (Float);
      procedure Reject (Y, O, Scale, K : Long_Float);
      procedure Reject (Y, O, Scale, K : Long_Float) is
      begin
         Check (Y, O, Scale, K, Fixture_Tables.Optional ("-"));
         Assert (False, "incorrect replay passed");
      exception
         when Fixture_Tables.Fixture_Error =>
            null;
      end Reject;
   begin
      Check (1.0, 1.0, 0.0, 0.0, Fixture_Tables.Optional ("1"));
      Check (1.0 + 2.0**(-52), 1.0, 1.0, 1.0, Fixture_Tables.Optional ("1"));
      Check_32
        (1.0 + 2.0**(-23), 1.0, 1.0, 1.0, Fixture_Tables.Optional ("1"));
      Reject (2.0, 1.0, 1.0, 1.0);
      Reject (1.0 + 2.0**(-52), 1.0, 0.0, 1.0);
      Reject (Double.NaN, 1.0, 1.0, 1.0);
      Check (1.0, 1.0, 0.0, 0.0, Fixture_Tables.Optional ("2"));
   end Check_Replay;
   procedure Check_Version (Test : in out Fixture) is
      pragma Unreferenced (Test);
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line = "version = """ & Version & """" then
               Found := True;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "Version equals Cargo.toml");
   end Check_Version;

   procedure Check_Errors (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Bad   : constant Error := (Invalid_Input, 8, 1, "x", "distance");
      None  : constant Error := (No_Value, 0, 1, "r");
      Empty : constant Error := (Invalid_Input, 0, 0, "", "");
   begin
      Assert (Display (Bad) = "invalid input distance: x", "InvalidInput");
      Assert (Display (None) = "no value: r", "NoValue");
      Assert (Display (Empty) = "invalid input : ", "empty error fields");
   end Check_Errors;

   generic
      type Real is digits <>;
   procedure Check_Real;

   procedure Check_Real is
      package Values is new Real_Types (Real);
      use Values;
      package Math is new Ricemath_Paraxial.Real_Math (Real, Values);
      use Math;
      Pi_64   : constant Long_Float := 3.141592653589793;
      Identity : constant Ray_Matrix := (One, Zero, Zero, One);
      package Results is new Result_Types (Ray_Matrix);
      Good     : constant Results.Result := (True, No_Value, 0, 0, Identity);
      Bad      : constant Results.Result :=
        (False, No_Value, 0, 1, (No_Value, 0, 1, "r"));
      use type Interfaces.Unsigned_64;
      function Bits is new
        Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
      function Same (Left, Right : Real) return Boolean
      is (Bits (Long_Float (Left)) = Bits (Long_Float (Right)));
   begin
      Assert
        (Same (Zero, 0.0) and Same (One, 1.0) and Same (Two, 2.0),
         "integer constants");
      Assert
        (Same (Half, 0.5) and Same (Pi, Real (Pi_64)), "rounded constants");
      Assert (Same (Epsilon, 2.0**(1 - Real'Machine_Mantissa)), "epsilon");
      Assert (Same (Max, Real'Last), "largest finite value");
      Assert
        (Same (Min_Positive, 2.0**(Real'Machine_Emin - 1)), "normal minimum");
      Assert (Mantissa_Digits = Real'Machine_Mantissa, "mantissa bits");
      Assert (Same (From_F64 (0.1), Real (Long_Float'(0.1))), "from f64");
      Assert (Same (Real (To_F64 (0.5)), 0.5), "to f64");
      Assert (Same (From_F64 (-0.0), -0.0), "conversion signed zero");
      Assert (Is_NaN (From_F64 (Double.NaN)), "conversion NaN");
      Assert (not Is_Finite (From_F64 (Double.Infinity)), "infinity cast");
      Assert
        (Real'Machine_Mantissa /= 24
         or else not Is_Finite (From_F64 (Long_Float'Last)),
         "overflow");
      Assert (Same (Absolute (-0.0), Zero), "absolute negative zero");
      Assert (Same (Absolute (-2.5), 2.5), "absolute value");
      Assert
        (Same (Minimum (NaN, Two), Two) and Same (Maximum (NaN, Two), Two),
         "first NaN");
      Assert (Is_NaN (Minimum (Two, NaN)), "minimum second NaN");
      Assert (Is_NaN (Maximum (Two, NaN)), "maximum second NaN");
      Assert (Same (Minimum (Zero, -0.0), -0.0), "minimum signed zero");
      Assert (Same (Maximum (-0.0, Zero), Zero), "maximum signed zero");
      Assert (Is_NaN (NaN), "quiet NaN");
      Assert (not Is_Finite (Infinity) and Infinity > Max, "infinity");
      Assert
        (not Is_Finite (Neg_Infinity) and Neg_Infinity < -Max,
         "negative infinity");
      --  Same values as go/ and the Rust Float tests; bound is 4 epsilon.
      Assert (Same (Sqrt (4.0), 2.0) and Same (Sqrt (9.0), 3.0), "sqrt");
      Assert (Same (Sqrt (-0.0), -0.0), "sqrt signed zero");
      Assert (Is_NaN (Sqrt (-1.0)) and Is_NaN (Sqrt (NaN)), "sqrt NaN");
      Assert (Sqrt (Infinity) > Max, "sqrt infinity");
      Assert (Same (Atan2 (0.0, 1.0), 0.0), "atan2 zero");
      Assert (Same (Atan2 (-0.0, 1.0), -0.0), "atan2 negative zero");
      Assert (Same (Atan2 (0.0, -0.0), Pi), "atan2 zero over negative zero");
      Assert (Same (Atan2 (-0.0, -1.0), -Pi), "atan2 negative zero, X < 0");
      Assert (Is_NaN (Atan2 (NaN, 1.0)), "atan2 NaN");
      Assert
        (Absolute (Atan2 (1.0, 0.0) - Pi / 2.0) <= 4.0 * Epsilon,
         "atan2 half pi");
      Assert
        (Absolute (Atan2 (1.0, -1.0) - 3.0 * Pi / 4.0) <= 4.0 * Epsilon,
         "atan2 third quadrant");
      Assert (Same (Hypot (3.0, 4.0), 5.0), "hypot");
      Assert (Same (Hypot (-3.0, 4.0), 5.0), "hypot sign");
      Assert (Hypot (Zero, -0.0) = Zero, "hypot zero");
      Assert (Hypot (NaN, Infinity) > Max, "hypot infinity beats NaN");
      Assert (Is_NaN (Hypot (NaN, 1.0)), "hypot NaN");
      Assert
        (Is_Finite
           (Hypot (Max / 4.0, Max / 4.0)),
         "hypot without overflow of the squares");
      Assert
        (Same (Good.Value.A, Identity.A)
         and Same (Good.Value.B, Identity.B)
         and Same (Good.Value.C, Identity.C)
         and Same (Good.Value.D, Identity.D)
         and not Bad.Success,
         "result variants");
   end Check_Real;

   procedure Check_Constants (Test : in out Fixture) is
      pragma Unreferenced (Test);
      procedure Single is new Check_Real (Float);
      procedure Double is new Check_Real (Long_Float);
   begin
      Single;
      Double;
   end Check_Constants;

   package Caller is new AUnit.Test_Caller (Fixture);

   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Tests : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Tests.Add_Test (Caller.Create ("Version", Check_Version'Access));
      Tests.Add_Test (Caller.Create ("Errors", Check_Errors'Access));
      Tests.Add_Test (Caller.Create ("Constants", Check_Constants'Access));
      Tests.Add_Test (Caller.Create ("Fixture reader", Check_Reader'Access));
      Tests.Add_Test (Caller.Create ("Replay bounds", Check_Replay'Access));
      Tests.Add_Test
        (Caller.Create ("Replay dispatch", Check_Dispatch'Access));
      return Tests;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Status   : AUnit.Status;
   use type AUnit.Status;
begin
   Status := Run (Reporter);
   if Status /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Check_API;
