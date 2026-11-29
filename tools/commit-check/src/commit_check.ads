--  The commit checker's rules, as SPARK contracts. Each function here says one thing SPECIFICATION.md says, and the
--  section it comes from is named above it. gnatprove proves the bodies in commit_check.adb meet these contracts.
--  A text is the bytes of a file, numbered from 1.

package Commit_Check with SPARK_Mode is

   --  Section 1: the largest message and names file the checker reads.
   Max_Message : constant := 1_048_576;
   Max_Names   : constant := 65_536;

   LF : constant Character := Character'Val (10);
   HT : constant Character := Character'Val (9);
   CR : constant Character := Character'Val (13);

   Cut_Text     : constant String := "# ------------------------ >8 ------------------------";
   Signed_Text  : constant String := "Signed-off-by: ";
   Cherry_Text  : constant String := "(cherry picked from commit ";
   Key_Text     : constant String := "Co-Authored-By: ";
   Address_Text : constant String := "noreply@anthropic.com";
   Tail_Text    : constant String := " <noreply@anthropic.com>";

   function Fits (T : String) return Boolean is (T'First = 1 and then T'Last in 0 .. Max_Message);

   --  Section 2: git's whitespace (space, tab, carriage return; line feed never sits inside a line).
   function Is_Space (C : Character) return Boolean is (C = ' ' or else C = HT or else C = CR);

   function Is_Key_Char (C : Character) return Boolean is (C in 'A' .. 'Z' | 'a' .. 'z' | '0' .. '9' | '-');

   function Is_Gap_Char (C : Character) return Boolean is (C = ' ' or else C = HT);

   function Lower (C : Character) return Character is
     (if C in 'A' .. 'Z' then Character'Val (Character'Pos (C) + 32) else C);

   --  Section 2: a line starts at the first byte, and after every line feed.
   function Is_Line_Start (T : String; P : Positive) return Boolean is (P = 1 or else T (P - 1) = LF)
   with Pre => Fits (T) and then P in T'Range;

   --  Section 2: a line runs up to, not including, the next line feed, or to the end of the text.
   function Line_Last (T : String; P : Positive) return Natural
   with
     Pre  => Fits (T) and then P in T'Range,
     Post =>
       Line_Last'Result in P - 1 .. T'Last
       and then (for all J in P .. Line_Last'Result => T (J) /= LF)
       and then (Line_Last'Result = T'Last or else T (Line_Last'Result + 1) = LF);

   --  The start of the line holding byte P (a line feed belongs to the line it ends).
   function Start_Of (T : String; P : Positive) return Positive
   with
     Pre  => Fits (T) and then P in T'Range,
     Post =>
       Start_Of'Result <= P
       and then Is_Line_Start (T, Start_Of'Result)
       and then (for all J in Start_Of'Result .. P - 1 => T (J) /= LF);

   --  The start of the line above the one starting at P, or 0 when P is the first line.
   function Above (T : String; P : Positive) return Natural is (if P = 1 then 0 else Start_Of (T, P - 1))
   with Pre => Fits (T) and then P in T'Range;

   --  Section 2's kinds of line, each for the line starting at P.
   function Is_Comment (T : String; P : Positive) return Boolean is (T (P) = '#')
   with Pre => Fits (T) and then P in T'Range;

   function Is_Blank (T : String; P : Positive) return Boolean is
     (for all J in P .. Line_Last (T, P) => Is_Space (T (J)))
   with Pre => Fits (T) and then P in T'Range;

   function Starts_With (T : String; P : Positive; Prefix : String) return Boolean is
     (Line_Last (T, P) - P + 1 >= Prefix'Length and then T (P .. P + Prefix'Length - 1) = Prefix)
   with Pre => Fits (T) and then P in T'Range and then Prefix'First = 1 and then Prefix'Length <= 64;

   function Is_Git_Made (T : String; P : Positive) return Boolean is
     (Starts_With (T, P, Signed_Text) or else Starts_With (T, P, Cherry_Text))
   with Pre => Fits (T) and then P in T'Range;

   --  Where the run of key characters starting at P ends.
   function Key_End (T : String; P : Positive) return Positive
   with
     Pre  => Fits (T) and then P in T'Range,
     Post =>
       Key_End'Result in P .. Line_Last (T, P) + 1
       and then (for all J in P .. Key_End'Result - 1 => Is_Key_Char (T (J)))
       and then (Key_End'Result = Line_Last (T, P) + 1 or else not Is_Key_Char (T (Key_End'Result)));

   --  Where the run of spaces and tabs starting at K, inside the line starting at P, ends.
   function Gap_End (T : String; P, K : Positive) return Positive
   with
     Pre  => Fits (T) and then P in T'Range and then K in P .. Line_Last (T, P) + 1,
     Post =>
       Gap_End'Result in K .. Line_Last (T, P) + 1
       and then (for all J in K .. Gap_End'Result - 1 => Is_Gap_Char (T (J)))
       and then (Gap_End'Result = Line_Last (T, P) + 1 or else not Is_Gap_Char (T (Gap_End'Result)));

   --  Section 2: a key of one or more letters, digits or hyphens, then spaces and tabs, then a colon.
   function Is_Trailer_Shaped (T : String; P : Positive) return Boolean is
     (Key_End (T, P) > P
      and then Gap_End (T, P, Key_End (T, P)) <= Line_Last (T, P)
      and then T (Gap_End (T, P, Key_End (T, P))) = ':')
   with Pre => Fits (T) and then P in T'Range;

   --  Section 3.1: the scissors line starting at P, ended by a line feed.
   function Is_Cut (T : String; P : Positive) return Boolean is
     (Is_Line_Start (T, P)
      and then P + Cut_Text'Length <= T'Last
      and then T (P .. P + Cut_Text'Length - 1) = Cut_Text
      and then T (P + Cut_Text'Length) = LF)
   with Pre => Fits (T) and then P in T'Range;

   --  The last byte a version of the message keeps: the end of the text, or the line feed just above the scissors.
   function Valid_Limit (T : String; Limit : Natural) return Boolean is
     (Limit <= T'Last and then (Limit = 0 or else Limit = T'Last or else T (Limit) = LF))
   with Pre => Fits (T);

   --  Section 3.1: the message cut at its first scissors line.
   function Cut_Limit (T : String) return Natural
   with
     Pre  => Fits (T),
     Post =>
       Valid_Limit (T, Cut_Limit'Result)
       and then
         ((Cut_Limit'Result = T'Last and then (for all C in T'Range => not Is_Cut (T, C)))
          or else
            (Cut_Limit'Result + 1 in T'Range
             and then Is_Cut (T, Cut_Limit'Result + 1)
             and then (for all C in 1 .. Cut_Limit'Result => not Is_Cut (T, C))));

   --  Section 3.2: the start of the first blank line, which ends the title, or Limit + 1 when there's none.
   function Title_End (T : String; Limit : Natural) return Positive
   with
     Pre  => Fits (T) and then Valid_Limit (T, Limit),
     Post =>
       Title_End'Result in 1 .. Limit + 1
       and then
         (if Title_End'Result <= Limit
          then Is_Line_Start (T, Title_End'Result) and then Is_Blank (T, Title_End'Result))
       and then (for all P in 1 .. Title_End'Result - 1 => (if Is_Line_Start (T, P) then not Is_Blank (T, P)));

   --  Section 3.3: what the upward scan has counted so far.
   type Scan is record
      Content  : Boolean := False;
      Git_Made : Boolean := False;
      Trailers : Natural := 0;
      Non_Trailers : Natural := 0;
      Held     : Natural := 0;
   end record;

   --  The counts fit in Room lines, so they can't overflow.
   function Bounded (S : Scan; Room : Natural) return Boolean is
     (S.Trailers <= Room and then S.Non_Trailers <= Room - S.Trailers and then S.Held <= Room - S.Trailers - S.Non_Trailers);

   function Can_Scan (T : String; Limit : Natural; Stop, P : Natural; S : Scan) return Boolean is
     (Fits (T)
      and then Valid_Limit (T, Limit)
      and then Stop in 1 .. Limit + 1
      and then P <= Limit
      and then (P = 0 or else Is_Line_Start (T, P))
      and then Bounded (S, Limit - P))
   with Ghost;

   --  Section 3.3, git's upward scan, a line at a time: the line starting at P is looked at with the counts S made by
   --  the lines below it. The result is the start of the trailer block, or 0 when the message has no trailers. With
   --  Strip, comment lines are gone (section 4) and change nothing.
   function Block_Start (T : String; Limit, Stop, P : Natural; S : Scan; Strip : Boolean) return Natural is
     (if P < Stop then 0
      elsif Is_Comment (T, P)
      then
        (if Strip then Block_Start (T, Limit, Stop, Above (T, P), S, Strip)
         else
           Block_Start
             (T, Limit, Stop, Above (T, P), (S with delta Non_Trailers => S.Non_Trailers + S.Held, Held => 0), Strip))
      elsif Is_Blank (T, P)
      then
        (if not S.Content then Block_Start (T, Limit, Stop, Above (T, P), S, Strip)
         elsif (S.Git_Made and then 3 * S.Trailers >= S.Non_Trailers + S.Held)
           or else (S.Trailers > 0 and then S.Non_Trailers + S.Held = 0)
         then Line_Last (T, P) + 2
         else 0)
      elsif Is_Git_Made (T, P)
      then
        Block_Start
          (T, Limit, Stop, Above (T, P),
           (Content => True, Git_Made => True, Trailers => S.Trailers + 1, Non_Trailers => S.Non_Trailers, Held => 0), Strip)
      elsif Is_Trailer_Shaped (T, P)
      then
        Block_Start
          (T, Limit, Stop, Above (T, P),
           (Content => True, Git_Made => S.Git_Made, Trailers => S.Trailers + 1, Non_Trailers => S.Non_Trailers, Held => 0),
           Strip)
      elsif Is_Space (T (P))
      then
        Block_Start
          (T, Limit, Stop, Above (T, P),
           (Content => True, Git_Made => S.Git_Made, Trailers => S.Trailers, Non_Trailers => S.Non_Trailers,
            Held => S.Held + 1),
           Strip)
      else
        Block_Start
          (T, Limit, Stop, Above (T, P),
           (Content => True, Git_Made => S.Git_Made, Trailers => S.Trailers, Non_Trailers => S.Non_Trailers + S.Held + 1,
            Held => 0),
           Strip))
   with Ghost, Pre => Can_Scan (T, Limit, Stop, P, S), Subprogram_Variant => (Decreases => P);

   --  Section 3: the start of the trailer block of the version that keeps bytes 1 .. Limit, or 0 for none.
   function Trailers_Start (T : String; Limit : Natural; Strip : Boolean) return Natural is
     (if Limit = 0 then 0
      else Block_Start (T, Limit, Title_End (T, Limit), Start_Of (T, Limit), (others => <>), Strip))
   with Ghost, Pre => Fits (T) and then Valid_Limit (T, Limit);

   --  Section 5: the line starting at P holds Word, a word in lower case, in any mix of upper and lower case.
   function Holds (T : String; P : Positive; Word : String) return Boolean is
     (for some J in P .. Line_Last (T, P) - (Word'Length - 1) =>
        (for all K in 0 .. Word'Length - 1 => Lower (T (J + K)) = Word (K + 1)))
   with Pre => Fits (T) and then P in T'Range and then Word'First = 1 and then Word'Length in 1 .. 64;

   --  Section 5: the line starting at P names Claude or Anthropic, in any case, as every Anthropic address does.
   function Is_Suspect (T : String; P : Positive) return Boolean is
     (Holds (T, P, "anthropic") or else Holds (T, P, "claude"))
   with Pre => Fits (T) and then P in T'Range;

   --  Section 1: Names holds Name (bytes A .. Z of T) as one of its lines.
   function Is_Listed (Names, T : String; A, Z : Natural) return Boolean is
     (for some K in Names'Range =>
        Is_Line_Start (Names, K)
        and then not Is_Comment (Names, K)
        and then Line_Last (Names, K) >= K
        and then Names (K .. Line_Last (Names, K)) = T (A .. Z))
   with Pre => Fits (Names) and then Fits (T) and then A >= 1 and then Z <= T'Last and then A <= Z + 1;

   --  Section 5: the line starting at P is exactly `Co-Authored-By: NAME <noreply@anthropic.com>`, NAME listed.
   function Is_Approved (T, Names : String; P : Positive) return Boolean is
     (Line_Last (T, P) - P + 1 >= Key_Text'Length + Tail_Text'Length
      and then T (P .. P + Key_Text'Length - 1) = Key_Text
      and then T (Line_Last (T, P) - Tail_Text'Length + 1 .. Line_Last (T, P)) = Tail_Text
      and then Is_Listed (Names, T, P + Key_Text'Length, Line_Last (T, P) - Tail_Text'Length))
   with Pre => Fits (T) and then Fits (Names) and then P in T'Range;

   --  Section 5: git would join a continuation line onto the line starting at P. With Strip, comment lines are gone,
   --  so the next line is the next one that isn't a comment.
   function Continued (T : String; P : Positive; Limit : Natural; Strip : Boolean) return Boolean
   with
     Pre  => Fits (T) and then Valid_Limit (T, Limit) and then P in 1 .. Limit,
     Post =>
       Continued'Result
       = (if not Strip
          then Line_Last (T, P) + 2 <= Limit and then Is_Space (T (Line_Last (T, P) + 2))
          else
            (for some N in Line_Last (T, P) + 2 .. Limit =>
               Is_Line_Start (T, N)
               and then not Is_Comment (T, N)
               and then Is_Space (T (N))
               and then (for all M in Line_Last (T, P) + 2 .. N - 1 =>
                           (if Is_Line_Start (T, M) then Is_Comment (T, M)))));

   --  Section 5: an Anthropic line of a version is a line of its trailer block, not a comment, naming Claude or
   --  Anthropic.
   function Is_Anthropic (T : String; B, Limit, Q : Natural) return Boolean is
     (Q in B .. Limit
      and then Q >= 1
      and then Is_Line_Start (T, Q)
      and then not Is_Comment (T, Q)
      and then Is_Suspect (T, Q))
   with Pre => Fits (T) and then Valid_Limit (T, Limit);

   --  Section 5: one version passes when it has no trailers, no Anthropic line, or exactly one Anthropic line that's
   --  approved and has nothing joined onto it.
   function Version_Passes (T, Names : String; Limit : Natural; Strip : Boolean) return Boolean is
     (Trailers_Start (T, Limit, Strip) = 0
      or else
        (for all Q in 1 .. Limit => not Is_Anthropic (T, Trailers_Start (T, Limit, Strip), Limit, Q))
      or else
        (for some Q in 1 .. Limit =>
           Is_Anthropic (T, Trailers_Start (T, Limit, Strip), Limit, Q)
           and then Is_Approved (T, Names, Q)
           and then not Continued (T, Q, Limit, Strip)
           and then (for all R in 1 .. Limit =>
                       (if R /= Q then not Is_Anthropic (T, Trailers_Start (T, Limit, Strip), Limit, R)))))
   with Ghost, Pre => Fits (T) and then Fits (Names) and then Valid_Limit (T, Limit);

   --  Section 5's guard: a trailer-shaped line, outside comments, that names Claude or Anthropic.
   function Is_Guarded (T : String; Q : Positive) return Boolean is
     (Is_Line_Start (T, Q) and then not Is_Comment (T, Q) and then Is_Trailer_Shaped (T, Q) and then Is_Suspect (T, Q))
   with Pre => Fits (T) and then Q in T'Range;

   --  Section 5's guard over the whole message, which holds every line of every version: each guarded line is an
   --  allowed line, and there's one at most.
   function Guard_Passes (T, Names : String) return Boolean is
     ((for all Q in T'Range => (if Is_Guarded (T, Q) then Is_Approved (T, Names, Q)))
      and then
        (for all Q in T'Range =>
           (for all R in T'Range => (if Is_Guarded (T, Q) and then Is_Guarded (T, R) then Q = R))))
   with Ghost, Pre => Fits (T) and then Fits (Names);

   --  Section 1: a name doesn't start or end with a space or tab, and holds no `<`, `>` or control character.
   function Valid_Name (N : String; A, Z : Positive) return Boolean is
     (not Is_Gap_Char (N (A))
      and then not Is_Gap_Char (N (Z))
      and then (for all J in A .. Z =>
                  N (J) /= '<'
                  and then N (J) /= '>'
                  and then Character'Pos (N (J)) >= 32
                  and then Character'Pos (N (J)) /= 127))
   with Pre => Fits (N) and then A in N'Range and then Z in A .. N'Last;

   function Is_Name_Line (N : String; K : Positive) return Boolean is
     (Is_Line_Start (N, K) and then not Is_Comment (N, K) and then Line_Last (N, K) >= K)
   with Pre => Fits (N) and then K in N'Range;

   function Valid_Names (N : String) return Boolean is
     (for all K in N'Range => (if Is_Name_Line (N, K) then Valid_Name (N, K, Line_Last (N, K))))
   with Pre => Fits (N);

   function No_Nul (T : String) return Boolean is (for all J in T'Range => T (J) /= Character'Val (0))
   with Pre => Fits (T);

   --  Section 5: what the checker found. Line is a line start in the names file for Bad_Name, and in the message for
   --  the refusals of a line naming Claude or Anthropic.
   type Outcome is (Accepted, Has_Nul, Bad_Name, Loose_Line, Second_Line, Wrong_Line, Continued_Line);

   subtype Line_Refusal is Outcome range Loose_Line .. Continued_Line;

   --  Section 5's guard.
   procedure Check_Guard (T, Names : String; Result : out Outcome; Line : out Natural)
   with
     Pre  => Fits (T) and then Fits (Names),
     Post =>
       Result in Accepted | Loose_Line | Second_Line
       and then (Result = Accepted) = Guard_Passes (T, Names)
       and then (if Result /= Accepted then Line in T'Range and then Is_Line_Start (T, Line)
                 and then Is_Suspect (T, Line));

   --  One version of section 4.
   procedure Check_Version
     (T, Names : String; Limit : Natural; Strip : Boolean; Result : out Outcome; Line : out Natural)
   with
     Pre  => Fits (T) and then Fits (Names) and then Valid_Limit (T, Limit),
     Post =>
       Result in Accepted | Second_Line | Wrong_Line | Continued_Line
       and then (Result = Accepted) = Version_Passes (T, Names, Limit, Strip)
       and then (if Result /= Accepted then Line in 1 .. Limit and then Is_Line_Start (T, Line)
                 and then Is_Suspect (T, Line));

   --  The whole check: sections 1 to 5, with the three versions of section 4.
   procedure Check (Message, Names : String; Result : out Outcome; Line : out Natural)
   with
     Pre  => Fits (Message) and then Fits (Names) and then Names'Last <= Max_Names,
     Post =>
       (Result = Accepted)
       = (No_Nul (Message)
          and then Valid_Names (Names)
          and then Guard_Passes (Message, Names)
          and then Version_Passes (Message, Names, Cut_Limit (Message), False)
          and then Version_Passes (Message, Names, Cut_Limit (Message), True)
          and then Version_Passes (Message, Names, Message'Last, True))
       and then
         (case Result is
            when Accepted | Has_Nul => True,
            when Bad_Name =>
              Line in Names'Range
              and then Is_Name_Line (Names, Line)
              and then not Valid_Name (Names, Line, Line_Last (Names, Line)),
            when Line_Refusal => Line in Message'Range and then Is_Line_Start (Message, Line)
              and then Is_Suspect (Message, Line));

end Commit_Check;
