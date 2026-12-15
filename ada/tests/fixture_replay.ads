with Fixture_Tables;
with Ricemath_Paraxial;

--  Replay comparisons use IEEE arithmetic outside SPARK.

package Fixture_Replay
  with SPARK_Mode => Off
is
   generic
      type Real is digits <>;
   procedure Check_Value
     (Got              : Real;
      Oracle, Scale, K : Long_Float;
      Mirror           : Fixture_Tables.Optional_Number);
   package Results is new Ricemath_Paraxial.Result_Types (Long_Float);
   --  Omit defaults so error strings do not reserve their maximum stack size.
   type Outcome
     (Success                    : Boolean;
      Kind                       : Ricemath_Paraxial.Status_Kind;
      Name_Length, Reason_Length : Natural)
   is new Results.Result (Success, Kind, Name_Length, Reason_Length);
   type Report is record
      Rows, Error_Rows, X_Rows : Natural := 0;
   end record;
   generic
      type Real is digits <>;
      with
        function Evaluate
          (Variant : String; Args : Fixture_Tables.Number_Array)
           return Outcome;
   function Replay (Data : Fixture_Tables.Table; Name : String) return Report;
end Fixture_Replay;
