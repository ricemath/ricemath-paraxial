with Ada.Characters.Handling;
with Ada.Text_IO;
with Ricemath_Paraxial;

--  Test I/O and IEEE number parsing are outside SPARK.

package body Fixture_Tables
  with SPARK_Mode => Off
is
   function Split (Text : String; Separator : Character) return Fields.Vector;
   procedure Add_Line (Data : in out Table; Text : String; Line : Positive);
   procedure Check_Header (Data : Table);

   function Split (Text : String; Separator : Character) return Fields.Vector
   is
      Result : Fields.Vector;
      First  : Positive := Text'First;
   begin
      for Index in Text'Range loop
         if Text (Index) = Separator then
            Result.Append (Text (First .. Index - 1));
            First := Index + 1;
         end if;
      end loop;
      Result.Append (Text (First .. Text'Last));
      return Result;
   end Split;

   procedure Add_Line (Data : in out Table; Text : String; Line : Positive) is
      use type Ada.Containers.Count_Type;
      Line_Text : constant String :=
        (if Text'Length > 0 and then Text (Text'Last) = ASCII.CR
         then Text (Text'First .. Text'Last - 1)
         else Text);
   begin
      if Text'Length > 0 and then Text (Text'First) = '#' then
         return;
      end if;
      declare
         Parts : constant Fields.Vector := Split (Line_Text, ASCII.HT);
      begin
         if Data.Columns.Is_Empty then
            Data.Columns := Parts;
         elsif Parts.Length /= Data.Columns.Length then
            raise Fixture_Error
              with
                "fixture line"
                & Line'Image
                & ": field count differs from header";
         else
            Data.Rows.Append (Parts);
         end if;
      end;
   end Add_Line;

   procedure Check_Header (Data : Table) is
   begin
      if Data.Columns.Is_Empty then
         raise Fixture_Error with "fixture has no header";
      end if;
   end Check_Header;

   function Parse (Text : String) return Table is
      Result : Table;
      First  : Positive := Text'First;
      Line   : Positive := 1;
   begin
      for Index in Text'Range loop
         if Text (Index) = ASCII.LF then
            Add_Line (Result, Text (First .. Index - 1), Line);
            First := Index + 1;
            Line := Line + 1;
         end if;
      end loop;
      if First <= Text'Last then
         Add_Line (Result, Text (First .. Text'Last), Line);
      end if;
      Check_Header (Result);
      return Result;
   end Parse;

   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Line   : Positive := 1;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Add_Line (Result, Ada.Text_IO.Get_Line (File), Line);
         Line := Line + 1;
      end loop;
      Ada.Text_IO.Close (File);
      Check_Header (Result);
      return Result;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;

   function Cell (Data : Table; Row : Positive; Column : String) return String
   is
   begin
      for Index in Data.Columns.First_Index .. Data.Columns.Last_Index loop
         if Data.Columns (Index) = Column then
            return Data.Rows.Element (Row).Element (Index);
         end if;
      end loop;
      raise Fixture_Error with "missing column " & Column;
   end Cell;

   function Number (Text : String) return Long_Float is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Text);
      package Values renames Ricemath_Paraxial.Double;
   begin
      if Lower = "nan" then
         return Values.NaN;
      elsif Lower = "inf" or Lower = "+inf" then
         return Values.Infinity;
      elsif Lower = "-inf" then
         return Values.Neg_Infinity;
      end if;
      return Long_Float'Value (Text);
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number " & Text;
   end Number;

   function Optional (Text : String) return Optional_Number
   is (if Text = "-" then (Present => False) else (True, Number (Text)));

   function Numbers (Text : String) return Number_Array is
      Parts : constant Fields.Vector := Split (Text, ';');
   begin
      if Text = "-" then
         return [1 .. 0 => 0.0];
      end if;
      return Result : Number_Array (1 .. Natural (Parts.Length)) do
         for Index in Result'Range loop
            Result (Index) := Number (Parts (Index));
         end loop;
      end return;
   end Numbers;
end Fixture_Tables;
