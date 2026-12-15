with AUnit.Assertions;  use AUnit.Assertions;
with Fixture_Replay;
with Fixture_Tables;    use Fixture_Tables;
with Ricemath_Paraxial; use Ricemath_Paraxial;
with Ricemath_Paraxial.Seidel;
--  Tests exercise IEEE arithmetic outside SPARK.

package body Seidel_Tests
  with SPARK_Mode => Off
is
   package T is new Real_Types (Real);
   use T;
   package S is new Ricemath_Paraxial.Seidel (Real, T);
   procedure Check_Value is new Fixture_Replay.Check_Value (Real);
   Marginal : constant Ray := (0.02, -0.03);
   Chief    : constant Ray := (0.01, 0.04);
   Bad      : constant Ray := (NaN, Infinity);
   type Vector is array (Positive range <>) of Real;

   function Near (A, B, Bound : Real) return Boolean
   is (abs (A - B) <= Bound);

   function Pick (R : T.Seidel_Sums; Variant : String) return Real
   is (if Variant = "spherical"
       then R.Spherical
       elsif Variant = "coma"
       then R.Coma
       elsif Variant = "astigmatism"
       then R.Astigmatism
       elsif Variant = "petzval"
       then R.Petzval
       else R.Distortion);

   --  Given surface_seidel fixture rows, when replayed, then values and
   --  error kinds and input names match.
   procedure Replay (Path : String);
   procedure Replay (Path : String) is
      Data  : constant Table := Read (Path);
      Count : Natural := 0;
      Fails : Natural := 0;
   begin
      for Row in 1 .. Natural (Data.Rows.Length) loop
         if Cell (Data, Row, "function") = "surface_seidel" then
            declare
               A   : constant Number_Array :=
                 Numbers (Cell (Data, Row, "args"));
               R   : constant S.Seidel_Results.Result :=
                 S.Surface_Seidel
                   (Real (A (1)),
                    Real (A (2)),
                    Real (A (3)),
                    (Real (A (4)), Real (A (5))),
                    (Real (A (6)), Real (A (7))));
               Err : constant String := Cell (Data, Row, "error");
            begin
               Count := Count + 1;
               Assert (R.Success = (Err = "-"), "row" & Row'Image);
               if R.Success then
                  Check_Value
                    (Pick (R.Value, Cell (Data, Row, "variant")),
                     Numbers (Cell (Data, Row, "o")) (1),
                     Numbers (Cell (Data, Row, "scale")) (1),
                     Numbers (Cell (Data, Row, "k")) (1),
                     Optional (Cell (Data, Row, "x")));
               else
                  Fails := Fails + 1;
                  Assert
                    ((Err = "NoValue" and R.Kind = No_Value)
                     or else (R.Kind = Invalid_Input
                              and then
                                Err = "InvalidInput:" & R.Failure.Name),
                     "error row" & Row'Image);
               end if;
            end;
         end if;
      end loop;
      Assert (Count = 184 and Fails = 9, Path & Count'Image & Fails'Image);
   end Replay;

   --  Given Rust property cases, when evaluated, then the sums hold.
   procedure Properties;
   procedure Properties is
      Tol : constant Real := 64.0 * Epsilon;
   begin
      for C of Vector'[-4.0, 0.0, 2.0] loop
         declare
            Eq : constant T.Seidel_Sums :=
              S.Surface_Seidel (C, 1.5, 1.5, Marginal, Chief).Value;
            Ce : constant T.Seidel_Sums :=
              S.Surface_Seidel (C, 1.0, 1.5, Marginal, (0.015, -0.015 * C))
                .Value;
         begin
            Assert
              (Eq = (Zero, Zero, Zero, Zero, Zero),
               "equal indices give zero sums");
            Assert
              (Near (Ce.Coma, Zero, Tol)
               and Near (Ce.Astigmatism, Zero, Tol)
               and Near (Ce.Distortion, Zero, Tol),
               "chief through the centre");
         end;
      end loop;
      Assert
        (Near
           (S.Surface_Seidel (0.0, 1.0, 1.5, Marginal, Chief).Value.Petzval,
            Zero,
            Tol),
         "flat surface has zero Petzval");
      Assert
        (Near
           (S.Surface_Seidel (2.0, 1.0, 1.5, (0.02, -0.04), Chief)
              .Value
              .Spherical,
            Zero,
            Tol),
         "marginal through the centre");
   end Properties;

   --  Given sums, when the stop is shifted, then the relations hold.
   procedure Shifts;
   procedure Shifts is
      Sums     : constant T.Seidel_Sums :=
        S.Surface_Seidel (2.0, 1.0, 1.5, Marginal, Chief).Value;
      One_Step : constant T.Seidel_Sums :=
        S.Stop_Shift_Seidel (Sums, 0.5).Value;
      Two_Step : constant T.Seidel_Sums :=
        S.Stop_Shift_Seidel (S.Stop_Shift_Seidel (Sums, 0.25).Value, 0.25)
          .Value;
      Lens     : constant S.Seidel_Results.Result :=
        S.System_Seidel
          ([2.0, -3.0], [1.0, 1.5, 1.0], [0.01], Marginal, Chief);
      Empty    : constant S.Seidel_Results.Result :=
        S.System_Seidel ([], [1.0], [], Marginal, Chief);
   begin
      Assert
        (Near
           (One_Step.Distortion,
            Two_Step.Distortion,
            256.0 * Epsilon * (1.0 + abs One_Step.Distortion)),
         "stop shift composes");
      Assert
        (Near (One_Step.Coma, Sums.Coma + 0.5 * Sums.Spherical, Epsilon)
         and One_Step.Petzval = Sums.Petzval,
         "stop shift relations");
      Assert (Lens.Success, "system sums are finite");
      Assert
        (Empty.Success and then Empty.Value.Spherical = Zero,
         "empty system gives zero");
   end Shifts;

   procedure Lens_Forms;
   procedure Lens_Forms is
      R : constant S.Seidel_Results.Result :=
        S.Thin_Lens_Seidel (2.0, 1.5, 0.3, -0.2, 0.1, 0.05);
   begin
      Assert
        (R.Success
         and then Near (R.Value.Astigmatism, 0.005, 64.0 * Epsilon)
         and then Near (R.Value.Petzval, 0.005 / 1.5, 64.0 * Epsilon)
         and then R.Value.Distortion = Zero,
         "thin lens sums");
      Assert
        (Near (S.Best_Form_Shape (1.5, 1.0).Value, -5.0 / 7.0, 1.0e-6),
         "best form");
   end Lens_Forms;

   --  Given bad inputs, when checked, then the first bad input is named.
   procedure Errors;
   procedure Errors is
      procedure Fault (R : S.Seidel_Results.Result; Name : String);
      procedure Fault (R : S.Seidel_Results.Result; Name : String) is
      begin
         Assert
           (not R.Success
            and then R.Kind = Invalid_Input
            and then R.Failure.Name = Name,
            "input error: " & Name);
      end Fault;
   begin
      Fault (S.Surface_Seidel (NaN, 0.0, 0.0, Bad, Bad), "curvature");
      Fault (S.Surface_Seidel (2.0, 0.0, 0.0, Bad, Bad), "index_before");
      Fault (S.Surface_Seidel (2.0, 1.0, 0.0, Bad, Bad), "index_after");
      Fault (S.Surface_Seidel (2.0, 1.0, 1.5, Bad, Bad), "marginal");
      Fault (S.Surface_Seidel (2.0, 1.0, 1.5, Marginal, Bad), "chief");
      Assert
        (S.Surface_Seidel (Max, 1.0, 1.5, Marginal, Marginal).Kind
         = No_Value,
         "overflow");
      Fault (S.Thin_Lens_Seidel (0.0, 1.5, 0.0, 0.0, 0.1, 0.1), "power");
      Fault
        (S.Thin_Lens_Seidel (1.0, 1.0, 0.0, 0.0, 0.1, 0.1), "lens_index");
      Fault (S.System_Seidel ([1.0], [1.0], [], Marginal, Chief), "indices");
      Fault
        (S.System_Seidel ([1.0], [1.0, 1.5], [0.1], Marginal, Chief), "gaps");
      Fault (S.Stop_Shift_Seidel ((others => 1.0), NaN), "e");
      Assert
        (S.Stop_Shift_Seidel ((NaN, 1.0, 1.0, 1.0, 1.0), NaN).Kind
         = No_Value,
         "sums are checked before e");
      Assert
        (S.Best_Form_Shape (1.0, 0.0).Failure.Name = "lens_index",
         "best form index");
   end Errors;

   procedure Check is
   begin
      Properties;
      Shifts;
      Lens_Forms;
      Errors;
      Replay
        (if Real'Machine_Mantissa = 24
         then "tests/fixtures/values_f32.tsv"
         else "tests/fixtures/values.tsv");
   end Check;
end Seidel_Tests;
