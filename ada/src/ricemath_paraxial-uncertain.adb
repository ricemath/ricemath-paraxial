package body Ricemath_Paraxial.Uncertain
  with SPARK_Mode => Off
is
   use Types, Math;

   function Image (N : Note_Value) return String
   is (case N.Kind is
         when Clear       => "",
         when Near_Limit  => "near_limit: " & N.Text (1 .. N.Length),
         when Unavailable => "unavailable: " & N.Text (1 .. N.Length));

   function Make_Note (Kind : Note_Kind; Text : String) return Note_Value;
   function Name_At (Names : String; Index : Positive) return String;

   function Make_Note (Kind : Note_Kind; Text : String) return Note_Value is
      L : constant Natural := Natural'Min (Text'Length, Note_Capacity);
   begin
      return
        (Kind,
         L,
         Text (Text'First .. Text'First + L - 1)
         & [1 .. Note_Capacity - L => ' ']);
   end Make_Note;

   function Value (O : Output) return Real is
   begin
      if O.Note.Kind = Unavailable then
         raise Uncertain_Error
           with "no value: " & O.Note.Text (1 .. O.Note.Length);
      end if;
      return O.Nominal;
   end Value;

   procedure Raise_Error (E : Error) is
   begin
      raise Uncertain_Error with Display (E);
   end Raise_Error;

   --  The Index-th name of a comma list.
   function Name_At (Names : String; Index : Positive) return String is
      First : Natural := Names'First;
      Count : Positive := 1;
   begin
      for P in Names'Range loop
         if Names (P) = ',' then
            if Count = Index then
               return Names (First .. P - 1);
            end if;
            Count := Count + 1;
            First := P + 1;
         end if;
      end loop;
      return (if Count = Index then Names (First .. Names'Last) else "input");
   end Name_At;

   procedure Check_Inputs
     (Inputs : Measured_Array; Names : String; Corr : Correlation) is
   begin
      for I in Inputs'Range loop
         declare
            S : constant Real := Inputs (I).Std_Dev;
         begin
            if Is_NaN (S) or else not Is_Finite (S) or else S < Zero then
               Raise_Error
                 (Invalid
                    ("std_dev",
                     "of "
                     & Name_At (Names, I - Inputs'First + 1)
                     & " must be finite and not negative"));
            end if;
         end;
      end loop;
      if Corr'Length (1) = 0 and then Corr'Length (2) = 0 then
         return;
      end if;
      if Corr'Length (1) /= Inputs'Length
        or else Corr'Length (2) /= Inputs'Length
      then
         Raise_Error
           (Invalid ("correlation", "must be square, one row per input"));
      end if;
      for I in 1 .. Inputs'Length loop
         for J in 1 .. Inputs'Length loop
            declare
               R : constant Real :=
                 Corr (Corr'First (1) + I - 1, Corr'First (2) + J - 1);
               T : constant Real :=
                 Corr (Corr'First (1) + J - 1, Corr'First (2) + I - 1);
            begin
               if Is_NaN (R)
                 or else abs R > One
                 or else R /= T
                 or else (I = J and then R /= One)
               then
                  Raise_Error
                    (Invalid
                       ("correlation",
                        "must be symmetric, with 1 on the diagonal and "
                        & "entries in [-1, 1]"));
               end if;
            end;
         end loop;
      end loop;
   end Check_Inputs;

   function Limit_Note
     (Inputs : Measured_Array; Names : String; Mask : String) return Note_Value
   is
   begin
      for I in Inputs'Range loop
         if Mask (Mask'First + I - Inputs'First) = 'p'
           and then Inputs (I).Value - Two * Inputs (I).Std_Dev <= Zero
         then
            return
              Make_Note (Near_Limit, Name_At (Names, I - Inputs'First + 1));
         end if;
      end loop;
      return (others => <>);
   end Limit_Note;

   procedure Check_Pole (Pole : Measured; Name : String) is
   begin
      if abs Pole.Value <= Two * Pole.Std_Dev then
         Raise_Error
           (None
              (Name
               & " is within 2 std_dev of its excluded pole 0; "
               & "the only output is unavailable"));
      end if;
   end Check_Pole;

   function Difference
     (Inputs : Measured_Array; Corr : Correlation; I, J : Positive)
      return Measured
   is
      A : constant Measured := Inputs (Inputs'First + I - 1);
      B : constant Measured := Inputs (Inputs'First + J - 1);
      R : constant Real :=
        (if Corr'Length (1) = 0
         then Zero
         else Corr (Corr'First (1) + I - 1, Corr'First (2) + J - 1));
      V : constant Real :=
        A.Std_Dev
        * A.Std_Dev
        + B.Std_Dev * B.Std_Dev
        - Two * R * A.Std_Dev * B.Std_Dev;
   begin
      return (A.Value - B.Value, Math.Sqrt (Maximum (V, Zero)));
   end Difference;

   function Near_Limit_Note (Name : String) return Note_Value
   is (Make_Note (Near_Limit, Name));

   function Unavailable_Output (Count : Natural; Reason : String) return Output
   is
   begin
      return
        (Count,
         Zero,
         Zero,
         [1 .. Count => Zero],
         Make_Note (Unavailable, Reason));
   end Unavailable_Output;

   function Make
     (Nominal : Real;
      Grad    : Real_Array;
      Inputs  : Measured_Array;
      Corr    : Correlation;
      Note    : Note_Value) return Output
   is
      N           : constant Natural := Grad'Length;
      Variance    : Real := Zero;
      Independent : constant Boolean := Corr'Length (1) = 0;
   begin
      for I in 1 .. N loop
         for J in 1 .. N loop
            declare
               Rij : constant Real :=
                 (if Independent
                  then (if I = J then One else Zero)
                  else Corr (Corr'First (1) + I - 1, Corr'First (2) + J - 1));
               GI  : constant Real := Grad (Grad'First + I - 1);
               GJ  : constant Real := Grad (Grad'First + J - 1);
            begin
               if Rij /= Zero then
                  Variance :=
                    Variance
                    + GI
                      * GJ
                      * Inputs (Inputs'First + I - 1).Std_Dev
                      * Inputs (Inputs'First + J - 1).Std_Dev
                      * Rij;
               end if;
            end;
         end loop;
      end loop;
      if not Is_Finite (Variance) then
         Raise_Error (None ("the std_dev is not a finite value of the type"));
      end if;
      return (N, Nominal, Math.Sqrt (Maximum (Variance, Zero)), Grad, Note);
   end Make;

   function Field
     (Nominal : Real;
      Grad    : Real_Array;
      Inputs  : Measured_Array;
      Corr    : Correlation;
      Note    : Note_Value) return Output is
   begin
      for I in Grad'Range loop
         if Inputs (Inputs'First + I - Grad'First).Std_Dev > Zero
           and then not Is_Finite (Grad (I))
         then
            return
              Unavailable_Output
                (Grad'Length, "the derivative is not finite");
         end if;
      end loop;
      return Make (Nominal, Grad, Inputs, Corr, Note);
   end Field;

   procedure Check_Any (All_Unavailable : Boolean; Last : Output) is
   begin
      if All_Unavailable then
         raise Uncertain_Error
           with "no value: " & Last.Note.Text (1 .. Last.Note.Length);
      end if;
   end Check_Any;

   function Make_Matrix
     (M      : Ray_Matrix;
      GA     : Real_Array;
      GB     : Real_Array;
      GC     : Real_Array;
      GD     : Real_Array;
      Inputs : Measured_Array;
      Corr   : Correlation;
      Note   : Note_Value) return Matrix_Output is
   begin
      return
        (Inputs'Length,
         Make (M.A, GA, Inputs, Corr, Note),
         Make (M.B, GB, Inputs, Corr, Note),
         Make (M.C, GC, Inputs, Corr, Note),
         Make (M.D, GD, Inputs, Corr, Note));
   end Make_Matrix;
end Ricemath_Paraxial.Uncertain;
