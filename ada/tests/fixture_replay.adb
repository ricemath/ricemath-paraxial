--  Replay comparisons use IEEE arithmetic outside SPARK.

package body Fixture_Replay
  with SPARK_Mode => Off
is
   procedure Check_Value
     (Got              : Real;
      Oracle, Scale, K : Long_Float;
      Mirror           : Fixture_Tables.Optional_Number)
   is
      Epsilon : constant Long_Float := 2.0**(1 - Real'Machine_Mantissa);
      Unit    : constant Long_Float := Epsilon * Scale;
      Bound   : constant Long_Float := K * Unit;
      Y       : constant Long_Float := Long_Float (Got);
   begin
      if not (abs (Y - Oracle) <= Bound) then
         raise Fixture_Tables.Fixture_Error with "route O: outside bound";
      end if;
      if Mirror.Present
        and then not (abs (Y - Mirror.Value)
                      <= Bound + abs (Mirror.Value - Oracle))
      then
         raise Fixture_Tables.Fixture_Error with "route X: outside bound";
      end if;
   end Check_Value;
end Fixture_Replay;
