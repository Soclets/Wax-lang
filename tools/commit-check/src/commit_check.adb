--  The checker's working code. Every loop carries loop invariants, facts gnatprove checks hold each time round the
--  loop, which tie the loop to the contract in commit_check.ads that it carries out.

package body Commit_Check with SPARK_Mode is

   function Line_Last (T : String; P : Positive) return Natural is
      R : Natural := P - 1;
   begin
      while R < T'Last and then T (R + 1) /= LF loop
         pragma Loop_Invariant (R in P - 1 .. T'Last - 1);
         pragma Loop_Invariant (for all J in P .. R + 1 => T (J) /= LF);
         pragma Loop_Variant (Increases => R);
         R := R + 1;
      end loop;
      return R;
   end Line_Last;

   function Start_Of (T : String; P : Positive) return Positive is
      Q : Positive := P;
   begin
      while Q > 1 and then T (Q - 1) /= LF loop
         pragma Loop_Invariant (Q in 2 .. P);
         pragma Loop_Invariant (for all J in Q - 1 .. P - 1 => T (J) /= LF);
         pragma Loop_Variant (Decreases => Q);
         Q := Q - 1;
      end loop;
      return Q;
   end Start_Of;

   function Key_End (T : String; P : Positive) return Positive is
      R : constant Natural := Line_Last (T, P);
      K : Positive := P;
   begin
      while K <= R and then Is_Key_Char (T (K)) loop
         pragma Loop_Invariant (K in P .. R);
         pragma Loop_Invariant (for all J in P .. K => Is_Key_Char (T (J)));
         pragma Loop_Variant (Increases => K);
         K := K + 1;
      end loop;
      return K;
   end Key_End;

   function Gap_End (T : String; P, K : Positive) return Positive is
      R : constant Natural := Line_Last (T, P);
      G : Positive := K;
   begin
      while G <= R and then Is_Gap_Char (T (G)) loop
         pragma Loop_Invariant (G in K .. R);
         pragma Loop_Invariant (for all J in K .. G => Is_Gap_Char (T (J)));
         pragma Loop_Variant (Increases => G);
         G := G + 1;
      end loop;
      return G;
   end Gap_End;

   function Cut_Limit (T : String) return Natural is
      P : Positive := 1;
   begin
      while P <= T'Last loop
         pragma Loop_Invariant (Is_Line_Start (T, P));
         pragma Loop_Invariant (for all C in 1 .. P - 1 => not Is_Cut (T, C));
         pragma Loop_Variant (Increases => P);
         if Is_Cut (T, P) then
            return P - 1;
         end if;
         P := Line_Last (T, P) + 2;
      end loop;
      return T'Last;
   end Cut_Limit;

   function Title_End (T : String; Limit : Natural) return Positive is
      P : Positive := 1;
   begin
      while P <= Limit loop
         pragma Loop_Invariant (Is_Line_Start (T, P));
         pragma Loop_Invariant (for all Q in 1 .. P - 1 => (if Is_Line_Start (T, Q) then not Is_Blank (T, Q)));
         pragma Loop_Variant (Increases => P);
         if Is_Blank (T, P) then
            return P;
         end if;
         P := Line_Last (T, P) + 2;
      end loop;
      return Limit + 1;
   end Title_End;

   function Continued (T : String; P : Positive; Limit : Natural; Strip : Boolean) return Boolean is
      First : constant Positive := Line_Last (T, P) + 2;
      N     : Positive := First;
   begin
      if not Strip then
         return N <= Limit and then Is_Space (T (N));
      end if;
      while N <= Limit loop
         pragma Loop_Invariant (N >= First and then Is_Line_Start (T, N));
         pragma Loop_Invariant
           (for all M in First .. N - 1 => (if Is_Line_Start (T, M) then Is_Comment (T, M)));
         pragma Loop_Variant (Increases => N);
         if not Is_Comment (T, N) then
            return Is_Space (T (N));
         end if;
         N := Line_Last (T, N) + 2;
      end loop;
      return False;
   end Continued;

   --  Section 3.3's upward scan as a loop: Block_Start, from the line it has reached and the counts so far, always
   --  gives the same answer as from the last line with nothing counted.
   function Find_Block (T : String; Limit : Natural; Strip : Boolean) return Natural
   with
     Pre  => Fits (T) and then Valid_Limit (T, Limit),
     Post =>
       Find_Block'Result = Trailers_Start (T, Limit, Strip)
       and then
         (Find_Block'Result = 0
          or else Find_Block'Result > Limit
          or else (Find_Block'Result >= 1 and then Is_Line_Start (T, Find_Block'Result)))
   is
      Stop : Positive;
      P    : Natural;
      S    : Scan := (others => <>);
   begin
      if Limit = 0 then
         return 0;
      end if;
      Stop := Title_End (T, Limit);
      P := Start_Of (T, Limit);
      loop
         pragma Loop_Invariant (Can_Scan (T, Limit, Stop, P, S));
         pragma Loop_Invariant (Block_Start (T, Limit, Stop, P, S, Strip) = Trailers_Start (T, Limit, Strip));
         pragma Loop_Variant (Decreases => P);
         exit when P < Stop;
         if Is_Comment (T, P) then
            if not Strip then
               S := (S with delta Non_Trailers => S.Non_Trailers + S.Held, Held => 0);
            end if;
         elsif Is_Blank (T, P) then
            if S.Content then
               if (S.Git_Made and then 3 * S.Trailers >= S.Non_Trailers + S.Held)
                 or else (S.Trailers > 0 and then S.Non_Trailers + S.Held = 0)
               then
                  return Line_Last (T, P) + 2;
               else
                  return 0;
               end if;
            end if;
         elsif Is_Git_Made (T, P) then
            S := (Content => True, Git_Made => True, Trailers => S.Trailers + 1, Non_Trailers => S.Non_Trailers, Held => 0);
         elsif Is_Trailer_Shaped (T, P) then
            S :=
              (Content => True, Git_Made => S.Git_Made, Trailers => S.Trailers + 1, Non_Trailers => S.Non_Trailers, Held => 0);
         elsif Is_Space (T (P)) then
            S :=
              (Content => True, Git_Made => S.Git_Made, Trailers => S.Trailers, Non_Trailers => S.Non_Trailers,
               Held => S.Held + 1);
         else
            S :=
              (Content => True, Git_Made => S.Git_Made, Trailers => S.Trailers, Non_Trailers => S.Non_Trailers + S.Held + 1,
               Held => 0);
         end if;
         P := Above (T, P);
      end loop;
      return 0;
   end Find_Block;

   procedure Check_Version
     (T, Names : String; Limit : Natural; Strip : Boolean; Result : out Outcome; Line : out Natural)
   is
      B     : constant Natural := Find_Block (T, Limit, Strip);
      Q     : Positive;
      Found : Natural := 0;
      Good  : Boolean := False;
   begin
      Line := 0;
      Result := Accepted;
      if B = 0 then
         return;
      end if;
      Q := B;
      loop
         pragma Loop_Invariant (Q >= B and then (if Q <= Limit then Is_Line_Start (T, Q)));
         pragma Loop_Invariant
           (Found = 0 or else (Found < Q and then Is_Anthropic (T, B, Limit, Found)));
         pragma Loop_Invariant
           (for all R in 1 .. Limit => (if R < Q and then Is_Anthropic (T, B, Limit, R) then R = Found));
         pragma Loop_Invariant
           (if Found /= 0
            then Good = (Is_Approved (T, Names, Found) and then not Continued (T, Found, Limit, Strip)));
         pragma Loop_Variant (Increases => Q);
         exit when Q > Limit;
         if not Is_Comment (T, Q) and then Is_Suspect (T, Q) then
            if Found /= 0 then
               --  Two Anthropic lines, so neither can be the only one.
               pragma Assert (Is_Anthropic (T, B, Limit, Q) and then Q /= Found);
               pragma Assert
                 (for all Q2 in 1 .. Limit =>
                    (if Is_Anthropic (T, B, Limit, Q2)
                     then (for some R in 1 .. Limit => R /= Q2 and then Is_Anthropic (T, B, Limit, R))));
               Result := Second_Line;
               Line := Q;
               return;
            end if;
            Found := Q;
            Good := Is_Approved (T, Names, Q) and then not Continued (T, Q, Limit, Strip);
         end if;
         Q := Line_Last (T, Q) + 2;
      end loop;
      pragma Assert (for all R in 1 .. Limit => (if Is_Anthropic (T, B, Limit, R) then R = Found));
      if Found /= 0 and then not Good then
         Result := (if Is_Approved (T, Names, Found) then Continued_Line else Wrong_Line);
         Line := Found;
      end if;
   end Check_Version;

   --  The first name line that breaks section 1's rules, when one does.
   function Find_Bad_Name (N : String) return Positive
   with
     Pre  => Fits (N) and then not Valid_Names (N),
     Post =>
       Find_Bad_Name'Result in N'Range
       and then Is_Name_Line (N, Find_Bad_Name'Result)
       and then not Valid_Name (N, Find_Bad_Name'Result, Line_Last (N, Find_Bad_Name'Result))
   is
   begin
      for K in N'Range loop
         if Is_Name_Line (N, K) and then not Valid_Name (N, K, Line_Last (N, K)) then
            return K;
         end if;
         pragma Loop_Invariant
           (for all J in N'First .. K => (if Is_Name_Line (N, J) then Valid_Name (N, J, Line_Last (N, J))));
      end loop;
      return 1;
   end Find_Bad_Name;

   procedure Check_Guard (T, Names : String; Result : out Outcome; Line : out Natural) is
      Found : Natural := 0;
   begin
      Result := Accepted;
      Line := 0;
      for Q in T'Range loop
         if Is_Guarded (T, Q) then
            if not Is_Approved (T, Names, Q) then
               Result := Loose_Line;
               Line := Q;
               return;
            end if;
            if Found /= 0 then
               --  Two guarded lines, so the message holds more than one.
               pragma Assert (Is_Guarded (T, Found) and then Found /= Q);
               Result := Second_Line;
               Line := Q;
               return;
            end if;
            Found := Q;
         end if;
         pragma Loop_Invariant
           (for all J in T'First .. Q => (if Is_Guarded (T, J) then Is_Approved (T, Names, J)));
         pragma Loop_Invariant (Found = 0 or else (Found <= Q and then Is_Guarded (T, Found)));
         pragma Loop_Invariant (for all J in T'First .. Q => (if Is_Guarded (T, J) then J = Found));
      end loop;
   end Check_Guard;

   procedure Check (Message, Names : String; Result : out Outcome; Line : out Natural) is
      Cut : constant Natural := Cut_Limit (Message);
   begin
      Line := 0;
      if not No_Nul (Message) then
         Result := Has_Nul;
         return;
      end if;
      if not Valid_Names (Names) then
         Result := Bad_Name;
         Line := Find_Bad_Name (Names);
         return;
      end if;
      Check_Guard (Message, Names, Result, Line);
      if Result /= Accepted then
         return;
      end if;
      Check_Version (Message, Names, Cut, False, Result, Line);
      if Result /= Accepted then
         return;
      end if;
      Check_Version (Message, Names, Cut, True, Result, Line);
      if Result /= Accepted then
         return;
      end if;
      Check_Version (Message, Names, Message'Last, True, Result, Line);
   end Check;

end Commit_Check;
