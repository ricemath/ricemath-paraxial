with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Paraxial.Real_Math
  with SPARK_Mode => Off
is
   use Types;
   package Functions is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Sqrt (Value : Real) return Real is
   begin
      if Is_NaN (Value) or else Value < Zero then
         return NaN;
      end if;
      return Functions.Sqrt (Value);
   end Sqrt;

   function Atan2 (Y, X : Real) return Real is
      Negative : Boolean;
      Base     : Real;
   begin
      if Is_NaN (Y) or else Is_NaN (X) then
         return NaN;
      end if;
      if Y /= Zero then
         return Functions.Arctan (Y, X);
      end if;
      --  Ada has no value for (0, 0) and no sign for Y = 0: IEEE gives
      --  0 or pi, with the sign of Y.
      Negative := One / Y < Zero;
      Base :=
        (if X < Zero or else (X = Zero and then One / X < Zero)
         then Pi
         else Zero);
      return (if Negative then -Base else Base);
   end Atan2;

   function Hypot (X, Y : Real) return Real is
      AX    : constant Real := Absolute (X);
      AY    : constant Real := Absolute (Y);
      Large : Real;
      Ratio : Real;
   begin
      if AX > Max or else AY > Max then
         return Infinity;
      end if;
      if Is_NaN (AX) or else Is_NaN (AY) then
         return NaN;
      end if;
      Large := Maximum (AX, AY);
      if Large = Zero then
         return Zero;
      end if;
      Ratio := Minimum (AX, AY) / Large;
      return Large * Functions.Sqrt (One + Ratio * Ratio);
   end Hypot;
end Ricemath_Paraxial.Real_Math;
