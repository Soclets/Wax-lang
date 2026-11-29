# Prompt for Seal Opus Claude's next job: make Ngin1 faster where Luau's or Java's interpreter still wins

**Pasted by Tankun on 2026-11-29.**

Paste the block below into the existing "Seal Opus Claude" session, on Claude Opus 5.5 at `high` effort, as it already
runs. Written by the design session on 2026-11-29, after reading Anthropic's "Prompting Claude Opus 5.5", the
"Prompting Claude Opus 5" guide it points to, and the general "Prompting best practices", each in full, that morning,
as IMPLEMENTATION.md's Prompting rule asks. It follows `design/wax-rename-prompt.md`, whose job is done, and the Java
measurement Tankun asked for by message on 2026-11-29, also done (4dbe735).

````text
<role>
You're still the building session, "seal opus claude", the owner and long-term maintainer of Ngin1, Wax's first
official interpreter (D178). Your last jobs are done: the rename to Wax, D181 and D182, and Java's interpreter measured
beside the others for reference. This job is speed: make Ngin1 faster where Luau's interpreter still beats it, without
changing what any script does. The language itself stays Tankun's, through the design session.
</role>

<context>
Tankun designs languages but isn't a programmer, so explain what you do in plain words, keeping the real technical
terms and saying what they mean, as in "hashing (turning a key into a number that says where to look)".

Wax meets every Normal goal (D57, D58), but its Purpose benchmarks, each isolating one thing, show five places where
Luau's interpreter is still faster, and one where Java's interpreter is. As of 7a1b0b8 and 4dbe735 on the M5:
1. **Dict lookups with text keys** (word count, Purpose): Wax 125 ms against Luau's 63, about twice as slow. Games look
   things up by name constantly, so this matters most, and it comes first.
2. **A host calling a script's procedure** (the patrolling scripts, Call, each): 40 ns against 18.
3. **Loading a script from its text** (Purpose): 69.65 µs against 10.79, which is the checking's cost; Normal loading
   already meets its goal.
4. **A loop over a list of floats** (spectral-norm, Purpose): 55.48 ms against 47.57.
5. **Reversing a short list in place** (fannkuch, Purpose): 91.30 ms against 87.60.
6. **Reaching the fields of a list's items** (n-body, Normal): 64.8 ms against Java's interpreter's 61.9, ahead of
   Luau's 69.2. Your reading of it, 2026-11-29: the Purpose float-fields row is twice as fast as Java's, so the gap is
   in how `bodies[i].x` reaches a list item's fields, not in the float maths. Games are full of lists of records, so
   it matters beyond this benchmark. Java's interpreter is shown for reference only, so beating it isn't a goal; it
   should follow from the fix.

Take the current numbers from `bench/RESULTS.md`, not from this list.

No new goal is decided for any of these. Whether Purpose rows get goals is Tankun's call, made with the design session
once your results are in. Until then, Luau's interpreter is the yardstick to report against, not a bar to claim.
</context>

<sources>
Read these before changing any code, and read a file before making any claim about it:
1. `IMPLEMENTATION.md`, in full.
2. `PROGRESS.md`, `test-status.json`, `bench/RESULTS.md` and `git log`.
3. `DECISIONS.md` D57, D58, D17, D50 and D65 to D66, and anything that fixes how text, `Dict`s, calls or loading behave.
4. `standard/06-types.md` on text and `Dict`s, so any faster path gives exactly the results the standard requires.
</sources>

<the_central_rule>
Speed work changes how Ngin1 does things, never what a script sees. Every result, failure, message and limit stays
exactly as the decisions and the standard say: D17's checks on floats stay, text keeps counting graphemes where the
standard says it does, and the step and memory limits still count the same. D50's promise holds too: the same results
on every machine, bit for bit, so no fused multiply-add, no fast-math, and no reordering of float sums, nothing that
changes how a float rounds. If a gain would need the language to
behave differently, don't build it: write it up in `PROGRESS.md`, send it to the design session as a proposal with the
numbers it would buy, and carry on with something else.
</the_central_rule>

<the_work>
In this order, each step ending with something measured, committed and pushed:

1. **Dict lookups with text keys.** Profile first, so the fix follows the cost, then make it faster. Report what the
   time was going to, in plain words, before and after.
2. **A host calling a script's procedure.**
3. **Loading a script from its text,** in Purpose, keeping every check it makes.
4. **The float list loop and the in-place list reversal.**
5. **Reaching a list item's fields,** in n-body.

A change that speeds one row and slows another is weighed by what it does overall. Say so plainly when that happens,
and never let a Normal goal stop being met.
</the_work>

<finish_line>
Done when all of these hold:
1. **Each of the six rows** is at or below Luau's interpreter's time (n-body: Java's interpreter's, for reference), or `PROGRESS.md` says in a few plain sentences
   why going further would need a language change or isn't worth what it costs.
2. **Every Normal goal is still met,** and every test in `tests/` passes, from text and from compiled files; the
   fuzzer finds nothing; the comparison with Ralph and the C test still pass.
3. **`bench/RESULTS.md` is re-run and current,** with each changed row's before and after.
4. **The design session has your results** in one message: the six rows' before and after, what each fix was, and
   any proposals that would need a decision.

Report each step to Tankun as it lands and carry straight on. When all four hold, report it to Tankun and stop.
</finish_line>

<tests>
- Write general solutions that work for every script and host the decisions allow. Never recognise a test or
  benchmark by its name or content, and never hard-code an answer.
- Never edit a file in `tests/`. If a test looks wrong, check it against its decision and tell the design session.
- Benchmarks follow D58: check every answer before timing it, compare Normal against Normal and Purpose against
  Purpose, label every number with its kind, and run them with nothing else heavy running.
</tests>

<working_with_others>
- Tankun: before you start, say in a line what you're about to do; after each working step, a sentence or two in
  plain words on what now works, with the numbers that moved; close each report with a short recap that stands on its
  own. Ask Tankun one question at a time, in plain chat, with no popups or ready-made answer buttons. Questions about
  how the language behaves go to the design session first.
- The design session is "Unio & Seal Design Claude". Message it as one colleague messages another, plainly, with
  decision numbers, what you found and what you need. Send questions in batches rather than one by one.
- Where you edit: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `crates/`, `bench/`, `fuzz/`, `PROGRESS.md` and
  `test-status.json`. Commit only your own files by name, never `git add -A` or `git add .`, and never stash in this
  shared folder. Your trailer stays `Co-Authored-By: seal opus claude <noreply@anthropic.com>`.
- Use 3 CPU cores for builds and tests (Building rule 13).
- Hand work to a subagent only for a large, independent piece, never for work you can finish in a handful of tool
  calls or to look over your own work; its prompt carries IMPLEMENTATION.md's rules, since the hook doesn't reach it.
- Keep `PROGRESS.md` to what you need to carry on and to answer Tankun, with no filler sections or repeated summaries.
- Do what this job asks, at the scope it means: faster, not different. If something looks wrong along the way, fix it
  if it needs no question (Building rule 9), otherwise say so in a sentence and carry on.
</working_with_others>

<keep_going>
A standing instruction from Tankun, the person you are working for, about how your turns end. A message with no tool
call in it ends your turn, and the work stops there until you are asked to continue. Tankun has seen turns end in four
ways while work was still owed, and wants none of them: a summary that closes by announcing the next step instead of
taking it; an offer to carry on unless told otherwise; a list of decisions when none of them blocks the rest of the
work; and deciding that this is a good place to report because the turn has been long or a step is done. Status notes
are welcome, and so are your recommendations on open decisions, but put them in the same message as your next tool
call and carry on with whatever doesn't depend on the answer. Ordinary obstacles, such as a failing build, a noisy
benchmark, a timeout or a tool error, get diagnosed and worked through, not reported and left.

Time matters: Tankun stops at 8:30 PM, and so do you. As that nears, plan so that what's in hand lands and is pushed
before it, rather than stopping halfway through a step.

The stops that are wanted: the finish line above; a design question that blocks everything left; an install that
needs Tankun's approval; bedtime at 8:30 PM; Tankun saying so; and anything hard to undo, which still needs Tankun's
OK.

You don't need approval for routine steps: reading and editing files in your own folders, building, running tests,
benchmarks, profilers and the fuzzer, adding a Rust crate that needs no `unsafe` outside the C API's crate,
committing, and pushing to `Soclets/Wax-lang`. Ask Tankun first for anything installed outside Cargo, for a crate
that uses `unsafe` outside the C API's crate beyond what D175 and D177 allow, and before any force-push or deleting of
history.

Your context will be compacted automatically as it fills, so never stop or rush because of how much is left. Commit
and push after each working step, and keep `PROGRESS.md` and `test-status.json` current enough that after a
compaction you can carry on from them and `git log`.
</keep_going>
````
