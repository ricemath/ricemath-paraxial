with Ada.Unchecked_Conversion;

package body Ricemath_Paraxial with SPARK_Mode => On is
   function Display (Fault : Error) return String is
   begin
      case Fault.Kind is
         when Invalid_Input =>
            return "invalid input " & Fault.Name & ": " & Fault.Reason;
         when No_Value =>
            return "no value: " & Fault.Reason;
      end case;
   end Display;

   --  IEEE floating arithmetic and bit conversions are outside SPARK.
   package body Real_Types with SPARK_Mode => Off is
      function IEEE_Value
        (Single : Interfaces.Unsigned_32; Double : Interfaces.Unsigned_64)
         return Real
      is
         function To_Single is new Ada.Unchecked_Conversion
           (Interfaces.Unsigned_32, Float);
         function To_Double is new Ada.Unchecked_Conversion
           (Interfaces.Unsigned_64, Long_Float);
      begin
         if Real'Size = Float'Size then
            return Real (To_Single (Single));
         else
            return Real (To_Double (Double));
         end if;
      end IEEE_Value;

      function Is_NaN (Value : Real) return Boolean is
        (Value /= Value);

      function Is_Finite (Value : Real) return Boolean is
        (Value >= -Max and then Value <= Max);
   end Real_Types;
end Ricemath_Paraxial;
