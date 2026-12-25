with Ricemath_Paraxial.Real_Math;

generic
   --  IEEE floating arithmetic is outside SPARK.
   type Real is digits <>;
   with package Types is new Real_Types (Real);
package Ricemath_Paraxial.Uncertain with SPARK_Mode => Off is
   package Math is new Real_Math (Real, Types);
   --  Raised by an uncertain call that has no result, and by Value of an
   --  unavailable output. The message is the Display text of the plain error.
   Uncertain_Error : exception;

   --  One measured input: nominal value and standard deviation (>= 0).
   type Measured is record
      Value, Std_Dev : Real;
   end record;
   type Measured_Array is array (Positive range <>) of Measured;
   type Measured_Matrix is record
      A, B, C, D : Measured;
   end record;
   type Real_Array is array (Positive range <>) of Real;
   --  Square matrix of correlations in input order. The empty value means
   --  independent inputs (the identity).
   type Correlation is array (Positive range <>, Positive range <>) of Real;
   No_Correlation : constant Correlation (1 .. 0, 1 .. 0) :=
     [others => [others => 0.0]];

   type Note_Kind is (Clear, Near_Limit, Unavailable);
   Note_Capacity : constant := 96;
   type Note_Value is record
      Kind   : Note_Kind := Clear;
      Length : Natural range 0 .. Note_Capacity := 0;
      Text   : String (1 .. Note_Capacity) := [others => ' '];
   end record;
   --  "" for Clear, "near_limit: <input>" or "unavailable: <reason>".
   function Image (N : Note_Value) return String;

   type Output (Count : Natural) is record
      Nominal, Std_Dev : Real;
      Gradient         : Real_Array (1 .. Count);
      Note             : Note_Value;
   end record;
   --  The nominal value; raises Uncertain_Error if unavailable.
   function Value (O : Output) return Real;

   type Matrix_Output (Count : Natural) is record
      A, B, C, D : Output (Count);
   end record;

   --  The checks of the inputs: std_dev finite and >= 0, shape and range of
   --  the correlation matrix. Names is a comma list, one name per input.
   procedure Check_Inputs
     (Inputs : Measured_Array; Names : String; Corr : Correlation);
   --  Raises Uncertain_Error with the plain error text.
   procedure Raise_Error (E : Error)
   with No_Return;
   --  Input i of the mask 'p' must be > 0: gives near_limit when
   --  value - 2 std_dev <= 0 (first such input).
   function Limit_Note
     (Inputs : Measured_Array; Names : String; Mask : String)
      return Note_Value;
   --  Raises when |Pole_Value| <= 2 Std_Dev: the output has no value there.
   procedure Check_Pole (Pole : Measured; Name : String);
   --  The difference Inputs(I) - Inputs(J) as a Measured, with the standard
   --  deviation of the pole combination under Corr (for Check_Pole).
   function Difference
     (Inputs : Measured_Array; Corr : Correlation; I, J : Positive)
      return Measured;
   --  The note "near_limit: <Name>".
   function Near_Limit_Note (Name : String) return Note_Value;
   --  An output with no value (Note Unavailable, Reason), zero gradient.
   function Unavailable_Output
     (Count : Natural; Reason : String) return Output;
   --  Like Make, but an output whose gradient is not finite for an input with
   --  std_dev > 0 is unavailable (Note Unavailable, zero gradient).
   function Field
     (Nominal : Real;
      Grad    : Real_Array;
      Inputs  : Measured_Array;
      Corr    : Correlation;
      Note    : Note_Value) return Output;
   --  Raises Uncertain_Error with the reason of Last when All_Unavailable.
   procedure Check_Any (All_Unavailable : Boolean; Last : Output);
   function Make
     (Nominal : Real;
      Grad    : Real_Array;
      Inputs  : Measured_Array;
      Corr    : Correlation;
      Note    : Note_Value) return Output;
   function Make_Matrix
     (M      : Types.Ray_Matrix;
      GA     : Real_Array;
      GB     : Real_Array;
      GC     : Real_Array;
      GD     : Real_Array;
      Inputs : Measured_Array;
      Corr   : Correlation;
      Note   : Note_Value) return Matrix_Output;
end Ricemath_Paraxial.Uncertain;
