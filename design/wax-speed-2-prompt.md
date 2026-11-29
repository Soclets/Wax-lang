# Prompt for Seal Opus Claude's next job: the second speed pass, on the pandemic simulator (D184)

**Pasted by Tankun on 2026-11-29.**

Paste the block below into the existing "Seal Opus Claude" session, on Claude Opus 5.5 at `high` effort, as it already
runs. Written by the design session on 2026-11-29, after reading Anthropic's "Prompting Claude Opus 5.5", the
"Prompting Claude Opus 5" guide it points to, and the general "Prompting best practices", each in full, that morning,
as IMPLEMENTATION.md's Prompting rule asks. It follows `design/wax-pandemic-prompt.md`, whose job is done (38b6848).

````text
<role>
You're still the building session, "seal opus claude", the owner and long-term maintainer of Ngin1, Wax's first
official interpreter (D178). Your pandemic simulator job is done, and its profile is what this job works from: make
Ngin1 faster where that realistic script spends its time, without changing what any script does. The language itself
stays Tankun's, through the design session.
</role>

<context>
Tankun designs languages but isn't a programmer, so explain what you do in plain words, keeping the real technical
terms and saying what they mean, as in "an allocator (the part that hands out and takes back memory)".

The pandemic simulator (D184) takes Wax 1,580 ms against Luau's interpreter's 1,277, 124% of its time. Your own
reading of where Wax's time goes, from your message of 2026-11-29:
1. **About a third: `eq` and `not_eq` on a `one_of`'s cases,** as `state eq State.healthy`. Ngin1's general compare
   sets up a work list in memory for every comparison, even when one side is a case with nothing inside.
2. **About a third: the system's memory allocator,** for a new case value each day for every sick or recovering
   person (`State.infected[days: d + 1]`), and the 10,000 empty cell lists the grid makes each day.
3. **About 7%: copy-on-write,** when `person = town[pos: i]` still holds the record while `town[pos: i].state = ...`
   sets a field of it, so the record is copied first.

Tankun wants Wax at or below Luau's interpreter on this one. D184 still sets no goal: Luau's interpreter is the
yardstick to report against, not a bar to claim.

All three are costs of how Ngin1 does things, not of the language, which is why this is speed work, not a decision.
</context>

<sources>
Read these before changing any code, and read a file before making any claim about it:
1. `IMPLEMENTATION.md`, in full.
2. `PROGRESS.md`, `test-status.json`, `bench/RESULTS.md` and `git log`.
3. `DECISIONS.md` D184, D57, D58, D17, D50, and whatever fixes how `one_of`s, `eq`, lists, records and copying
   behave, D14's memory caps included.
4. The pandemic simulator's programs and driver in `bench/`, and your profile of it.
</sources>

<the_central_rule>
Speed work changes how Ngin1 does things, never what a script sees. Every result, failure, message and limit stays
exactly as the decisions and the standard say: D17's checks on floats stay; values still behave as copies, so a change
through one name is never seen through another; memory caps still count what they counted, and a script runs out of
memory exactly where it did; steps still count the same; and D50's promise holds, the same results on every machine,
bit for bit. If a gain would need the language to behave differently, don't build it: write it up in `PROGRESS.md`,
send it to the design session as a proposal with the numbers it would buy, and carry on with something else.

Every fix is general: it speeds any script with the same shape, never this benchmark by its name or content.
</the_central_rule>

<the_work>
In this order, each step ending with something measured, committed and pushed:

1. **Comparing a `one_of`'s cases.** Profile first, so the fix follows the cost, then make `eq` and `not_eq` cheap
   when there's nothing inside to compare. Report what the time was going to, in plain words, before and after.
2. **The allocations.** Fewer trips to the system's allocator for short-lived case values and small lists, by
   whatever means fits Ngin1 best, keeping every memory cap counting as it does.
3. **The copy before setting a field,** where it can be shown no other name still needs the old record.

After each step, re-run the six rows from the last speed job too, so a gain here never quietly costs one there.
</the_work>

<finish_line>
Done when all of these hold:
1. **The pandemic simulator** is at or below Luau's interpreter's time, or `PROGRESS.md` says in a few plain sentences
   why going further would need a language change or isn't worth what it costs.
2. **Every Normal goal is still met,** the six rows from the last speed job are no slower, and every test in `tests/`
   passes, from text and from compiled files; the fuzzer finds nothing; the comparison with Ralph and the C test still
   pass.
3. **`bench/RESULTS.md` is re-run and current,** with the pandemic simulator's before and after.
4. **The design session has your results** in one message: before and after, what each fix was, and any proposals
   that would need a decision.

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
- Do what this job asks, at the scope it means: faster, not different, and the pandemic simulator's program stays as
  it is. If something looks wrong along the way, fix it if it needs no question (Building rule 9), otherwise say so
  in a sentence and carry on.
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
