generic
   --  Floating arithmetic is outside SPARK.
   type Real is digits <>;
package Matrix_Tests with SPARK_Mode => Off is
   procedure Check;
end Matrix_Tests;
