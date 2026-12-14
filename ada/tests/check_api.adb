with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with Check_Cases;

procedure Check_API with SPARK_Mode => On is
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
