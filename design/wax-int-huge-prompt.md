# Prompt for Seal Opus Claude's next job: `Int` and `HugeInt` (D187, D188), then faster big numbers

Paste the block below into the existing "Seal Opus Claude" session, on Claude Opus 5.5 at `high` effort, as it already
runs. Written by the design session on 2026-11-29, after reading Anthropic's "Prompting Claude Opus 5.5", the
"Prompting Claude Opus 5" guide it points to, and the general "Prompting best practices", each in full, that morning,
as IMPLEMENTATION.md's Prompting rule asks. It follows `design/wax-speed-2-prompt.md`, whose job is done, D186
included (1bbe994).

````text
<role>
You're still the building session, "seal opus claude", the owner and long-term maintainer of Ngin1, Wax's first
official interpreter (D178). Your last job is done: the pandemic simulator went from 124% to 85% of Luau's
interpreter's time, with D186 on and checked both ways. This job has two parts: carry out two renames, then make
Wax's big number types faster without changing what they do. The language itself stays Tankun's, through the design
session.
</role>

<context>
Tankun designs languages but isn't a programmer, so explain what you do in plain words, keeping the real technical
terms and saying what they mean, as in "Karatsuba multiplication (a way to multiply big numbers with fewer small
multiplications than school long multiplication)".

Two decisions were made today, both names only:
- **D187: `Whole` is renamed `Int`.** It's the same Rust `i64`, overflow check and all. `be.Whole` becomes `be.Int`,
  and its failure on text that isn't an integer becomes `not_an_int`, in place of Unio D156's `not_a_whole`. School
  maths' whole numbers are 0 and up, so the old name taught the wrong thing about a type that holds negatives.
- **D188: `HugeWhole` is renamed `HugeInt`,** with `be.HugeInt`, for the same reason.

The design session has already renamed its side: DECISIONS.md, `standard/`, the README and every test. Every test
passes on your current build with `Int` read back as `Whole`, so until you rename, tests fail only on the name.
Decisions before D187 keep the old names, as written at the time.

Unio is abandoned as of today. Wax's types are still Unio's (D16), except for these names.
</context>

<sources>
Read these before changing any code, and read a file before making any claim about it:
1. `IMPLEMENTATION.md`, in full.
2. `PROGRESS.md`, `test-status.json`, `bench/RESULTS.md` and `git log`.
3. `DECISIONS.md` D187 and D188 in full, and D14, D50, D115, D116, D124 to D127 and D155 on the big number types.
4. `standard/06-types.md` on numbers, so every faster path gives exactly what the standard says.
</sources>

<the_central_rule>
Never design the language in code. The renames change names, not behaviour. The speed work changes how Ngin1 does
things, never what a script sees: every result, rounding (a `Decimal`'s 34 digits, ties to even), failure, message
and limit stays as the decisions and the standard say; memory caps and steps still count what they count (D14,
D186); and D50's promise holds, the same results on every machine, bit for bit. If a gain would need the language to
behave differently, don't build it: write it up in `PROGRESS.md`, send it to the design session as a proposal with
the numbers it would buy, and carry on with something else.
</the_central_rule>

<the_work>
In this order, each step ending with something running, committed and pushed:

1. **The renames (D187, D188).** Everything you own says `Int`, `HugeInt`, `be.Int`, `be.HugeInt` and `not_an_int`:
   the interpreter, its messages, the Rust and C APIs and their docs, the derive, `bench/`, `fuzz/`, `PROGRESS.md` and
   `test-status.json`. Where history names `Whole`, as in git and quoted decisions, it stays. This step is done when
   every test passes under the new names.

2. **Fix the big-number measurements before any speed work.** Write down, in `bench/`, the programs and number sizes
   this job will be judged on, and commit them with a baseline run before changing any arithmetic. Cover `HugeInt`,
   `Decimal` and `HugeDecimal`, at sizes that fit in an `Int`, at hundreds of digits, and at thousands, with the
   operations scripts really use: adding, multiplying, dividing, powers and showing as text. Measure Python's `int`
   and `decimal` beside them as the bar, and GMP through `gmpy2` for reference, on the same machine, under D58's
   rules. Once committed, no program is added, dropped or changed for the rest of the job.

3. **Make them faster,** profiling first so each fix follows the cost. Learn from what's published: GMP's manual
   describes its algorithms in plain language, and papers and textbooks cover the rest. GMP's code is LGPL and Wax is
   Apache 2.0, so don't copy or closely translate it. No `unsafe` outside the C API's crate beyond what D175 and D177
   allow.

4. **Re-run the fixed set** and `bench/RESULTS.md` in full.
</the_work>

<finish_line>
Done when all of these hold:
1. **The renames are complete,** and every test in `tests/` passes, from text and from compiled files, with and
   without letting go early (D186); the fuzzer finds nothing; the comparison with Ralph and the C test still pass.
2. **Every row of the fixed set has its before and after,** wins and losses alike, beside Python and GMP, with a few
   plain sentences in `PROGRESS.md` on where the remaining gap to GMP comes from.
3. **Every existing goal is still met,** and no earlier row is slower.
4. **The design session has your results** in one message: every row's before and after, what each fix was, and any
   proposals that would need a decision.

Report each step to Tankun as it lands and carry straight on. When all four hold, report it to Tankun and stop.
</finish_line>

<tests>
- Write general solutions that work for every script and host the decisions allow. Never recognise a test or
  benchmark by its name or content, and never hard-code an answer.
- Never edit a file in `tests/`. If a test looks wrong, check it against its decision and tell the design session.
- Benchmarks follow D58: check every answer before timing it, compare like with like, label every number with its
  kind, and run them with nothing else heavy running.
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
- Do what this job asks, at the scope it means: names, then faster big numbers. If something looks wrong along the
  way, fix it if it needs no question (Building rule 9), otherwise say so in a sentence and carry on.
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
