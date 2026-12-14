with AUnit.Test_Fixtures;
with AUnit.Test_Suites;

--  AUnit tests exercise IEEE floating arithmetic outside SPARK.

package Check_Cases
  with SPARK_Mode => Off
is
   package Fixtures is
      type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   end Fixtures;

   function Suite return AUnit.Test_Suites.Access_Test_Suite;
end Check_Cases;
