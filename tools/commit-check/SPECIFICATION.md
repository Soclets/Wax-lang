# What the commit checker accepts and refuses

The checker is run by git as the `commit-msg` hook. Git gives it the file holding the commit's message; the checker
also reads the repository's list of session names. It either accepts the message (exit status 0, and the commit goes
ahead) or refuses it (exit status 1, and git stops the commit) with a plain message saying what's wrong and the exact
line to use instead. This file is the specification: the SPARK contracts in `src/commit_check.ads` say the same thing
in SPARK, and gnatprove proves the code does what they say. If this file says the wrong thing, the proof proves the
wrong thing, so it's written to be checked by a person.

## 1. The two inputs

- **The message file** is read as bytes. A message over 1 MiB (1,048,576 bytes) is refused as too long (checked as
  it's read), and so is a message holding a NUL byte (byte 0), which git itself refuses in a commit message.
- **The names file**, `.githooks/session-names` in the repository, holds one session name per line. Empty lines and
  lines starting with `#` (notes for people) are skipped. Every other line is a name, exactly as written, upper and
  lower case counting. A name must not start or end with a space or tab, and must not hold `<`, `>`, or a control
  character (bytes 0 to 31, and 127). If any line breaks these rules, or the file is over 64 KiB, every message is
  refused until the file is fixed, naming the line. A missing names file refuses every message too, naming the file,
  and so does one that can't be read.

## 2. Lines

The message is cut into lines at each line feed (byte 10). A line feed at the very end ends the last line rather than
starting an empty one. A carriage return (byte 13) is an ordinary character, so a Windows line ending leaves one on the
end of the line.

- A **comment line** starts with `#`.
- A **blank line** is empty or holds only spaces, tabs, carriage returns, vertical tabs and form feeds (C's
  "whitespace", which is what git uses).
- A **trailer-shaped line** starts with a key: one or more letters, digits or hyphens, then any number of spaces and
  tabs, then a colon. So `Co-Authored-By: x` and `Co-Authored-By : x` are trailer-shaped, and `Co Authored By: x`,
  `: x` and ` Co-Authored-By: x` aren't. Only the colon separates a key from its value (git's `trailer.separators`
  left at its default).
- A **git-made line** starts with `Signed-off-by: ` or `(cherry picked from commit `, exactly so in case.
- A **continuation line** starts with a space, tab, carriage return, vertical tab or form feed. Git joins it onto the
  trailer just above it, as part of that trailer's value.

## 3. Which lines are the trailers

This follows git 2.54's `trailer.c`, which `git log --format=%(trailers)` and `git interpret-trailers --parse
--no-divider` use, as far as the rules apply to a commit message:

1. **The scissors line.** If a line is exactly `# ------------------------ >8 ------------------------` and ends with
   a line feed, it and everything below it aren't part of the message.
2. **The title.** The first paragraph is the title and is never trailers: going down from the first line, skipping
   comment lines, the title ends at the first blank line. If there's no blank line, the message has no trailers.
3. **The trailer block** is found by going up from the last line, towards the title's blank line, and counting:
   - a comment line is skipped, but it turns any continuation lines counted just below it into non-trailer lines;
   - a blank line below every other kind of line is skipped;
   - a git-made line counts as a trailer line, and marks the block as git-made;
   - a trailer-shaped line counts as a trailer line;
   - a continuation line is held: it counts as part of a trailer if a trailer line comes above it, and as a non-trailer
     line otherwise;
   - any other line is a non-trailer line, and so are the continuation lines held below it.

   At the first blank line reached, the held continuation lines become non-trailer lines, and the lines below that
   blank line are the trailer block if there was at least one trailer line and no non-trailer line, or if the block is
   git-made and its trailer lines are at least a quarter of its lines (three times the trailer lines at least the
   non-trailer lines). Otherwise the message has no trailers.
4. **Git's options are at their defaults.** No `trailer.<name>.key` settings (those would make more keys count as
   git-made), `:` the only separator, `#` the comment character (`core.commentChar` unset), and no `---` divider,
   since a commit message may hold a `---` line and `git log` doesn't stop at one.

## 4. Every version git could store

The hook runs before git tidies the message, and how git tidies it depends on how the commit was made: with an editor
it removes comment lines, and with `-v` or `--cleanup=scissors` it also removes everything from the scissors line
down; with `-m` or `-F` it keeps both. Removing comment lines can turn a paragraph that wasn't trailers into one that
is. So the checker works out the trailer block three times, and the message must pass all three:

1. as it stands, comment lines kept and cut at the scissors line;
2. cut at the scissors line, with comment lines removed;
3. with comment lines removed, not cut (the scissors line is itself a comment line, so it goes with them).

Git's other tidying (removing spaces at line ends, and blank lines at the start and end, and squeezing runs of blank
lines into one) can only take trailers away, never add them, so it can't let a wrong line through. Where it would turn
a refused line into an accepted one, as with a space at the end of the line, the checker still refuses: it's stricter
than git there, on purpose.

## 5. The verdict

An **Anthropic line** is a line in the trailer block, not a comment line, that names `claude` or `anthropic` in any mix
of upper and lower case. That takes in every line with Anthropic's address, and also a model's or session's name
with a wrong address, such as `Co-Authored-By: Wax Ngin1 Claude <claude@anthropic.com>`. In each version of section 4:

- **No Anthropic line:** accepted, as Tankun's own commits have.
- **One Anthropic line, exactly `Co-Authored-By: NAME <noreply@anthropic.com>`,** byte for byte, with NAME one of the
  names file's names, and the next line of the block (in that version) not a continuation line: accepted.
- **Anything else is refused:** a model's name, an old name, a misspelt one, a second Anthropic line, the right name
  with the wrong key (`Co-authored-by`, `Co-Authored-by`) or a wrong address, extra spaces anywhere in the line, or the
  right line with a continuation line joined onto it.

**A guard beyond git's rules** (the design session's change, Tankun: "Yea"). GitHub reads co-authors its own way, and
it can't be confirmed that it reads only git's trailer block, so one more rule holds over the whole message, the
subject included, whatever its paragraphs: every trailer-shaped line, outside comment lines, that names Claude or
Anthropic must be an allowed line, exactly, and the message holds one such line at most. The whole message holds
every line of every version in section 4, so this covers them all. A line that isn't trailer-shaped, like a sentence
naming Claude or the address, is still let through; a line starting with a key and a colon, like `Note: Claude did
it`, isn't.

When refusing, the checker names the line (its number in the message file) and its text, says what's wrong with it,
and gives the exact line to use instead: one `Co-Authored-By: NAME <noreply@anthropic.com>` for each listed name.

## 6. What's proved, and what isn't

The SPARK package `Commit_Check` takes the two files' bytes and returns the verdict. Its contracts state sections 1 to
5 (all but the size limits, which are checked as the files are read), and gnatprove proves the code meets them, with
no run-time error possible anywhere in it and every loop ending. Outside the proof is
`commit_check_main.adb`, which only reads the two files into memory, calls the package, and prints the message for the
verdict; that's ordinary input and output, kept as small as it can be.
