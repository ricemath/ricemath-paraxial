package body Ricemath_Paraxial.Dual
  with SPARK_Mode => Off
is
   function Constant_Of (V : Real) return D
   is (V, [others => 0.0]);

   function Input (V : Real; I : Positive) return D is
      R : D := (V, [others => 0.0]);
   begin
      R.G (I) := 1.0;
      return R;
   end Input;

   function Scale (A : D; V, K : Real) return D;
   function Scale (A : D; V, K : Real) return D is
      R : D := (V, [others => 0.0]);
   begin
      for I in Grad'Range loop
         R.G (I) := K * A.G (I);
      end loop;
      return R;
   end Scale;

   function "+" (A, B : D) return D is
      R : D := (A.V + B.V, [others => 0.0]);
   begin
      for I in Grad'Range loop
         R.G (I) := A.G (I) + B.G (I);
      end loop;
      return R;
   end "+";

   function "-" (A, B : D) return D is
      R : D := (A.V - B.V, [others => 0.0]);
   begin
      for I in Grad'Range loop
         R.G (I) := A.G (I) - B.G (I);
      end loop;
      return R;
   end "-";

   function "-" (A : D) return D
   is (Scale (A, -A.V, -1.0));

   function "*" (A, B : D) return D is
      R : D := (A.V * B.V, [others => 0.0]);
   begin
      for I in Grad'Range loop
         R.G (I) := A.G (I) * B.V + A.V * B.G (I);
      end loop;
      return R;
   end "*";

   function "/" (A, B : D) return D is
      Q : constant Real := A.V / B.V;
      R : D := (Q, [others => 0.0]);
   begin
      for I in Grad'Range loop
         R.G (I) := (A.G (I) - Q * B.G (I)) / B.V;
      end loop;
      return R;
   end "/";

   function "*" (A : Real; B : D) return D
   is (Scale (B, A * B.V, A));

   function Sqrt (A : D) return D is
      S : constant Real := Math.Sqrt (A.V);
   begin
      return Scale (A, S, 0.5 / S);
   end Sqrt;

   function Abs_Of (A : D) return D
   is (if A.V < 0.0 then -A else A);

   function Atan2 (Y, X : D) return D is
      Den : constant Real := X.V * X.V + Y.V * Y.V;
      R   : D := (Math.Atan2 (Y.V, X.V), [others => 0.0]);
   begin
      for I in Grad'Range loop
         R.G (I) := (X.V * Y.G (I) - Y.V * X.G (I)) / Den;
      end loop;
      return R;
   end Atan2;

   function Sigma (A : D; Std : Grad) return Real is
      S : Real := 0.0;
   begin
      for I in Grad'Range loop
         S := S + (A.G (I) * Std (I)) * (A.G (I) * Std (I));
      end loop;
      return Math.Sqrt (S);
   end Sigma;
end Ricemath_Paraxial.Dual;
