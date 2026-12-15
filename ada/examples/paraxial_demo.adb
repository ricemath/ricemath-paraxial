with Ada.Text_IO;
with Paraxial_Example;

procedure Paraxial_Demo with SPARK_Mode => Off is
begin
   Ada.Text_IO.Put (Paraxial_Example.Report);
end Paraxial_Demo;
