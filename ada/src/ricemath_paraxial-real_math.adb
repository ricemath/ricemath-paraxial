with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Paraxial.Real_Math
  with SPARK_Mode => Off
is
   use Types;
   package Functions is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Value (V : Real) return Scalar_Results.Result
   is (if Is_Finite (V)
       then (True, No_Value, 0, 0, V)
       else
         Scalar_Results.Fail
           (None ("the result is not a finite value of the type")));
   function Value (V : Types.Waist) return Waist_Results.Result
   is (if Is_Finite (V.Radius) and then Is_Finite (V.Position)
       then (True, No_Value, 0, 0, V)
       else
         Waist_Results.Fail
           (None ("a field of the result is not a finite value of the type")));
   function Finite (M : Ray_Matrix) return Boolean
   is (Is_Finite (M.A)
       and then Is_Finite (M.B)
       and then Is_Finite (M.C)
       and then Is_Finite (M.D));
   function Check_Matrix (M : Ray_Matrix) return Error
   is (if Finite (M)
       then None ("")
       else Invalid ("m", "each element must be finite"));
   function Check
     (Name : String; V : Real; Positive : Boolean := True) return Error
   is (if not Is_Finite (V)
       then Invalid (Name, "must be finite")
       elsif Positive and then V <= Zero
       then Invalid (Name, "must be greater than 0")
       else None (""));
   function Check_Waist (W : Waist) return Error
   is (if not (Is_Finite (W.Radius) and then W.Radius > Zero)
       then Invalid ("waist", "the radius must be finite and greater than 0")
       elsif not Is_Finite (W.Position)
       then Invalid ("waist", "the position must be finite")
       else None (""));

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
