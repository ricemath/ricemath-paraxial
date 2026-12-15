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
   --  No defaults: variable-size error text uses the secondary stack.
   type Outcome
     (Success                    : Boolean;
      Kind                       : Ricemath_Paraxial.Status_Kind;
      Name_Length, Reason_Length : Natural)
   is record
      case Success is
         when True =>
            Value : Long_Float;

         when False =>
            Failure :
              Ricemath_Paraxial.Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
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
