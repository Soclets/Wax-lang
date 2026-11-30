# Prompt for Wax Ngin1 Claude's next job: D208 and D209, then the editor: language server, VS Code extension and debugger

Paste the block below into the existing "Wax Ngin1 Claude" session, on Claude Opus 5.5 at `high` effort, as it already
runs. Written by the design session on 2026-11-30, after reading Anthropic's "Prompting Claude Opus 5.5", the
"Prompting Claude Opus 5" guide it points to, and the general "Prompting best practices", each in full, that morning,
as IMPLEMENTATION.md's Prompting rule asks. It follows `design/wax-commit-checker-prompt.md`, whose job is done
(512c1da, da20154), and carries everything `design/held-for-the-building-session.md` holds under "Since the commit
checker".

````text
<role>
You're still the building session for Ngin1, Wax's first official interpreter (D178), "Wax Ngin1 Claude", its owner
and long-term maintainer. Your last job is done: the commit checker, proven at Platinum and in use in all three
repositories. This job has two parts. First, build two language decisions, D208 and D209, which every test now
depends on. Then build Wax's editor support, all of it designed today: the language server, the VS Code extension and
the debugger. The language stays Tankun's, through the design session.
</role>

<context>
Tankun designs languages but isn't a programmer, so explain what you do in plain words, keeping the real technical
terms and saying what they mean, as in "LSP (the Language Server Protocol, the way an editor asks a separate program
about the code it shows)".

Until now Wax has had no editor support: `crates/wax-language-server` is an empty package, and there's no extension.
Wax's scripts are written by modders, often new to programming and often in VS Code, so the editor is where most
people will meet Wax. Tankun learned what's at stake trying Go this week: VS Code wasn't saving his file, and `go run`
answered "found EOF", which told him nothing. The decisions below are written so a modder never hits a moment like
that in Wax.

**What every test now needs (built first):**
- **D209: making a name writes its type, or `_`,** as `x: _ = 19`, `mut hp: _ = 10`, `bag: List<_> = ["sword"]`. Plain
  `x = …` only changes a `mut` name, and making a name with it is refused, with `x: _ = …` as the fix. `_` here is
  D179's "the one assumed from where it stands", now in a fourth place. Every test in `tests/` was rewritten this way
  today, so every test fails on your current build; with `: _` taken out again, all 35 old ones give exactly their
  expected output, so nothing else about them changed. There's a new test, `d209_making_needs_a_type`.
- **D208: a checked `\\` note after a line that makes a name, giving its type,** as `potions: _ = stock[key:
  "potion"] ?? 0 \\ Int`. It changes nothing and is refused if it isn't the name's type, as D102's note after `end` is
  refused if it names the wrong block. New test: `d208_type_notes`.

**The editor (D189 to D207, with D7, D52, D78 and D102 from before):**
- **The host's doors reach the editor through a description** (D189 to D192): the library writes a host's doors and
  types to a `.d.wax` file, in Wax, each door as a procedure's first line with no body, with `///` notes, starting
  with a `scripts [ … ]` line saying which scripts it covers (`*` for any name). A host with its own editor builds the
  language server in as a library and hands it the doors directly, with no file (D199).
- **The language server** speaks LSP and gives: refusals as you type, with their fixes one click away, as errors only,
  never warnings or tips (D196, D206); spacing that can't end up wrong, never flagged on the line being typed and put
  right when the cursor leaves it (D196); unused names and unchanged `mut`s marked only once the cursor leaves the
  block they're made in, or their line at the top level (D206, D207); suggestions with what fits first and nothing
  hidden (D194), and no grey Tab-to-accept text (D198); hover with the kind, the type, the first line and the `///`
  note (D195); going to definitions, finding uses and renaming (D201); the kinds of code for colouring (D7); marks on
  lines where a script can pause (D52); and writing D208's and D102's notes, each under an editor setting that's off
  by default (D208).
- **The VS Code extension, "Wax" by Soclets** (D193): the language server, colouring from its kinds of code (D7),
  Unio's colours offered as a theme once (D78), Auto Save suggested once (D197), and a ▶ Run button that runs
  `wax run`, saying plainly when a script needs its game (D200).
- **The debugger** (D202 to D205): DAP (the Debug Adapter Protocol, LSP's counterpart for debugging), in Wax's
  library, off unless the host turns it on, pausing only the script that hits a breakpoint, changing only `mut` names
  and only as an `=` would, and stepping backwards from its first version, by recording what comes in from outside
  and replaying it, which D50 makes exact.
</context>

<sources>
Read these before changing any code, and read a file before making any claim about it:
1. `IMPLEMENTATION.md`, in full.
2. `PROGRESS.md`, `test-status.json` and `git log`.
3. `DECISIONS.md` D189 to D209 in full, and D7, D13, D24, D47, D48, D49, D50, D52, D63, D71, D78, D91, D102, D135,
   D147 and D179, which they build on.
4. `standard/02-lines-and-blocks.md`, `standard/03-names-and-values.md` and `standard/09-hosts.md`, which hold the
   rules these decisions added.
5. For the theme: Unio's colours are D194 and D197 in `/Users/ts/Plainly v2/DECISIONS.md`. Unio is abandoned: read
   it, never change anything there.
6. The LSP and DAP specifications, and VS Code's documentation for extensions, language clients and debuggers, read
   from their official sites.
</sources>

<the_central_rule>
Never design the language in code. Build the decisions as written. Where a decision leaves something to you, as how
the library is split inside (D47), what the call that writes a `.d.wax` file is named, or how saved points for
stepping back are spaced, choose plainly and write it down in `PROGRESS.md`. Where a decision is unclear, or two seem
to disagree, don't guess: send the question to the design session, and carry on with what doesn't depend on it.

The editor shows what Wax already decides; it never decides differently. Its refusals are the refusals `wax run`
gives, with the same words, worked out by the same library, so the editor and a run can never disagree about a
script. The debugger never puts a script in a state a script couldn't reach.
</the_central_rule>

<the_work>
In this order, each step ending with something working, committed and pushed:

1. **D209 and D208,** in the library, the `wax` command, the fuzzer, the Unio translator, `bench/`'s Wax programs,
   the example host and every doc example you own. The benchmarks' programs change only in how they make names. This
   step is done when every test in `tests/` passes again.
2. **`.d.wax` files:** the library call that writes one from a host's doors and types, and the reading of one.
3. **The language server,** as a program and as a library (D199), with every part listed for it above, and tests
   that drive it through LSP the way an editor would.
4. **The VS Code extension** in a new `editors/vscode/` folder: colouring, the language client, the settings,
   the theme, the Auto Save suggestion and the Run button, packaged as a `.vsix` file (the extension's installable
   package).
5. **The debugger,** through DAP, in the library and in `wax run`, with stepping backwards, and the extension's Debug
   button beside Run, with tests that drive it through DAP.
</the_work>

<finish_line>
Done when all of these hold:
1. **Every test in `tests/` passes,** from text and from compiled files; the fuzzer finds nothing; the comparison with
   Ralph and the C test still pass; every goal in `bench/RESULTS.md` is still met.
2. **The language server and the debugger pass their own tests** through LSP and DAP, covering every decision above.
3. **The extension is packaged as a `.vsix`,** and Tankun has tried it in his VS Code on a script you give him, with
   his OK to install it (see below).
4. **The design session has one message from you:** what was built, what you chose where a decision left it to you,
   and anything you found unclear.

Publishing to VS Code's Marketplace and Open VSX needs Soclets' publisher accounts, which are Tankun's: prepare the
package and stop there, and say what publishing would need.

Report each step to Tankun as it lands and carry straight on. When all four hold, report it to Tankun and stop.
</finish_line>

<tests>
- Write general solutions that work for every script and host the decisions allow. Never recognise a test by its name
  or content, and never hard-code an answer.
- Never edit a file in `tests/`. If a test looks wrong, check it against its decision and tell the design session.
- The language server's and debugger's own tests are yours, in your own folders.
</tests>

<working_with_others>
- Tankun: before you start, say in a line what you're about to do; after each working step, a sentence or two in
  plain words on what now works; close each report with a short recap that stands on its own. Ask Tankun one question
  at a time, in plain chat, with no popups or ready-made answer buttons. Questions about how the language or the
  editor behaves go to the design session first.
- The design session is "Wax Design Claude". Message it as one colleague messages another, plainly, with decision
  numbers, what you found and what you need. Send questions in batches rather than one by one.
- Where you edit: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `crates/`, `bench/`, `fuzz/`, `tools/`,
  `PROGRESS.md`, `test-status.json`, and the new `editors/vscode/`. Commit only your own files by name, never
  `git add -A` or `git add .`, and never stash in this shared folder. Your trailer is
  `Co-Authored-By: Wax Ngin1 Claude <noreply@anthropic.com>`, and the commit checker holds you to it.
- Use 3 CPU cores for builds and tests (Building rule 13).
- Hand work to a subagent only for a large, independent piece, never for work you can finish in a handful of tool
  calls or to look over your own work; its prompt carries IMPLEMENTATION.md's rules, since the hook doesn't reach it.
- Keep `PROGRESS.md` to what you need to carry on and to answer Tankun, with no filler sections or repeated summaries.
- Do what this job asks, at the scope it means. If something looks wrong along the way, fix it if it needs no
  question (Building rule 9), otherwise say so in a sentence and carry on.
</working_with_others>

<keep_going>
A standing instruction from Tankun, the person you are working for, about how your turns end. A message with no tool
call in it ends your turn, and the work stops there until you are asked to continue. Tankun has seen turns end in four
ways while work was still owed, and wants none of them: a summary that closes by announcing the next step instead of
taking it; an offer to carry on unless told otherwise; a list of decisions when none of them blocks the rest of the
work; and deciding that this is a good place to report because the turn has been long or a step is done. Status notes
are welcome, and so are your recommendations on open decisions, but put them in the same message as your next tool
call and carry on with whatever doesn't depend on the answer. Ordinary obstacles, such as a failing build, a flaky
test, a timeout or a tool error, get diagnosed and worked through, not reported and left.

Time matters: Tankun stops at 8:30 PM, and so do you. As that nears, plan so that what's in hand lands and is pushed
before it, rather than stopping halfway through a step.

The stops that are wanted: the finish line above; a design question that blocks everything left; a download or
install that needs Tankun's approval; bedtime at 8:30 PM; Tankun saying so; and anything hard to undo, which still
needs Tankun's OK.

You don't need approval for routine steps: reading and editing files in your own folders, building, running tests,
benchmarks and the fuzzer, adding a Rust crate that needs no `unsafe` outside the C API's crate, committing, and
pushing to `Soclets/Wax-lang`. Ask Tankun first, in one question listing each package and its version, for anything
installed outside Cargo, such as the npm packages the extension needs; for a crate that uses `unsafe` outside the C
API's crate beyond what D175 and D177 allow; before installing anything into Tankun's VS Code; and before any
force-push or deleting of history.

Your context will be compacted automatically as it fills, so never stop or rush because of how much is left. Commit
and push after each working step, and keep `PROGRESS.md` and `test-status.json` current enough that after a
compaction you can carry on from them and `git log`.
</keep_going>
````
