with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Paraxial
  with SPARK_Mode => Off
is
   package body Real_Types is
      package Functions is new Ada.Numerics.Generic_Elementary_Functions (Real);

      function Sqrt (Value : Real) return Real is
      begin
         if Is_NaN (Value) or else Value < Zero then
            return NaN;
         end if;
         return Functions.Sqrt (Value);
      end Sqrt;

      function Atan2 (Y, X : Real) return Real is
         Y_Negative : constant Boolean := Y < Zero or else 1.0 / Y < Zero;
      begin
         if Is_NaN (Y) or else Is_NaN (X) then
            return NaN;
         end if;
         if Y = Zero and then X = Zero then
            --  Ada has no value for (0, 0); IEEE gives 0 or pi, with the sign of Y.
            declare
               Base : constant Real := (if 1.0 / X < Zero then Pi else Zero);
            begin
               return (if Y_Negative then -Base else Base);
            end;
         end if;
         if Y = Zero then
            --  Ada returns +pi for a negative X; IEEE keeps the sign of Y.
            declare
               Base : constant Real := (if X < Zero then Pi else Zero);
            begin
               return (if Y_Negative then -Base else Base);
            end;
         end if;
         return Functions.Arctan (Y, X);
      end Atan2;

      function Hypot (X, Y : Real) return Real is
         AX    : constant Real := Absolute (X);
         AY    : constant Real := Absolute (Y);
         Large : Real;
         Small : Real;
         Ratio : Real;
      begin
         if AX > Max or else AY > Max then
            return Infinity;
         end if;
         if Is_NaN (AX) or else Is_NaN (AY) then
            return NaN;
         end if;
         Large := Maximum (AX, AY);
         Small := Minimum (AX, AY);
         if Large = Zero then
            return Zero;
         end if;
         Ratio := Small / Large;
         return Large * Functions.Sqrt (One + Ratio * Ratio);
      end Hypot;
   end Real_Types;
end Ricemath_Paraxial;
