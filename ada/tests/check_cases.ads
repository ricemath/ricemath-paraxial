with AUnit.Test_Fixtures;
with AUnit.Test_Suites;

package Check_Cases is
   package Fixtures is
      type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   end Fixtures;

   function Suite return AUnit.Test_Suites.Access_Test_Suite;
end Check_Cases;
