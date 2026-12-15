with Ada.Characters.Handling;
with Ada.Text_IO;
with Ada.Strings.Unbounded;
with Ricemath_Paraxial;

--  Test I/O and IEEE number parsing are outside SPARK.

package body Fixture_Tables
  with SPARK_Mode => Off
is
   function Split (Text : String; Separator : Character) return Fields.Vector;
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

   function Parse
     (Text : String; Separator : Character := ASCII.HT) return Table
   is
      use type Ada.Containers.Count_Type;
      Result : Table;
      Lines  : constant Fields.Vector := Split (Text, ASCII.LF);
   begin
      for Index in Lines.First_Index .. Lines.Last_Index loop
         declare
            Line    : constant String := Lines (Index);
            Trimmed : constant String :=
              (if Line'Length > 0 and then Line (Line'Last) = ASCII.CR
               then Line (Line'First .. Line'Last - 1)
               else Line);
         begin
            if not (Line'Length > 0 and then Line (Line'First) = '#')
              and then (Index < Lines.Last_Index or else Line /= "")
            then
               declare
                  Parts : constant Fields.Vector := Split (Trimmed, Separator);
               begin
                  if Result.Columns.Is_Empty then
                     Result.Columns := Parts;
                  elsif Parts.Length /= Result.Columns.Length then
                     raise Fixture_Error
                       with "fixture line" & Index'Image & ": bad field count";
                  else
                     Result.Rows.Append (Parts);
                  end if;
               end;
            end if;
         end;
      end loop;
      if Result.Columns.Is_Empty then
         raise Fixture_Error with "fixture has no header";
      end if;
      return Result;
   end Parse;

   function Read (Path : String) return Table is
      File : Ada.Text_IO.File_Type;
      use Ada.Strings.Unbounded;
      Text : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File) & ASCII.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return Parse (To_String (Text));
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
      return [for Part of Parts => Number (Part)];
   end Numbers;
end Fixture_Tables;
