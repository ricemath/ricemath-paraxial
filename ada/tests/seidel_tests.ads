generic
   --  Floating arithmetic is outside SPARK.
   type Real is digits <>;
package Seidel_Tests with SPARK_Mode => Off is
   procedure Check;
end Seidel_Tests;
