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

   function Pick (R : T.Seidel_Sums; V : String) return Real
   is (if V = "spherical"
       then R.Spherical
       elsif V = "coma"
       then R.Coma
       elsif V = "astigmatism"
       then R.Astigmatism
       elsif V = "petzval"
       then R.Petzval
       else R.Distortion);

   --  Given surface_seidel fixture rows, when replayed, then values and
   --  error kinds and input names match.
   procedure Replay (Path : String);
   procedure Replay (Path : String) is
      D            : constant Table := Read (Path);
      Count, Fails : Natural := 0;
   begin
      for Row in 1 .. Natural (D.Rows.Length) loop
         if Cell (D, Row, "function") = "surface_seidel" then
            declare
               A   : constant Number_Array := Numbers (Cell (D, Row, "args"));
               R   : constant S.Seidel_Results.Result :=
                 S.Surface_Seidel
                   (Real (A (1)),
                    Real (A (2)),
                    Real (A (3)),
                    (Real (A (4)), Real (A (5))),
                    (Real (A (6)), Real (A (7))));
               Err : constant String := Cell (D, Row, "error");
            begin
               Count := Count + 1;
               Assert (R.Success = (Err = "-"), "row" & Row'Image);
               if R.Success then
                  Check_Value
                    (Pick (R.Value, Cell (D, Row, "variant")),
                     Numbers (Cell (D, Row, "o")) (1),
                     Numbers (Cell (D, Row, "scale")) (1),
                     Numbers (Cell (D, Row, "k")) (1),
                     Optional (Cell (D, Row, "x")));
               else
                  Fails := Fails + 1;
                  Assert
                    ((Err = "NoValue" and R.Kind = No_Value)
                     or else Err = "InvalidInput:" & R.Failure.Name,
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
      Sh  : constant T.Seidel_Sums :=
        S.Surface_Seidel (2.0, 1.0, 1.5, Marginal, Chief).Value;
      One : constant T.Seidel_Sums := S.Stop_Shift_Seidel (Sh, 0.5).Value;
      Tw  : constant T.Seidel_Sums :=
        S.Stop_Shift_Seidel (S.Stop_Shift_Seidel (Sh, 0.25).Value, 0.25).Value;
      Ln  : constant S.Seidel_Results.Result :=
        S.Thin_Lens_Seidel (2.0, 1.5, 0.3, -0.2, 0.1, 0.05);
      Ce  : constant T.Seidel_Sums :=
        S.Surface_Seidel (2.0, 1.0, 1.5, Marginal, (0.015, -0.03)).Value;
   begin
      Assert
        (S.Surface_Seidel (2.0, 1.5, 1.5, Marginal, Chief).Value
         = (others => Zero),
         "equal indices give zero sums");
      Assert
        (Near (Ce.Coma, Zero, Tol) and Near (Ce.Distortion, Zero, Tol),
         "chief through centre");
      Assert
        (Near
           (S.Surface_Seidel (0.0, 1.0, 1.5, Marginal, Chief).Value.Petzval,
            Zero,
            Tol),
         "flat surface has zero Petzval");
      Assert
        (Near
           (One.Distortion,
            Tw.Distortion,
            256.0 * Epsilon * (1.0 + abs One.Distortion))
         and Near (One.Coma, Sh.Coma + 0.5 * Sh.Spherical, Epsilon),
         "stop shift composes");
      Assert
        (S.System_Seidel
           ([2.0, -3.0], [1.0, 1.5, 1.0], [0.01], Marginal, Chief)
           .Success
         and S.System_Seidel ([], [1.0], [], Marginal, Chief).Success,
         "system sums are finite");
      Assert
        (Ln.Success
         and then Near (Ln.Value.Astigmatism, 0.005, Tol)
         and then Near (Ln.Value.Petzval, 0.005 / 1.5, Tol),
         "thin lens");
      Assert
        (Near (S.Best_Form_Shape (1.5, 1.0).Value, -5.0 / 7.0, 1.0e-6),
         "best form");
   end Properties;

   --  Given bad inputs, when checked, then the first bad input is named.
   procedure Errors;
   procedure Errors is
      procedure Fault (R : S.Seidel_Results.Result; Name : String) is
      begin
         Assert (R.Kind = Invalid_Input and then R.Failure.Name = Name, Name);
      end Fault;
   begin
      Fault (S.Surface_Seidel (NaN, 0.0, 0.0, Bad, Bad), "curvature");
      Fault (S.Surface_Seidel (2.0, 0.0, 0.0, Bad, Bad), "index_before");
      Fault (S.Surface_Seidel (2.0, 1.0, 0.0, Bad, Bad), "index_after");
      Fault (S.Surface_Seidel (2.0, 1.0, 1.5, Bad, Bad), "marginal");
      Fault (S.Surface_Seidel (2.0, 1.0, 1.5, Marginal, Bad), "chief");
      Assert
        (S.Surface_Seidel (Max, 1.0, 1.5, Marginal, Marginal).Kind = No_Value,
         "overflow");
      Fault (S.Thin_Lens_Seidel (0.0, 1.5, 0.0, 0.0, 0.1, 0.1), "power");
      Fault (S.Thin_Lens_Seidel (1.0, 1.0, 0.0, 0.0, 0.1, 0.1), "lens_index");
      Fault (S.System_Seidel ([1.0], [1.0], [], Marginal, Chief), "indices");
      Fault
        (S.System_Seidel ([1.0], [1.0, 1.5], [0.1], Marginal, Chief), "gaps");
      Fault (S.Stop_Shift_Seidel ((others => 1.0), NaN), "e");
      Assert
        (S.Stop_Shift_Seidel ((NaN, 1.0, 1.0, 1.0, 1.0), NaN).Kind = No_Value,
         "sums are checked before e");
      Assert (S.Best_Form_Shape (1.0, 0.0).Failure.Name = "lens_index", "bf");
   end Errors;

   procedure Check is
   begin
      Properties;
      Errors;
      Replay
        (if Real'Machine_Mantissa = 24
         then "tests/fixtures/values_f32.tsv"
         else "tests/fixtures/values.tsv");
   end Check;
end Seidel_Tests;
