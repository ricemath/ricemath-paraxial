with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;

--  Test I/O and IEEE number parsing are outside SPARK.

package Fixture_Tables
  with SPARK_Mode => Off
is
   package Fields is new Ada.Containers.Indefinite_Vectors (Positive, String);
   package Records is new
     Ada.Containers.Vectors (Positive, Fields.Vector, Fields."=");
   type Table is record
      Columns : Fields.Vector;
      Rows    : Records.Vector;
   end record;
   Fixture_Error : exception;
   function Parse
     (Text : String; Separator : Character := ASCII.HT) return Table;
   function Read (Path : String) return Table;
   function Cell (Data : Table; Row : Positive; Column : String) return String;
   function Number (Text : String) return Long_Float;
   type Optional_Number (Present : Boolean := False) is record
      case Present is
         when True =>
            Value : Long_Float;

         when False =>
            null;
      end case;
   end record;
   function Optional (Text : String) return Optional_Number;
   type Number_Array is array (Positive range <>) of Long_Float;
   function Numbers (Text : String) return Number_Array;
end Fixture_Tables;
