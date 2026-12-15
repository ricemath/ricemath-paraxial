with Ricemath_Paraxial.Matrix;
with AUnit.Assertions;  use AUnit.Assertions;
with Fixture_Tables;    use Fixture_Tables;
with Fixture_Replay;
with Ricemath_Paraxial; use Ricemath_Paraxial;
--  Tests exercise IEEE arithmetic outside SPARK.

package body Matrix_Tests
  with SPARK_Mode => Off
is
   package T is new Real_Types (Real);
   use T;
   package M is new Ricemath_Paraxial.Matrix (Real, T);
   type Vector is array (Positive range <>) of Real;
   subtype Output is Vector (1 .. 4);
   package Results is new Result_Types (Output);
   procedure Check_Value is new Fixture_Replay.Check_Value (Real);
   Names : constant Fixture_Tables.Fields.Vector :=
     Parse
       ("propagation|thin_lens|curved_mirror|curved_interface|compose|"
        & "system_matrix|trace_ray|determinant",
        '|')
       .Columns;
   function Pack (R : M.Matrix_Results.Result) return Results.Result
   is (if R.Success
       then
         (True,
          No_Value,
          0,
          0,
          [R.Value.A, R.Value.B, R.Value.C, R.Value.D])
       else Results.Fail (R.Failure));
   function Pack (R : M.Ray_Results.Result) return Results.Result
   is (if R.Success
       then (True, No_Value, 0, 0, [R.Value.Height, R.Value.Slope, 0.0, 0.0])
       else Results.Fail (R.Failure));
   function Pack (R : M.Scalar_Results.Result) return Results.Result
   is (if R.Success
       then (True, No_Value, 0, 0, [R.Value, 0.0, 0.0, 0.0])
       else Results.Fail (R.Failure));
   function Mat (A : Vector; First : Positive := 1) return Ray_Matrix
   is ((A (First), A (First + 1), A (First + 2), A (First + 3)));
   function Evaluate (Name : String; A : Vector) return Results.Result;
   function Evaluate (Name : String; A : Vector) return Results.Result is
   begin
      return
        (case Names.Find_Index (Name) is
           when 1      => Pack (M.Propagation (A (1))),
           when 2      => Pack (M.Thin_Lens (A (1))),
           when 3      => Pack (M.Curved_Mirror (A (1))),
           when 4      => Pack (M.Curved_Interface (A (1), A (2), A (3))),
           when 5      => Pack (M.Compose (Mat (A, 1), Mat (A, 5))),
           when 6      =>
             Pack
               (M.System_Matrix
                  ([for I in 1 .. A'Length / 4 => Mat (A, 4 * I - 3)])),
           when 7      => Pack (M.Trace_Ray (Mat (A), (A (5), A (6)))),
           when 8      => Pack (M.Determinant (Mat (A))),
           when others => raise Fixture_Error);
   end Evaluate;
   procedure Check_Row (Data : Table; Row : Positive; Name : String);
   procedure Check_Row (Data : Table; Row : Positive; Name : String) is
      Args    : constant Number_Array := Numbers (Cell (Data, Row, "args"));
      R       : constant Results.Result :=
        Evaluate (Name, [for V of Args => Real (V)]);
      Err     : constant String := Cell (Data, Row, "error");
      O       : constant Number_Array := Numbers (Cell (Data, Row, "o"));
      S       : constant Number_Array := Numbers (Cell (Data, Row, "scale"));
      K       : constant Number_Array := Numbers (Cell (Data, Row, "k"));
      X       : constant Number_Array := Numbers (Cell (Data, Row, "x"));
      Variant : constant String := Cell (Data, Row, "variant");
      Index   : constant Positive :=
        (if Variant = "b" or Variant = "slope"
         then 2
         elsif Variant = "c"
         then 3
         elsif Variant = "d"
         then 4
         else 1);
   begin
      Assert (R.Success = (Err = "-"), Name & Row'Image);
      if not R.Success then
         Assert
           ((Err = "NoValue" and R.Kind = No_Value)
            or else (R.Kind = Invalid_Input
                     and then "InvalidInput:" & R.Failure.Name = Err),
            Name & Row'Image & ": " & Display (R.Failure));
      else
         Check_Value
           (R.Value (Index),
            O (1),
            S (1),
            K (1),
            (if X'Length = 1 then (True, X (1)) else (Present => False)));
      end if;
   end Check_Row;
   procedure Replay (Path : String; Expected : Natural);
   procedure Replay (Path : String; Expected : Natural) is
      Data  : constant Table := Read (Path);
      Count : Natural := 0;
   begin
      for Row in 1 .. Natural (Data.Rows.Length) loop
         if Names.Contains (Cell (Data, Row, "function")) then
            Count := Count + 1;
            Check_Row (Data, Row, Cell (Data, Row, "function"));
         end if;
      end loop;
      Assert (Count = Expected, Path & " row count" & Count'Image);
   end Replay;
   --  Given the Rust unit tests, when ported, then the same values and errors.
   procedure Rust_Tests;
   procedure Rust_Tests is
      S : constant Ray_Matrix := (1.0, 2.0, 3.0, 4.0);
      F : constant Ray_Matrix := (5.0, 6.0, 7.0, 8.0);
      P : constant Ray_Matrix := (19.0, 22.0, 43.0, 50.0);
      Bad : constant Ray_Matrix := (1.0, NaN, 0.0, 1.0);
      Id  : constant Ray_Matrix := (1.0, 0.0, 0.0, 1.0);
      procedure Fault (E : Error; Name : String);
      procedure Fault (E : Error; Name : String) is
      begin
         Assert (E.Kind = Invalid_Input and then E.Name = Name, Name);
      end Fault;
   begin
      Assert (M.Compose (S, F).Value = P, "compose order");
      Assert (M.System_Matrix ([F, S]).Value = P, "system order");
      Assert (M.System_Matrix ([1 .. 0 => S]).Value = Id, "empty");
      Fault (M.Thin_Lens (Zero).Failure, "focal_length");
      Assert (M.Thin_Lens (Min_Positive * Epsilon).Kind = No_Value, "tiny f");
      Assert (M.Curved_Mirror (Max).Kind = No_Value, "mirror overflow");
      Fault (M.System_Matrix ([Id, Bad]).Failure, "elements");
      Fault (M.Compose (Bad, S).Failure, "second");
      Fault (M.Trace_Ray (S, (NaN, 0.0)).Failure, "ray");
   end Rust_Tests;
   --  Given functions with no fixture, when called, then known values result.
   procedure Properties;
   procedure Properties is
      G : constant Ray_Matrix := M.Grin_Medium (0.5, 0.3).Value;
      Q : constant Ray_Matrix :=
        M.Matrix_Power ((1.0, 0.5, 0.0, 1.0), 3).Value;
      Y : constant Ray := M.Real_Refract (0.0, 1.0, 1.0, (0.5, 0.25)).Value;
      Z : constant Ray := M.Real_Transfer (2.0, (0.5, 0.25)).Value;
   begin
      Assert (abs (G.A * G.D - G.B * G.C - One) <= 8.0 * Epsilon, "grin det");
      Assert (M.Grin_Medium (0.5, 0.0).Value = (1.0, 0.5, 0.0, 1.0), "grin 0");
      Assert (M.Grin_Medium (1.0, -1.0).Failure.Name = "gradient", "grin <0");
      Assert (M.Matrix_Power (G, 0).Value = (1.0, 0.0, 0.0, 1.0), "power 0");
      Assert (Q = (1.0, 1.5, 0.0, 1.0), "power 3");
      Assert (abs (Y.Height - 0.5) <= 8.0 * Epsilon, "flat refract height");
      Assert (abs (Y.Slope - 0.25) <= 8.0 * Epsilon, "flat refract slope");
      Assert (Z = (1.0, 0.25), "transfer");
      Assert
        (M.Real_Refract (1.0, 1.0, 1.5, (2.0, 0.0)).Kind = No_Value, "miss");
      Assert
        (M.Matrix_Power ((Max, 0.0, 0.0, 1.0), 2).Kind = No_Value,
         "overflow");
   end Properties;
   procedure Check is
      Small : constant Boolean := Real'Machine_Mantissa < 30;
   begin
      Rust_Tests;
      Properties;
      if Small then
         Replay ("tests/fixtures/values_f32.tsv", 323);
      else
         Replay ("tests/fixtures/values.tsv", 329);
      end if;
   end Check;
end Matrix_Tests;
