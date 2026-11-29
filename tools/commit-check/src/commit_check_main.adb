--  The part outside the proof: reads the two files named on the command line into memory, calls Commit_Check.Check,
--  and prints what the verdict means. Exit status 0 lets the commit go ahead; 1 stops it. Anything going wrong here
--  (a missing file, a file too big) refuses the commit too.

with Ada.Command_Line;
with Ada.Directories;
with Ada.Exceptions;
with Ada.Streams.Stream_IO;
with Ada.Text_IO;
with Commit_Check;

procedure Commit_Check_Main with SPARK_Mode => Off is
   use Commit_Check;

   type Text_Access is access String;

   Too_Big : exception;

   --  The whole file, which must be at most Limit bytes.
   function Read (Path : String; Limit : Natural) return Text_Access is
      use Ada.Streams.Stream_IO;
      File : File_Type;
   begin
      Open (File, In_File, Path);
      if Size (File) > Count (Limit) then
         Close (File);
         raise Too_Big with Path & " is over" & Natural'Image (Limit) & " bytes";
      end if;
      declare
         Text : constant Text_Access := new String (1 .. Natural (Size (File)));
      begin
         String'Read (Stream (File), Text.all);
         Close (File);
         return Text;
      end;
   end Read;

   procedure Say (Line : String) is
   begin
      Ada.Text_IO.Put_Line (Ada.Text_IO.Standard_Error, Line);
   end Say;

   --  Which line of T byte P starts, counting from 1.
   function Line_Number (T : String; P : Positive) return Positive is
      Number : Positive := 1;
   begin
      for J in 1 .. P - 1 loop
         if T (J) = LF then
            Number := Number + 1;
         end if;
      end loop;
      return Number;
   end Line_Number;

   function Image (N : Positive) return String is
      Text : constant String := Positive'Image (N);
   begin
      return Text (Text'First + 1 .. Text'Last);
   end Image;

   procedure List_Lines (Names : String) is
   begin
      Say ("Use exactly one of these lines, after a blank line at the end of the message, or none:");
      for K in Names'Range loop
         if Is_Name_Line (Names, K) then
            Say ("  " & Key_Text & Names (K .. Line_Last (Names, K)) & Tail_Text);
         end if;
      end loop;
   end List_Lines;

   use Ada.Command_Line;
begin
   if Argument_Count /= 2 then
      Say ("commit check: run as commit_check MESSAGE-FILE NAMES-FILE");
      Set_Exit_Status (Failure);
      return;
   end if;
   if not Ada.Directories.Exists (Argument (2)) then
      Say ("commit refused: the names file " & Argument (2) & " is missing, so every commit is refused until it's");
      Say ("back, listing this repository's sessions one per line (tools/commit-check/SPECIFICATION.md).");
      Set_Exit_Status (Failure);
      return;
   end if;
   declare
      Message : constant Text_Access := Read (Argument (1), Max_Message);
      Names   : constant Text_Access := Read (Argument (2), Max_Names);
      Result  : Outcome;
      Line    : Natural;
   begin
      Check (Message.all, Names.all, Result, Line);
      if Result = Accepted then
         Set_Exit_Status (Success);
         return;
      end if;
      Say ("commit refused by the commit checker (tools/commit-check/SPECIFICATION.md):");
      case Result is
         when Accepted =>
            null;
         when Has_Nul =>
            Say ("the message holds a NUL byte, which git doesn't allow in a commit message.");
         when Bad_Name =>
            Say ("line " & Image (Line_Number (Names.all, Line)) & " of " & Argument (2)
                 & " isn't a valid name: """ & Names (Line .. Line_Last (Names.all, Line)) & """");
            Say ("A name mustn't start or end with a space or tab, or hold <, > or a control character.");
         when Line_Refusal =>
            Say ("line " & Image (Line_Number (Message.all, Line)) & " of the message names Claude or Anthropic:");
            Say ("  " & Message (Line .. Line_Last (Message.all, Line)));
            Say ((case Line_Refusal (Result) is
                    when Loose_Line => "and it looks like a trailer but isn't exactly one of the allowed lines below.",
                    when Second_Line => "and so does an earlier line like it; a commit carries one such line at most.",
                    when Wrong_Line => "and it's a trailer that isn't exactly one of the allowed lines below.",
                    when Continued_Line => "and the line after it starts with a space or tab, so git joins the two "
                                           & "into one trailer."));
      end case;
      List_Lines (Names.all);
      Set_Exit_Status (Failure);
   end;
exception
   when Error : others =>
      Say ("commit refused: the commit checker couldn't read its files: "
           & Ada.Exceptions.Exception_Message (Error));
      Set_Exit_Status (Failure);
end Commit_Check_Main;
