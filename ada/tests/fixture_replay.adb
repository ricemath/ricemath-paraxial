with Ada.Exceptions;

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
   function Replay (Data : Fixture_Tables.Table; Name : String) return Report
   is
      use Fixture_Tables;
      use Ricemath_Paraxial;
      Summary : Report;
      procedure Compare is new Check_Value (Real);
      function Matches (Got : Outcome; Want : String) return Boolean
      is (not Got.Success
          and then (if Want = "NoValue"
                    then Got.Failure.Kind = No_Value
                    else
                      Got.Failure.Kind = Invalid_Input
                      and then Want = "InvalidInput:" & Got.Failure.Name));
   begin
      for Index in 1 .. Natural (Data.Rows.Length) loop
         if Cell (Data, Index, "function") = Name then
            Summary.Rows := Summary.Rows + 1;
            declare
               function Field (Column : String) return String
               is (Cell (Data, Index, Column));
               Got    : constant Outcome :=
                 Evaluate (Field ("variant"), Numbers (Field ("args")));
               Want   : constant String := Field ("error");
               Mirror : constant Optional_Number := Optional (Field ("x"));
            begin
               if Want /= "-" then
                  Summary.Error_Rows := Summary.Error_Rows + 1;
                  if not Matches (Got, Want) then
                     raise Fixture_Error with "unexpected error result";
                  end if;
               elsif not Got.Success then
                  raise Fixture_Error with "unexpected failure";
               else
                  Compare
                    (Real (Got.Value),
                     Number (Field ("o")),
                     Number (Field ("scale")),
                     Number (Field ("k")),
                     Mirror);
                  if Mirror.Present then
                     Summary.X_Rows := Summary.X_Rows + 1;
                  end if;
               end if;
            exception
               when Fault : Fixture_Error =>
                  raise Fixture_Error
                    with
                      Name
                      & " row"
                      & Index'Image
                      & ": "
                      & Ada.Exceptions.Exception_Message (Fault);
            end;
         end if;
      end loop;
      if Summary.Rows = 0 then
         raise Fixture_Error with "no rows of " & Name;
      end if;
      return Summary;
   end Replay;
end Fixture_Replay;
