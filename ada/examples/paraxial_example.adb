with Ada.Characters.Latin_1;
with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ricemath_Paraxial; use Ricemath_Paraxial;
with Ricemath_Paraxial.Beam;
with Ricemath_Paraxial.Gaussian;
with Ricemath_Paraxial.Lens;
with Ricemath_Paraxial.Matrix;
with Ricemath_Paraxial.Modes;

package body Paraxial_Example
  with SPARK_Mode => Off
is
   package T renames Double;
   package Lens is new Ricemath_Paraxial.Lens (Long_Float, T);
   package Gauss is new Ricemath_Paraxial.Gaussian (Long_Float, T);
   package Beam is new Ricemath_Paraxial.Beam (Long_Float, T);
   package Matrix is new Ricemath_Paraxial.Matrix (Long_Float, T);
   package Modes is new Ricemath_Paraxial.Modes (Long_Float, T);

   function Num (Item : Long_Float) return String;
   function Num (Item : Long_Float) return String is
      Text : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Text, Item, Aft => 4, Exp => 0);
      return Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both);
   end Num;

   function Report return String is
      LF      : constant Character := Ada.Characters.Latin_1.LF;
      Image   : constant Lens.Image_Results.Result :=
        Lens.Thin_Lens_Image (0.1, 0.2);
      Range_Z : constant Gauss.Scalar_Results.Result :=
        Gauss.Rayleigh_Range (0.001, 0.000_001, 1.0);
      Mirror  : constant Matrix.Matrix_Results.Result :=
        Matrix.Thin_Lens (-0.1);
      Q       : constant Beam.Complex_Results.Result :=
        Beam.Transform_Q ((1.0, 0.0, -10.0, 1.0), (0.0, 1.0));
      Mode    : constant Modes.Complex_Results.Result :=
        Modes.Hermite_Gauss_Amplitude
          (1, 0, 0.0005, 0.0, 0.0, 0.001, 0.000_001, 1.0);
      Bad     : constant Matrix.Matrix_Results.Result :=
        Matrix.Propagation (T.NaN);
      Text    : constant String :=
        "image distance: "
        & Num (Image.Value.Distance)
        & LF
        & "magnification: "
        & Num (Image.Value.Magnification)
        & LF
        & "rayleigh range: "
        & Num (Range_Z.Value)
        & LF
        & "thin lens C: "
        & Num (Mirror.Value.C)
        & LF
        & "q: "
        & Num (Q.Value.Re)
        & " "
        & Num (Q.Value.Im)
        & LF
        & "mode field: "
        & Num (Mode.Value.Re)
        & " "
        & Num (Mode.Value.Im)
        & LF;
   begin
      if Bad.Success then
         return Text & "no error" & LF;
      end if;
      return Text & "error: " & Display (Bad.Failure) & LF;
   end Report;
end Paraxial_Example;
