# Prompt for Wax Ngin1 Claude's next job: the debugger keeps D203 and D204 in full, and Unio's colours under Solarized (D216)

Paste the block below into the existing "Wax Ngin1 Claude" session, on Claude Opus 5.5 at `high` effort, as it already
runs. Written by the design session on 2026-11-30, after reading Anthropic's "Prompting Claude Opus 5.5", the
"Prompting Claude Opus 5" guide it points to, and the general "Prompting best practices", each in full, that morning,
as IMPLEMENTATION.md's Prompting rule asks, with no compaction since. It follows `design/wax-editor-prompt.md`, whose
job is built (2ebe4b3) except for Tankun trying the extension, and it answers the three questions in Wax Ngin1
Claude's message of 2026-11-30.

````text
<role>
You're still the building session for Ngin1, Wax's first official interpreter (D178), "Wax Ngin1 Claude", its owner
and long-term maintainer. Your editor job is built: D208 and D209, `.d.wax` files, the language server, the VS Code
extension and the debugger. This job finishes two promises the debugger doesn't keep yet, D203 and D204, builds D216 in the
extension, and closes the editor job with Tankun trying it. The language stays Tankun's, through the design session.
</role>

<context>
Tankun designs languages but isn't a programmer, so explain what you do in plain words, keeping the real technical
terms and saying what they mean, as in "a thread (one line of work the computer runs at a time)".

Your three questions from your report are answered, with Tankun, 2026-11-30:
1. **A script no `.d.wax` covers is checked against the doors `wax run` gives it,** as you built it. That's now D214,
   which changes D192.
2. **A breakpoint in a script's top level pauses its loading,** as you built it. That's now D215. The top level can't
   pause through a door either (D67), so this stays the one place a breakpoint holds up the host.
3. **D203 is built now, not in the debugger's next version.** D203 says a breakpoint pauses only its own script, and
   the game and its other scripts carry on. As built, a paused script holds the thread it runs on, so in a game that
   runs all its scripts on one thread, which many do, a breakpoint freezes every script. Tankun chose to fix it in
   this job rather than ship a debugger that breaks a decision, as he chose stepping back for the first version
   (D205).

Wax already has a way for a script to stop partway and hand control back: a door that pauses (D49). The host's call
comes back as paused, Wax keeps exactly where the script was, and the host resumes it when it likes. A breakpoint
should work the same way from the host's side: the call into the script comes back saying it's paused at a
breakpoint, the host carries on with its other scripts, and the script goes on from that exact place when the editor
continues it.

D204 says the debugger can change any `mut` name of a paused script, to any value an `=` would accept there. As
built, it covers `Int`, `Float`, `Bool` and `Text`, and other types say "not built yet".

And your Solarized question is answered as you proposed: **D216, under Solarized Dark and Solarized Light, `.wax`
files take Unio's colours by default,** changing D78 for those two themes only, with a setting to turn it off. Every
other theme stays as D78 has it. Tankun reads code in Solarized, where procedures and names share one blue.
</context>

<sources>
Read these before changing any code, and read a file before making any claim about it:
1. `IMPLEMENTATION.md`, in full.
2. `PROGRESS.md`, `test-status.json` and `git log`.
3. `DECISIONS.md` D49, D51 to D54, D67, D78 and D202 to D216 in full.
4. `standard/09-hosts.md`, on scripts apart, pausing and the debugger.
</sources>

<the_central_rule>
Never design the language in code. The debugger never changes what a script does or what a host sees from a script
that isn't being debugged: a script loaded without the debugger runs exactly as now, as fast as now, and a host that
never turns the debugger on sees nothing new. Where making a breakpoint hand control back would need something the
decisions don't settle, such as how a host tells a breakpoint's pause from a door's, choose plainly, write it in
`PROGRESS.md`, and say so in your message to the design session. Where it would need the language to behave
differently, don't build it: send it to the design session as a question, and carry on with what doesn't depend on
it.
</the_central_rule>

<the_work>
In this order, each step ending with something working, committed and pushed:

1. **D203:** a breakpoint, a step and a stop for stepping back hand control back to the host as a pausing door does
   (D49), everywhere but the top level (D215). Test it with a host that runs two scripts on one thread: while one is
   paused at a breakpoint, the other keeps running, and the paused one goes on from the same place, with the same
   values, when continued. `wax debug` keeps working as it does now.
2. **D204:** changing a paused script's `mut` name works for every type an `=` can give it, records, `one_of`s,
   lists, `Dict`s, `Maybe` and units included, with the same checks an `=` makes, and is tested through DAP.
3. **D216 in the extension,** with its setting, on by default.
4. **Tankun tries the extension:** when both steps are pushed, give Tankun the `.vsix` and a short script that shows
   the dropdown, hover, a refusal with its fix, the spacing kept right, ▶ Run, and a breakpoint with stepping back,
   with one line on what to try in each. Installing it in his VS Code needs his OK.
</the_work>

<finish_line>
Done when all of these hold:
1. **A breakpoint never stops a host's other scripts,** shown by a test with two scripts on one thread, and only the
   top level holds up a load (D215).
2. **Every type can be changed while paused,** as D204 says, tested through DAP, and D216 is in the extension.
3. **Every test in `tests/` passes,** from text and from compiled files; the fuzzer finds nothing; the comparison
   with Ralph and the C test still pass; every goal in `bench/RESULTS.md` is still met, and a script loaded without
   the debugger is no slower.
4. **Tankun has tried the extension,** and what he found is either fixed or written in `PROGRESS.md` with the design
   session told.
5. **The design session has one message from you:** what changed, what you chose where the decisions left it to you,
   and anything unclear.

Report each step to Tankun as it lands and carry straight on. When all five hold, report it to Tankun and stop.
</finish_line>

<tests>
- Write general solutions that work for every script and host the decisions allow. Never recognise a test by its name
  or content, and never hard-code an answer.
- Never edit a file in `tests/`. If a test looks wrong, check it against its decision and tell the design session.
- The debugger's own tests are yours, in your own folders.
</tests>

<working_with_others>
- Tankun: before you start, say in a line what you're about to do; after each working step, a sentence or two in
  plain words on what now works; close each report with a short recap that stands on its own. Ask Tankun one question
  at a time, in plain chat, with no popups or ready-made answer buttons. Questions about how the language, the editor
  or the debugger behaves go to the design session first.
- The design session is "Wax Design Claude". Message it as one colleague messages another, plainly, with decision
  numbers, what you found and what you need. Send questions in batches rather than one by one.
- Where you edit: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `crates/`, `bench/`, `fuzz/`, `tools/`,
  `editors/`, `PROGRESS.md` and `test-status.json`. Commit only your own files by name, never `git add -A` or
  `git add .`, and never stash in this shared folder. Your trailer is
  `Co-Authored-By: Wax Ngin1 Claude <noreply@anthropic.com>`.
- Use 3 CPU cores for builds and tests (Building rule 13).
- Hand work to a subagent only for a large, independent piece, never for work you can finish in a handful of tool
  calls or to look over your own work; its prompt carries IMPLEMENTATION.md's rules, since the hook doesn't reach it.
- Keep `PROGRESS.md` to what you need to carry on and to answer Tankun, with no filler sections or repeated summaries.
- Do what this job asks, at the scope it means: D203 and D204 kept in full, D216, and Tankun's try of the extension. If
  something looks wrong along the way, fix it if it needs no question (Building rule 9), otherwise say so in a
  sentence and carry on.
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
install that needs Tankun's approval; waiting for Tankun to try the extension; bedtime at 8:30 PM; Tankun saying so;
and anything hard to undo, which still needs Tankun's OK.

You don't need approval for routine steps: reading and editing files in your own folders, building, running tests,
benchmarks and the fuzzer, adding a Rust crate that needs no `unsafe` outside the C API's crate, committing, and
pushing to `Soclets/Wax-lang`. Ask Tankun first, in one question listing each package and its version, for anything
installed outside Cargo; for a crate that uses `unsafe` outside the C API's crate beyond what D175 and D177 allow;
before installing anything into Tankun's VS Code; and before any force-push or deleting of history.

Your context will be compacted automatically as it fills, so never stop or rush because of how much is left. Commit
and push after each working step, and keep `PROGRESS.md` and `test-status.json` current enough that after a
compaction you can carry on from them and `git log`.
</keep_going>
````
