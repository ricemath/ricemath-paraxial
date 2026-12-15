generic
   --  Floating arithmetic is outside SPARK.
   type Real is digits <>;
package Lens_Tests with SPARK_Mode => Off is
   procedure Check;
end Lens_Tests;
