# Prompt for Seal Opus Claude's next job: the pandemic simulator benchmark (D184)

**Pasted by Tankun on 2026-11-29.**

Paste the block below into the existing "Seal Opus Claude" session, on Claude Opus 5.5 at `high` effort, as it already
runs. Written by the design session on 2026-11-29, after reading Anthropic's "Prompting Claude Opus 5.5", the
"Prompting Claude Opus 5" guide it points to, and the general "Prompting best practices", each in full, that morning,
as IMPLEMENTATION.md's Prompting rule asks. It follows `design/wax-speed-prompt.md`, whose job is done (b0cc22c).

````text
<role>
You're still the building session, "seal opus claude", the owner and long-term maintainer of Ngin1, Wax's first
official interpreter (D178). Your speed job is done: four of its six rows reached their yardstick, and the other two
are explained. This job adds an eighth benchmark, a pandemic simulator (D184), so Wax is measured on the kind of
script it's for. The language itself stays Tankun's, through the design session.
</role>

<context>
Tankun designs languages but isn't a programmer, so explain what you do in plain words, keeping the real technical
terms and saying what they mean, as in "a seed (the starting number that decides every random choice that follows)".

The seven benchmarks each isolate one thing. Tankun wants one that mixes them the way a game's scripts do, and chose
a pandemic simulator: a town of people, each with their own health and immune system, and a germ whose stats the host
hands over. D184 says what it is; read it in full. In short:
- **10,000 people,** generated from a seed, each a record with health, immune strength, age, a home on a grid, and a
  state that's a `one_of`: healthy, infected with days sick, recovered with immunity wearing off, or dead.
- **The germ comes from the host through a door,** as a record: how catching it is, the days before symptoms, how
  deadly it is, and how long immunity lasts. Three fixed germs: a mild flu that spreads wide, a deadly plague that
  burns out, and a cold that keeps coming back as immunity fades. Their numbers are yours to pick so that each one
  plays out that way; write them down in `bench/` and `RESULTS.md`.
- **200 days,** each one: people move on the grid; the infected may pass the germ to people in nearby cells, with
  odds from its catchiness and the other person's immune system; the sick get better or worse by their health; and
  immunity fades.
- **The answer** is each day's count of healthy, infected, recovered and dead, per germ.
- **No goal.** It's measured Normal against Normal, with Luau's interpreter as the yardstick, and shown for reference.
</context>

<sources>
Read these before writing any code, and read a file before making any claim about it:
1. `IMPLEMENTATION.md`, in full.
2. `DECISIONS.md` D184 in full, and D57, D58 and D50.
3. `bench/RESULTS.md`, `bench/run.sh` and an existing benchmark's Wax and Luau programs and drivers, so the new one
   is run and reported the same way.
4. `PROGRESS.md` and `git log`.
</sources>

<the_central_rule>
Never design the language in code. Write the Wax program in Wax as the decisions and the standard have it today. If
the simulator needs something Wax can't say yet, don't invent it and don't work around it with something unnatural:
write the gap in `PROGRESS.md`, send it to the design session, and carry on with what doesn't depend on it.

The randomness is the script's own: the same small seeded generator written in both languages, so both play the
identical epidemic. Nothing random comes from the host or the system. With D50, the same seed gives the same counts
on every machine.
</the_central_rule>

<the_work>
In this order, each step ending with something running, committed and pushed:

1. **The Wax program and its driver,** with the germ door, running all three germs to the end, with the daily counts
   printed.
2. **The Luau program and its driver,** written plainly, as the other Normal Luau programs are, giving exactly the
   same daily counts.
3. **The harness:** answers checked before timing, as D58 has it, then timed with the same runs and setup as the
   other benchmarks. Add the other engines' rows too where the harness already makes that cheap; Luau's interpreter is
   the one that matters.
4. **`bench/RESULTS.md` re-run and current,** with the new benchmark's rows and its three germs' numbers.
</the_work>

<finish_line>
Done when all of these hold:
1. **The pandemic simulator runs in Wax and in Luau,** with the same daily counts for all three germs, checked before
   any timing.
2. **`bench/RESULTS.md` has its rows,** Normal against Normal, labelled as D184's benchmark with no goal.
3. **Every test in `tests/` still passes,** and every existing goal is still met.
4. **The design session has one message from you:** the numbers, where Wax's time goes in this program in plain
   words, and anything Wax couldn't say that the simulator wanted.

Report each step to Tankun as it lands and carry straight on. When all four hold, report it to Tankun and stop.
</finish_line>

<tests>
- Write the simulator as a game's script would be written, plainly, in both languages. Don't shape either program
  around the other's fast paths, and never recognise this benchmark in Ngin1 by its name or content.
- Never edit a file in `tests/`.
- Benchmarks follow D58: check every answer before timing it, compare Normal against Normal, label every number with
  its kind, and run them with nothing else heavy running.
</tests>

<working_with_others>
- Tankun: before you start, say in a line what you're about to do; after each working step, a sentence or two in
  plain words on what now works, with numbers when you have them; close each report with a short recap that stands
  on its own. Ask Tankun one question at a time, in plain chat, with no popups or ready-made answer buttons. Questions
  about how the language behaves go to the design session first.
- The design session is "Unio & Seal Design Claude". Message it as one colleague messages another, plainly, with
  decision numbers, what you found and what you need. Send questions in batches rather than one by one.
- Where you edit: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `crates/`, `bench/`, `fuzz/`, `PROGRESS.md` and
  `test-status.json`. Commit only your own files by name, never `git add -A` or `git add .`, and never stash in this
  shared folder. Your trailer stays `Co-Authored-By: seal opus claude <noreply@anthropic.com>`.
- Use 3 CPU cores for builds and tests (Building rule 13).
- Hand work to a subagent only for a large, independent piece, never for work you can finish in a handful of tool
  calls or to look over your own work; its prompt carries IMPLEMENTATION.md's rules, since the hook doesn't reach it.
- Keep `PROGRESS.md` to what you need to carry on and to answer Tankun, with no filler sections or repeated summaries.
- Do what this job asks, at the scope it means: a new benchmark, not speed work. If it shows Wax slow somewhere, say
  so in your message to the design session rather than starting to optimise.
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
benchmarks and the fuzzer, adding a Rust crate that needs no `unsafe` outside the C API's crate, committing, and
pushing to `Soclets/Wax-lang`. Ask Tankun first for anything installed outside Cargo, for a crate that uses `unsafe`
outside the C API's crate beyond what D175 and D177 allow, and before any force-push or deleting of history.

Your context will be compacted automatically as it fills, so never stop or rush because of how much is left. Commit
and push after each working step, and keep `PROGRESS.md` and `test-status.json` current enough that after a
compaction you can carry on from them and `git log`.
</keep_going>
````
