with Ada.Unchecked_Conversion;
with Interfaces;

package Ricemath_Paraxial
  with SPARK_Mode => On
is
   pragma Elaborate_Body;
   Version : constant String := "0.1.1";

   type Status_Kind is (Invalid_Input, No_Value);
   type Error
     (Kind                       : Status_Kind;
      Name_Length, Reason_Length : Natural)
   is record
      Reason : String (1 .. Reason_Length);
      case Kind is
         when Invalid_Input =>
            Name : String (1 .. Name_Length);

         when No_Value =>
            null;
      end case;
   end record;

   function Display (Fault : Error) return String
   is (case Fault.Kind is
         when Invalid_Input =>
           "invalid input " & Fault.Name & ": " & Fault.Reason,
         when No_Value      => "no value: " & Fault.Reason)
   with
     Pre =>
       (if Fault.Kind = Invalid_Input
        then
          Fault.Name_Length <= Natural'Last - 16
          and then Fault.Reason_Length <= Natural'Last - 16 - Fault.Name_Length
        else Fault.Reason_Length <= Natural'Last - 10);

   function Invalid (Name, Reason : String) return Error
   is ((Invalid_Input, Name'Length, Reason'Length, Reason, Name));
   function None (Reason : String) return Error
   is ((No_Value, 0, Reason'Length, Reason));
   --  An empty reason marks a successful validation. Keep the first fault.
   function "or" (Left, Right : Error) return Error
   is (if Left.Reason_Length > 0 then Left else Right);
   generic
      type Value_Type is private;
   package Result_Types is
      --  No defaults: returned errors use their actual string lengths.
      type Result
        (Success       : Boolean;
         Kind          : Status_Kind;
         Name_Length   : Natural;
         Reason_Length : Natural)
      is record
         case Success is
            when True =>
               Value : Value_Type;

            when False =>
               Failure : Error (Kind, Name_Length, Reason_Length);
         end case;
      end record;
      function Fail (E : Error) return Result
      is ((False, E.Kind, E.Name_Length, E.Reason_Length, E));
      function Ok (V : Value_Type) return Result
      is ((True, No_Value, 0, 0, V));
   end Result_Types;

   generic
      type Real is digits <>;
      --  IEEE floating arithmetic and bit conversions are outside SPARK.
   package Real_Types with SPARK_Mode => Off is
      Zero            : constant Real := 0.0;
      One             : constant Real := 1.0;
      Two             : constant Real := 2.0;
      Half            : constant Real := 0.5;
      Pi_64           : constant Long_Float := 3.141592653589793;
      Pi              : constant Real := Real (Pi_64);
      Epsilon         : constant Real := 2.0**(1 - Real'Machine_Mantissa);
      Max             : constant Real := Real'Last;
      Min_Positive    : constant Real := 2.0**(Real'Machine_Emin - 1);
      Mantissa_Digits : constant Positive := Real'Machine_Mantissa;

      function To_Single is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
      function To_Double is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
      function IEEE_Value
        (Single : Interfaces.Unsigned_32; Double : Interfaces.Unsigned_64)
         return Real
      is (if Real'Size = Float'Size
          then Real (To_Single (Single))
          else Real (To_Double (Double)));
      NaN          : constant Real :=
        IEEE_Value (16#7FC0_0000#, 16#7FF8_0000_0000_0000#);
      Infinity     : constant Real :=
        IEEE_Value (16#7F80_0000#, 16#7FF0_0000_0000_0000#);
      Neg_Infinity : constant Real :=
        IEEE_Value (16#FF80_0000#, 16#FFF0_0000_0000_0000#);
      function Is_NaN (Value : Real) return Boolean
      is (Value /= Value);
      function Is_Finite (Value : Real) return Boolean
      is (Value >= -Max and then Value <= Max);

      function From_F64 (Value : Long_Float) return Real
      is (Real (Value));
      function To_F64 (Value : Real) return Long_Float
      is (Long_Float (Value));
      function Absolute (Value : Real) return Real
      is (abs Value);
      function Minimum (Left, Right : Real) return Real
      is (if Left < Right then Left else Right);
      function Maximum (Left, Right : Real) return Real
      is (if Left > Right then Left else Right);

      type Ray_Matrix is record
         A, B, C, D : Real;
      end record;
      type Ray is record
         Height, Slope : Real;
      end record;
      type Complex is record
         Re, Im : Real;
      end record;
      type Waist is record
         Radius, Position : Real;
      end record;
      type Image is record
         Distance, Magnification : Real;
      end record;
      type Cardinal_Points is record
         Power                                       : Real;
         Front_Focal_Point, Back_Focal_Point         : Real;
         Front_Principal_Point, Back_Principal_Point : Real;
         Front_Nodal_Point, Back_Nodal_Point         : Real;
      end record;
      type Seidel_Sums is record
         Spherical, Coma, Astigmatism, Petzval, Distortion : Real;
      end record;
   end Real_Types;

   --  Instances use IEEE floating arithmetic outside SPARK.
   package Instances
     with SPARK_Mode => Off
   is
      package Single is new Real_Types (Float);
      package Double is new Real_Types (Long_Float);
   end Instances;
   package Single renames Instances.Single;
   package Double renames Instances.Double;
end Ricemath_Paraxial;
