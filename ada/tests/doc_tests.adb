with Ada.Containers;
with Ada.Containers.Indefinite_Vectors;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Paraxial_Example;
--  Tests read files and use text I/O outside SPARK.

package body Doc_Tests
  with SPARK_Mode => Off
is
   use type Ada.Containers.Count_Type;
   package Lines is new Ada.Containers.Indefinite_Vectors (Positive, String);
   Page : constant String := "docs/ada.md";

   function Read (Path : String) return Lines.Vector;
   function Read (Path : String) return Lines.Vector is
      File   : Ada.Text_IO.File_Type;
      Result : Lines.Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read;

   --  The lines of the fenced block that follows the marker line.
   function Block (Doc : Lines.Vector; Marker : String) return Lines.Vector;
   function Block (Doc : Lines.Vector; Marker : String) return Lines.Vector is
      Result : Lines.Vector;
      Inside : Boolean := False;
      Found  : Boolean := False;
   begin
      for Line of Doc loop
         if Inside then
            exit when Line = "```";
            Result.Append (Line);
         elsif Found
           and then Line'Length >= 3
           and then Line (Line'First .. Line'First + 2) = "```"
         then
            Inside := True;
         elsif Line = Marker then
            Found := True;
         end if;
      end loop;
      Assert (Found, "the page has no marker " & Marker);
      return Result;
   end Block;

   --  Given two line lists, when they differ, then name the first line.
   procedure Same (What : String; Want, Got : Lines.Vector);
   procedure Same (What : String; Want, Got : Lines.Vector) is
   begin
      for N in 1 .. Natural'Min (Natural (Want.Length), Natural (Got.Length))
      loop
         Assert
           (Want (N) = Got (N),
            What
            & " line"
            & N'Image
            & ": page has '"
            & Want (N)
            & "' but the program has '"
            & Got (N)
            & "'");
      end loop;
      Assert (Want.Length = Got.Length, What & ": the line counts differ");
   end Same;

   function Split (Text : String) return Lines.Vector;
   function Split (Text : String) return Lines.Vector is
      Result : Lines.Vector;
      First  : Positive := Text'First;
   begin
      for N in Text'Range loop
         if Text (N) = ASCII.LF then
            Result.Append (Text (First .. N - 1));
            First := N + 1;
         end if;
      end loop;
      return Result;
   end Split;

   Packages : constant array (1 .. 6) of String (1 .. 8) :=
     ["beam    ", "cardinal", "gaussian", "lens    ", "matrix  ", "seidel  "];

   --  Given each public function of the six packages, when the page is
   --  read, then the page has a section with its name.
   procedure Check_Functions (Doc : Lines.Vector);
   procedure Check_Functions (Doc : Lines.Vector) is
      Count : Natural := 0;
   begin
      for Pkg of Packages loop
         for Line of
           Read
             ("ada/src/ricemath_paraxial-"
              & Ada.Strings.Fixed.Trim (Pkg, Ada.Strings.Both)
              & ".ads")
         loop
            if Line'Length > 12
              and then Line (Line'First .. Line'First + 11) = "   function "
            then
               declare
                  Rest : constant String :=
                    Line (Line'First + 12 .. Line'Last);
                  Stop : constant Natural :=
                    Ada.Strings.Fixed.Index (Rest, " ");
                  Name : constant String :=
                    (if Stop = 0 then Rest else Rest (Rest'First .. Stop - 1));
               begin
                  Count := Count + 1;
                  Assert
                    (Doc.Contains ("### " & Name),
                     "docs/ada.md has no section for " & Name);
               end;
            end if;
         end loop;
      end loop;
      Assert (Count = 54, "expected 54 public functions, found" & Count'Image);
   end Check_Functions;

   procedure Check is
      Doc  : constant Lines.Vector := Read (Page);
      Code : constant Lines.Vector :=
        Block (Doc, "<!-- source of ada/examples/paraxial_example.adb -->");
      Text : constant Lines.Vector :=
        Block
          (Doc,
           "<!-- expected output of ada/examples/paraxial_example.adb -->");
   begin
      Assert
        (Ada.Directories.Exists ("ada/examples/paraxial_example.adb"),
         "the example file is missing");
      Same ("example code", Code, Read ("ada/examples/paraxial_example.adb"));
      Same ("example output", Text, Split (Paraxial_Example.Report));
      Check_Functions (Doc);
   end Check;
end Doc_Tests;
