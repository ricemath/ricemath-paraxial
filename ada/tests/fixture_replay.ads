with Fixture_Tables;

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
end Fixture_Replay;
