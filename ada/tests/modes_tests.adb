with Interfaces;
with AUnit.Assertions;  use AUnit.Assertions;
with Fixture_Tables;    use Fixture_Tables;
with Ricemath_Paraxial; use Ricemath_Paraxial;
with Ricemath_Paraxial.Modes;
--  Tests use IEEE arithmetic outside SPARK.

procedure Modes_Tests with SPARK_Mode => Off is
   use type Interfaces.Unsigned_32;
   package T is new Real_Types (Real);
   use T;
   package M is new Ricemath_Paraxial.Modes (Real, T);

   --  Given the oracle file of the Rust test, when each row is evaluated
   --  in Long_Float, then the error is at most 256 eps times the scale.
   --  Only the order columns are whole numbers; other rows give 0.
   function Order (V : Long_Float) return Interfaces.Unsigned_32
   is (if V >= 0.0 and then V <= 10_000.0
       then Interfaces.Unsigned_32 (V)
       else 0);
   procedure Replay;
   procedure Replay is
      Data  : Table := Read ("tests/data/modes.tsv");
      Count : Natural := 0;
      Eps   : constant Long_Float := 2.0**(1 - Long_Float'Machine_Mantissa);
   begin
      Data.Rows.Prepend (Data.Columns);
      for Row of Data.Rows loop
         declare
            Name   : constant String := Row.Element (1);
            A      : constant Number_Array := Numbers (Row.Element (2));
            Want   : constant Long_Float := Number (Row.Element (3));
            Want_I : constant Long_Float := Number (Row.Element (4));
            Scale  : constant Long_Float := Number (Row.Element (7));
            Re, Im : Real := Zero;
            O0     : constant Interfaces.Unsigned_32 := Order (A (1));
            O1     : constant Interfaces.Unsigned_32 := Order (A (2));
         begin
            if Name = "hermite_gauss_amplitude" then
               declare
                  R : constant M.Complex_Results.Result :=
                    M.Hermite_Gauss_Amplitude
                      (O0,
                       O1,
                       Real (A (3)),
                       Real (A (4)),
                       Real (A (5)),
                       Real (A (6)),
                       Real (A (7)),
                       Real (A (8)));
               begin
                  Assert (R.Success, "hg amplitude " & Row.Element (2));
                  Re := R.Value.Re;
                  Im := R.Value.Im;
               end;
            elsif Name = "laguerre_gauss_amplitude" then
               declare
                  R : constant M.Complex_Results.Result :=
                    M.Laguerre_Gauss_Amplitude
                      (O0,
                       Interfaces.Integer_32 (A (2)),
                       Real (A (3)),
                       Real (A (4)),
                       Real (A (5)),
                       Real (A (6)),
                       Real (A (7)),
                       Real (A (8)));
               begin
                  Assert (R.Success, "lg amplitude " & Row.Element (2));
                  Re := R.Value.Re;
                  Im := R.Value.Im;
               end;
            elsif Name = "hermite_gauss_intensity" then
               declare
                  R : constant M.Scalar_Results.Result :=
                    M.Hermite_Gauss_Intensity
                      (O0,
                       O1,
                       Real (A (3)),
                       Real (A (4)),
                       Real (A (5)),
                       Real (A (6)),
                       Real (A (7)),
                       Real (A (8)));
               begin
                  Assert (R.Success, "hg intensity " & Row.Element (2));
                  Re := R.Value;
               end;
            elsif Name = "laguerre_gauss_intensity" then
               declare
                  R : constant M.Scalar_Results.Result :=
                    M.Laguerre_Gauss_Intensity
                      (O0,
                       Interfaces.Integer_32 (A (2)),
                       Real (A (3)),
                       Real (A (4)),
                       Real (A (5)),
                       Real (A (6)),
                       Real (A (7)),
                       Real (A (8)));
               begin
                  Assert (R.Success, "lg intensity " & Row.Element (2));
                  Re := R.Value;
               end;
            else
               declare
                  R : constant M.Complex_Results.Result :=
                    M.Elliptical_Gauss_Amplitude
                      (Real (A (1)),
                       Real (A (2)),
                       Real (A (3)),
                       Real (A (4)),
                       Real (A (5)),
                       Real (A (6)),
                       Real (A (7)),
                       Real (A (8)),
                       Real (A (9)));
               begin
                  Assert (R.Success, "elliptical " & Row.Element (2));
                  Re := R.Value.Re;
                  Im := R.Value.Im;
               end;
            end if;
            Assert
              (abs (Long_Float (Re) - Want) <= 256.0 * Eps * Scale
               and abs (Long_Float (Im) - Want_I) <= 256.0 * Eps * Scale,
               "outside bound: " & Name & " " & Row.Element (2));
            Count := Count + 1;
         end;
      end loop;
      Assert (Count = 164 + 160, "row count" & Count'Image);
   end Replay;

   --  Given invalid inputs, when called, then the named input is reported.
   procedure Errors;
   procedure Errors is
      procedure Named (E : Error; Name : String);
      procedure Named (E : Error; Name : String) is
      begin
         Assert
           (E.Kind = Invalid_Input and then E.Name = Name,
            "wrong error, wanted " & Name);
      end Named;
      W  : constant Real := 0.001;
      Wl : constant Real := 1.0E-6;
      HG : constant M.Complex_Results.Result :=
        M.Hermite_Gauss_Amplitude
          (M.Max_Order + 1, 0, Zero, Zero, Zero, W, Wl, One);
      LG : constant M.Scalar_Results.Result :=
        M.Laguerre_Gauss_Intensity (0, 0, -One, Zero, Zero, W, Wl, One);
      EG : constant M.Complex_Results.Result :=
        M.Elliptical_Gauss_Amplitude
          (Zero, Zero, Zero, Zero, W, Zero, Zero, Wl, One);
   begin
      Assert (not HG.Success and not LG.Success and not EG.Success, "fail");
      Named (HG.Failure, "l");
      Named (LG.Failure, "r");
      Named (EG.Failure, "waist_x");
   end Errors;

begin
   if Real'Machine_Mantissa = Long_Float'Machine_Mantissa then
      Replay;
   end if;
   Errors;
end Modes_Tests;
