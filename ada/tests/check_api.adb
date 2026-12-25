with Ricemath_Paraxial.Lens;
with Lens_Tests;
with Matrix_Tests;
with Seidel_Tests;
with Doc_Tests;
with Gaussian_Tests;
with Modes_Tests;
with Cavity_Tests;
with Beam_Cardinal_Tests;
with Ricemath_Paraxial.Beam;
with Ricemath_Paraxial.Cardinal;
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

   procedure Check_Beam_Cardinal (Test : in out Fixture);
   procedure Check_Beam_Cardinal (Test : in out Fixture) is
      pragma Unreferenced (Test);
      procedure Single is new Beam_Cardinal_Tests (Float);
      procedure Double is new Beam_Cardinal_Tests (Long_Float);
   begin
      Single;
      Double;
   end Check_Beam_Cardinal;
   procedure Check_Cavity (Test : in out Fixture);
   procedure Check_Cavity (Test : in out Fixture) is
      pragma Unreferenced (Test);
      procedure Single is new Cavity_Tests (Float);
      procedure Double is new Cavity_Tests (Long_Float);
   begin
      Single;
      Double;
   end Check_Cavity;
   procedure Check_Gaussian (Test : in out Fixture);
   procedure Check_Gaussian (Test : in out Fixture) is
      pragma Unreferenced (Test);
      procedure Single is new Gaussian_Tests (Float);
      procedure Double is new Gaussian_Tests (Long_Float);
   begin
      Single;
      Double;
   end Check_Gaussian;
   --  Given mode amplitudes, when replayed and misused, then both widths pass.
   procedure Check_Modes (Test : in out Fixture);
   procedure Check_Modes (Test : in out Fixture) is
      pragma Unreferenced (Test);
      procedure Single is new Modes_Tests (Float);
      procedure Double is new Modes_Tests (Long_Float);
   begin
      Single;
      Double;
   end Check_Modes;
   --  Given lens fixtures, when replayed, then both widths pass.
   procedure Check_Lens (Test : in out Fixture);
   procedure Check_Lens (Test : in out Fixture) is
      pragma Unreferenced (Test);
      package Lens_32 is new Lens_Tests (Float);
      package Lens_64 is new Lens_Tests (Long_Float);
   begin
      Lens_32.Check;
      Lens_64.Check;
   end Check_Lens;
   --  Given matrix fixtures, when replayed, then both widths pass.
   procedure Check_Matrix (Test : in out Fixture);
   procedure Check_Matrix (Test : in out Fixture) is
      pragma Unreferenced (Test);
      package Matrix_32 is new Matrix_Tests (Float);
      package Matrix_64 is new Matrix_Tests (Long_Float);
   begin
      Matrix_32.Check;
      Matrix_64.Check;
   end Check_Matrix;
   --  Given docs/ada.md, when it is read, then the example and the function
   --  list match the code.
   procedure Check_Docs (Test : in out Fixture);
   procedure Check_Docs (Test : in out Fixture) is
      pragma Unreferenced (Test);
   begin
      Doc_Tests.Check;
   end Check_Docs;
   procedure Check_Seidel (Test : in out Fixture);
   procedure Check_Seidel (Test : in out Fixture) is
      pragma Unreferenced (Test);
      package Seidel_32 is new Seidel_Tests (Float);
      package Seidel_64 is new Seidel_Tests (Long_Float);
   begin
      Seidel_32.Check;
      Seidel_64.Check;
   end Check_Seidel;
   --  Given ordinary inputs, when widths differ, then results agree to 1e-5.
   procedure Check_Widths (Test : in out Fixture);
   procedure Check_Widths (Test : in out Fixture) is
      pragma Unreferenced (Test);
      package L32 is new Ricemath_Paraxial.Lens (Float, Single);
      package L64 is new Ricemath_Paraxial.Lens (Long_Float, Double);
      package B32 is new Ricemath_Paraxial.Beam (Float, Single);
      package B64 is new Ricemath_Paraxial.Beam (Long_Float, Double);
      package C32 is new Ricemath_Paraxial.Cardinal (Float, Single);
      package C64 is new Ricemath_Paraxial.Cardinal (Long_Float, Double);
      procedure Close (X : Float; Y : Long_Float);
      procedure Close (X : Float; Y : Long_Float) is
      begin
         Assert
           (abs (Long_Float (X) - Y) <= 1.0e-5 * abs Y, "f32 agrees with f64");
      end Close;
   begin
      for I in 1 .. 2 loop
         declare
            M : constant Double.Ray_Matrix :=
              (if I = 1 then (1.0, 0.0, -0.5, 1.0) else (1.0, 0.4, 0.0, 1.0));
            X : constant B32.Complex_Results.Result :=
              B32.Transform_Q
                ((Float (M.A), Float (M.B), Float (M.C), Float (M.D)),
                 (0.3, 1.2));
            Y : constant B64.Complex_Results.Result :=
              B64.Transform_Q (M, (0.3, 1.2));
         begin
            Close (X.Value.Re, Y.Value.Re);
            Close (X.Value.Im, Y.Value.Im);
         end;
      end loop;
      declare
         X : constant B32.Waist_Results.Result :=
           B32.Waist_After_System
             ((1.0, 0.0, -10.0, 1.0), (0.001, -0.02), 1.0e-6, 1.0, 1.0);
         Y : constant B64.Waist_Results.Result :=
           B64.Waist_After_System
             ((1.0, 0.0, -10.0, 1.0), (0.001, -0.02), 1.0e-6, 1.0, 1.0);
         P : constant C32.Cardinal_Results.Result :=
           C32.Cardinal_Points ((0.75, 0.125, -2.0, 0.5), 1.0, 1.5);
         Q : constant C64.Cardinal_Results.Result :=
           C64.Cardinal_Points ((0.75, 0.125, -2.0, 0.5), 1.0, 1.5);
      begin
         Close (X.Value.Radius, Y.Value.Radius);
         Close (X.Value.Position, Y.Value.Position);
         Close (P.Value.Power, Q.Value.Power);
         Close (P.Value.Front_Focal_Point, Q.Value.Front_Focal_Point);
         Close (P.Value.Back_Focal_Point, Q.Value.Back_Focal_Point);
         Close (P.Value.Front_Principal_Point, Q.Value.Front_Principal_Point);
         Close (P.Value.Back_Principal_Point, Q.Value.Back_Principal_Point);
         Close (P.Value.Front_Nodal_Point, Q.Value.Front_Nodal_Point);
         Close (P.Value.Back_Nodal_Point, Q.Value.Back_Nodal_Point);
      end;
      declare
         M : constant Single.Ray_Matrix :=
           L32.Thick_Lens_Matrix (0.2, -0.1, 0.05, 1.5, 1.0).Value;
         N : constant Double.Ray_Matrix :=
           L64.Thick_Lens_Matrix (0.2, -0.1, 0.05, 1.5, 1.0).Value;
         I : constant Single.Image := L32.Thin_Lens_Image (0.5, 1.5).Value;
         J : constant Double.Image := L64.Thin_Lens_Image (0.5, 1.5).Value;
      begin
         Close (M.A, N.A);
         Close (M.B, N.B);
         Close (M.C, N.C);
         Close (M.D, N.D);
         Close
           (L32.Thick_Lens_Focal_Length (0.2, -0.1, 0.05, 1.5, 1.0).Value,
            L64.Thick_Lens_Focal_Length (0.2, -0.1, 0.05, 1.5, 1.0).Value);
         Close (I.Distance, J.Distance);
         Close (I.Magnification, J.Magnification);
      end;
   end Check_Widths;
   procedure Check_Version (Test : in out Fixture);
   procedure Check_Errors (Test : in out Fixture);
   procedure Check_Constants (Test : in out Fixture);
   procedure Check_Reader (Test : in out Fixture);
   procedure Check_Replay (Test : in out Fixture);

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
      Pi_64    : constant Long_Float := 3.141592653589793;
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
        (Is_Finite (Hypot (Max / 4.0, Max / 4.0)),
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
      Tests.Add_Test (Caller.Create ("Optics", Check_Beam_Cardinal'Access));
      Tests.Add_Test (Caller.Create ("Widths", Check_Widths'Access));
      Tests.Add_Test (Caller.Create ("Gaussian", Check_Gaussian'Access));
      Tests.Add_Test (Caller.Create ("Modes", Check_Modes'Access));
      Tests.Add_Test (Caller.Create ("Cavity", Check_Cavity'Access));
      Tests.Add_Test (Caller.Create ("Lens", Check_Lens'Access));
      Tests.Add_Test (Caller.Create ("Matrix", Check_Matrix'Access));
      Tests.Add_Test (Caller.Create ("Seidel", Check_Seidel'Access));
      Tests.Add_Test (Caller.Create ("Docs", Check_Docs'Access));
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
