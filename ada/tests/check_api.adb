with AUnit.Test_Fixtures;
with AUnit.Test_Suites;

with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions;
with AUnit.Test_Caller;
with Ada.Text_IO;
with Ricemath_Paraxial;
with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;

--  AUnit tests exercise IEEE floating arithmetic outside SPARK.

package body Check_API
  with SPARK_Mode => Off
is
   package Check_Cases
     with SPARK_Mode => Off
   is
      package Fixtures is
         type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
      end Fixtures;

      function Suite return AUnit.Test_Suites.Access_Test_Suite;
   end Check_Cases;

   package body Check_Cases is
      use AUnit.Assertions;
      use Ricemath_Paraxial;

      use Fixtures;

      procedure Check_Version (Test : in out Fixture);
      procedure Check_Errors (Test : in out Fixture);
      procedure Check_Constants (Test : in out Fixture);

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
         Pi_64    : constant Long_Float := 3.141592653589793;
         Identity : constant Ray_Matrix := (One, Zero, Zero, One);
         package Results is new Result_Types (Ray_Matrix);
         Good     : constant Results.Result :=
           (True, No_Value, 0, 0, Identity);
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
           (Same (Min_Positive, 2.0**(Real'Machine_Emin - 1)),
            "normal minimum");
         Assert (Mantissa_Digits = Real'Machine_Mantissa, "mantissa bits");
         Assert (Is_NaN (NaN), "quiet NaN");
         Assert (not Is_Finite (Infinity) and Infinity > Max, "infinity");
         Assert
           (not Is_Finite (Neg_Infinity) and Neg_Infinity < -Max,
            "negative infinity");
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

      function Suite return AUnit.Test_Suites.Access_Test_Suite is
         Tests : constant AUnit.Test_Suites.Access_Test_Suite :=
           new AUnit.Test_Suites.Test_Suite;
      begin
         Tests.Add_Test (Caller.Create ("Version", Check_Version'Access));
         Tests.Add_Test (Caller.Create ("Errors", Check_Errors'Access));
         Tests.Add_Test (Caller.Create ("Constants", Check_Constants'Access));
         return Tests;
      end Suite;

   end Check_Cases;

   function Run is new AUnit.Run.Test_Runner_With_Status (Check_Cases.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Status   : AUnit.Status;
   use type AUnit.Status;
begin
   Status := Run (Reporter);
   if Status /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Check_API;
